//! Dove guarda lo schermo e quando avanza la simulazione.

use dinoshark_core::{Fixed, FixedVec2};

use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// I bitplane si leggono a blocchi di 64 punti (`FMODE` = 3), uno prima del bordo sinistro per lo
/// scorrimento fine: sei blocchi a riga, 48 byte, invece di cinque.
pub const FETCH_BYTES: usize = 48;
/// I punti di un blocco letto, e il margine vuoto prima del livello nei bitplane.
pub const BLOCK: i32 = 64;

/// Il punto dello schermo di un punto del livello, in caselle: `x` da sinistra nel livello, `y`
/// dalla cima dello schermo. Il livello sta in fondo allo schermo.
#[must_use]
pub fn screen_point(point: FixedVec2) -> (i32, i32) {
    (pixels(point.x), SCREEN_HEIGHT - pixels(point.y))
}

/// Una coordinata in caselle, in punti per difetto: [`TILE`] punti a casella, 65 536 passi a
/// casella.
fn pixels(coordinate: Fixed) -> i32 {
    i32::try_from((i64::from(coordinate.raw()) * i64::from(TILE)) >> 16).unwrap_or(0)
}

/// Il primo punto del livello sul bordo sinistro dello schermo: il dinoshark sta in mezzo, finché
/// il livello non finisce.
#[must_use]
pub fn camera(dinoshark_x: i32, level_width: i32) -> i32 {
    let last = (level_width * TILE - SCREEN_WIDTH).max(0);
    (dinoshark_x - SCREEN_WIDTH / 2).clamp(0, last)
}

/// Come leggere i bitplane per uno scorrimento: da quale byte di ogni riga e con quale ritardo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fetch {
    /// Il primo byte letto di ogni riga.
    pub offset: usize,
    /// Il valore di `BPLCON1`: lo stesso ritardo, da 0 a 63 punti, per i piani pari e dispari.
    pub delay: u16,
}

impl Fetch {
    /// La lettura che mette il punto `scroll` del livello sul bordo sinistro dello schermo.
    ///
    /// Si leggono sei blocchi da 64 punti a riga, uno prima del bordo, e il ritardo sposta
    /// l'immagine a destra di 0–63 punti: con il blocco `block` e il ritardo `delay` il bordo mostra
    /// il punto `64 × block + 64 − delay` della riga. Nei piani il livello parte dal punto 64, dopo
    /// il margine vuoto, quindi il punto `scroll` del livello è il punto `scroll + 64` della riga.
    #[must_use]
    pub fn new(scroll: i32) -> Self {
        let block = BLOCK.unsigned_abs();
        let point = scroll.max(0).unsigned_abs() + block;
        let first = point.div_ceil(block) - 1;
        let shift = u16::try_from(block * (first + 1) - point).unwrap_or(0);
        Self {
            offset: first as usize * 8,
            delay: delay(shift),
        }
    }
}

/// Il valore di `BPLCON1` per il ritardo `shift`, da 0 a 63 punti, uguale per i due gruppi di piani:
/// i quattro bit bassi in `PF1H2–5` e `PF2H2–5`, i due alti in `PF1H6–7` e `PF2H6–7`.
#[must_use]
pub fn delay(shift: u16) -> u16 {
    let low = shift & 0xF;
    let high = shift >> 4 & 3;
    low | low << 4 | high << 10 | high << 14
}

/// Il gioco fa 60 passi al secondo e lo schermo PAL 50 quadri: ogni quadro dà i passi che
/// toccano, uno o due, così in un secondo sono sempre 60.
#[derive(Debug, Clone, Copy, Default)]
pub struct Pacer {
    credit: u32,
}

impl Pacer {
    /// I passi da fare in questo quadro.
    pub fn ticks(&mut self) -> u32 {
        self.credit += 60;
        let ticks = self.credit / 50;
        self.credit %= 50;
        ticks
    }
}

#[cfg(test)]
mod tests;
