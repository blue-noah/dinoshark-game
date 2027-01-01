//! Numeri a virgola fissa: tutta la fisica del core è fatta di interi (ADR 0027).
//!
//! Un [`Fixed`] è un `i32` con 16 bit dopo la virgola: l'unità è 1/65 536 di casella. Le caselle
//! di un livello stanno larghe nei 15 bit della parte intera, e la parte frazionaria è più fine di
//! qualunque movimento visibile. Somme e confronti sono quelli degli interi, quindi la partita è
//! la stessa al bit su ogni macchina; sull'Amiga, che non ha FPU, è anche molte volte più veloce.

use core::fmt;
use core::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use glam::{IVec2, Vec2};

/// I passi della simulazione in un secondo (ADR 0003).
pub const TICKS_PER_SECOND: i32 = 60;

/// Bit dopo la virgola.
const FRACTION_BITS: u32 = 16;
/// Il valore grezzo di 1.
const RAW_ONE: i32 = 1 << FRACTION_BITS;

/// Un numero a virgola fissa, in caselle o in caselle al secondo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Fixed(i32);

impl Fixed {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(RAW_ONE);
    pub const HALF: Self = Self(RAW_ONE / 2);
    /// Il più piccolo numero positivo: 1/65 536.
    pub const EPSILON: Self = Self(1);

    /// Il numero con questo valore grezzo, in sessantacinquemillesimi.
    #[must_use]
    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }

    /// Il valore grezzo, in sessantacinquemillesimi.
    #[must_use]
    pub const fn raw(self) -> i32 {
        self.0
    }

    /// Un numero intero.
    #[must_use]
    pub const fn from_int(value: i32) -> Self {
        Self(value << FRACTION_BITS)
    }

    /// La frazione `numerator / denominator`, arrotondata al più vicino, a metà verso l'alto:
    /// per scrivere i parametri come `Fixed::ratio(11, 5)` invece di 2,2.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn ratio(numerator: i32, denominator: u32) -> Self {
        let doubled = (numerator as i64) << (FRACTION_BITS + 1);
        let divisor = denominator as i64;
        Self((doubled + divisor).div_euclid(2 * divisor) as i32)
    }

    /// Il numero più vicino a `value`. Solo per chi parla in `f32`, come lo shell e i test: il core
    /// non ne ha bisogno.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub fn from_f32(value: f32) -> Self {
        let scaled = value * RAW_ONE as f32;
        Self((scaled + 0.5_f32.copysign(scaled)) as i32)
    }

    /// Il valore come `f32`, per disegnare.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn to_f32(self) -> f32 {
        self.0 as f32 / RAW_ONE as f32
    }

    /// La parte intera per difetto: la casella che contiene la coordinata.
    #[must_use]
    pub const fn floor(self) -> i32 {
        self.0 >> FRACTION_BITS
    }

    #[must_use]
    pub const fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// -1 sotto lo zero, +1 da zero in su: la direzione di un movimento, che da fermo guarda avanti.
    #[must_use]
    pub const fn direction(self) -> i32 {
        if self.0 < 0 { -1 } else { 1 }
    }

    /// Il modulo di `self` con la direzione di `sign`: negativo se `sign` è sotto lo zero.
    #[must_use]
    pub const fn with_sign_of(self, sign: Self) -> Self {
        if sign.0 < 0 {
            Self(-self.0.abs())
        } else {
            Self(self.0.abs())
        }
    }

    /// `self` nel verso di `direction`: fermo con 0, all'indietro se è negativa. È il prodotto per -1, 0
    /// o 1 senza la moltiplicazione, che uno Z80 fa a mano, un bit alla volta (ADR 0076).
    #[must_use]
    pub const fn toward(self, direction: i32) -> Self {
        match direction {
            0 => Self::ZERO,
            ..0 => Self(-self.0),
            _ => self,
        }
    }

    /// La metà, arrotondata verso il basso.
    #[must_use]
    pub const fn half(self) -> Self {
        Self(self.0 >> 1)
    }

    /// Il valore a ogni passo di qualcosa che vale `self` al secondo.
    #[must_use]
    pub const fn per_tick(self) -> Self {
        #[cfg(target_arch = "z80")]
        if let Some(part) = sixtieth(self.0.unsigned_abs()) {
            return Self(part).with_sign_of(self);
        }
        Self(self.0 / TICKS_PER_SECOND)
    }

    /// La casella che contiene la coordinata, come [`Fixed::floor`], in 16 bit: quanti ne ha la parte
    /// intera. I confronti che si fanno a ogni passo costano la metà a una macchina a 8 bit (ADR 0076).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, reason = "la parte intera ha 16 bit")]
    pub(crate) const fn tile(self) -> i16 {
        (self.0 >> FRACTION_BITS) as i16
    }

    /// Le cifre binarie dopo la virgola: quanto la coordinata è dentro la sua casella.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "sono i 16 bit bassi"
    )]
    pub(crate) const fn fraction(self) -> u16 {
        self.0 as u16
    }

    /// Il quadrato, per confrontare distanze senza radici. È lo stesso di `self * self`, ma le caselle intere
    /// e la frazione si moltiplicano a parte: bastano 32 bit, e allo Z80 un prodotto a 64 costa 5 ms.
    #[must_use]
    #[allow(clippy::cast_possible_wrap, reason = "come il prodotto, se non ci sta")]
    pub const fn squared(self) -> Self {
        let raw = self.0.unsigned_abs();
        let (whole, part) = (raw >> FRACTION_BITS, raw & 0xFFFF);
        let twice = (whole * part).wrapping_mul(2);
        let squares =
            ((whole * whole) << FRACTION_BITS).wrapping_add((part * part) >> FRACTION_BITS);
        Self(squares.wrapping_add(twice) as i32)
    }

    /// Il punto a metà fra due numeri.
    #[must_use]
    pub const fn midpoint(self, other: Self) -> Self {
        Self(self.0.midpoint(other.0))
    }
}

/// Un sessantesimo di `value`, per difetto, se `value` è meno di 60 unità: più di ogni velocità del gioco.
///
/// Lo Z80 non sa dividere, e la divisione a 32 bit gli costa quanto mezzo passo della simulazione. Ma
/// 65 536 = 60 × 1092 + 16 e 256 = 60 × 4 + 16: restano somme a 16 bit e una tabella (ADR 0076).
#[cfg(any(target_arch = "z80", test))]
#[allow(
    clippy::cast_possible_truncation,
    reason = "si prendono i byte uno a uno"
)]
const fn sixtieth(value: u32) -> Option<i32> {
    /// Un byte, più i 16 di ognuno dei riporti, che sono al più 20.
    const LARGEST_REST: usize = 575;
    /// I sessantesimi di un resto, quattro valori per posto.
    const PARTS: [u8; LARGEST_REST / 4 + 1] = {
        let mut parts = [0; LARGEST_REST / 4 + 1];
        let mut at = 0;
        while at < parts.len() {
            parts[at] = (at / 15) as u8;
            at += 1;
        }
        parts
    };
    let units = (value >> 16) as u16;
    if units >= 60 {
        return None;
    }
    let (high, low) = ((value as u16) >> 8, value as u16 & 0xFF);
    // Ogni unità vale 1092 sessantesimi e avanza 16; ogni 256 ne vale 4 e avanza 16.
    let rest = (units << 4) + (high << 4) + low;
    let (carried, rest) = (rest >> 8, rest & 0xFF);
    let rest = (carried << 4) + rest;
    let whole = (units << 10) + (units << 6) + (units << 2) + (high << 2) + (carried << 2);
    Some((whole + PARTS[(rest >> 2) as usize] as u16) as i32)
}

/// Il valore in decimale, come un `f32`: per i messaggi.
impl fmt::Display for Fixed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.to_f32(), formatter)
    }
}

impl Add for Fixed {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl AddAssign for Fixed {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Sub for Fixed {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl SubAssign for Fixed {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl Neg for Fixed {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// Il prodotto di due numeri, arrotondato verso il basso.
impl Mul for Fixed {
    type Output = Self;

    #[allow(clippy::cast_possible_truncation)]
    fn mul(self, rhs: Self) -> Self {
        Self(((i64::from(self.0) * i64::from(rhs.0)) >> FRACTION_BITS) as i32)
    }
}

/// Il prodotto per un intero: esatto.
impl Mul<i32> for Fixed {
    type Output = Self;

    fn mul(self, rhs: i32) -> Self {
        Self(self.0 * rhs)
    }
}

/// Il quoziente di due numeri, troncato verso lo zero.
impl Div for Fixed {
    type Output = Self;

    #[allow(clippy::cast_possible_truncation)]
    fn div(self, rhs: Self) -> Self {
        Self(((i64::from(self.0) << FRACTION_BITS) / i64::from(rhs.0)) as i32)
    }
}

/// Un punto o uno spostamento a virgola fissa, in caselle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct FixedVec2 {
    pub x: Fixed,
    pub y: Fixed,
}

impl FixedVec2 {
    pub const ZERO: Self = Self::new(Fixed::ZERO, Fixed::ZERO);

    #[must_use]
    pub const fn new(x: Fixed, y: Fixed) -> Self {
        Self { x, y }
    }

    /// L'angolo in basso a sinistra della casella.
    #[must_use]
    pub const fn from_tile(tile: IVec2) -> Self {
        Self::new(Fixed::from_int(tile.x), Fixed::from_int(tile.y))
    }

    /// Il punto come `Vec2`, per disegnare.
    #[must_use]
    pub fn to_vec2(self) -> Vec2 {
        Vec2::new(self.x.to_f32(), self.y.to_f32())
    }

    /// Il quadrato della distanza da `other`.
    #[must_use]
    pub fn distance_squared(self, other: Self) -> Fixed {
        (self.x - other.x).squared() + (self.y - other.y).squared()
    }
}

/// Il punto come `[x, y]`, come i vettori di glam.
impl fmt::Display for FixedVec2 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "[{}, {}]", self.x, self.y)
    }
}

impl Add for FixedVec2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for FixedVec2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// Due rettangoli, dati dagli angoli in basso a sinistra e in alto a destra, si sovrappongono:
/// toccarsi solo sul bordo non conta.
#[must_use]
pub fn overlap(a: (FixedVec2, FixedVec2), b: (FixedVec2, FixedVec2)) -> bool {
    a.0.x < b.1.x && a.0.y < b.1.y && a.1.x > b.0.x && a.1.y > b.0.y
}

/// Scorciatoie per scrivere i test con i numeri decimali di tutti i giorni.
#[cfg(test)]
pub(crate) mod testing {
    use super::{Fixed, FixedVec2};

    /// Il numero più vicino a `value`.
    pub(crate) fn fx(value: f32) -> Fixed {
        Fixed::from_f32(value)
    }

    /// Il punto più vicino a `(x, y)`.
    pub(crate) fn at(x: f32, y: f32) -> FixedVec2 {
        FixedVec2::new(fx(x), fx(y))
    }

    /// I due numeri differiscono al più di qualche passo: gli arrotondamenti di pochi passi della
    /// simulazione non contano.
    #[track_caller]
    pub(crate) fn assert_close(actual: Fixed, expected: Fixed) {
        assert!(
            (actual - expected).abs() <= Fixed::from_raw(8),
            "atteso {expected}, ottenuto {actual}"
        );
    }
}

#[cfg(test)]
mod tests;
