//! Dove guarda lo schermo e quando avanza la simulazione.

use dinoshark_core::{Fixed, FixedVec2};

use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// I bitplane si leggono a blocchi di 64 punti (`FMODE` = 3), uno prima del bordo sinistro per lo
/// scorrimento fine: sei blocchi a riga, 48 byte, invece di cinque.
pub const FETCH_BYTES: usize = 48;
/// I punti di un blocco letto, e il margine vuoto prima del livello nei bitplane.
pub const BLOCK: i32 = 64;

/// L'AGA sposta bitplane e sprite di un quarto di punto: da sinistra a destra le posizioni sullo
/// schermo si contano in quarti (ADR 0068).
pub const FINE: i32 = 4;

/// Come [`screen_point`], ma con `x` in quarti di punto.
#[must_use]
pub fn fine_point(point: FixedVec2) -> (i32, i32) {
    // Una casella è una potenza di due: basta spostare i bit.
    const SHIFT: u32 = 16 - (TILE * FINE).ilog2();
    const _: () = assert!((TILE * FINE).count_ones() == 1);
    let (_, y) = screen_point(point);
    (point.x.raw() >> SHIFT, y)
}

/// Il punto dello schermo di un punto del livello, in caselle: `x` da sinistra nel livello, `y`
/// dalla cima dello schermo. Il livello sta in fondo allo schermo.
#[must_use]
pub fn screen_point(point: FixedVec2) -> (i32, i32) {
    (pixels(point.x), SCREEN_HEIGHT - pixels(point.y))
}

/// Una coordinata in caselle, in punti per difetto: [`TILE`] punti a casella, 65 536 passi a
/// casella.
fn pixels(coordinate: Fixed) -> i32 {
    const SHIFT: u32 = 16 - TILE.ilog2();
    const _: () = assert!(TILE.count_ones() == 1);
    coordinate.raw() >> SHIFT
}

/// Il primo punto del livello sul bordo sinistro dello schermo, in quarti come `dinoshark_x`: il
/// dinoshark sta in mezzo, finché il livello non finisce.
#[must_use]
pub fn camera(dinoshark_x: i32, level_width: i32) -> i32 {
    let last = (level_width * TILE - SCREEN_WIDTH).max(0);
    (dinoshark_x - FINE * SCREEN_WIDTH / 2).clamp(0, FINE * last)
}

/// Quanto il dinoshark deve stare sotto il bordo alto dello schermo, in punti.
pub const HEADROOM: i32 = 16;

/// La riga sopra la quale la testa del dinoshark comincia a tirare su lo schermo: a terra sta più in
/// basso, e lo schermo è fermo.
pub const FOLLOW: i32 = 128;
/// Di quante righe sale la testa perché lo schermo salga di una.
const FOLLOW_STEP: i32 = 4;

/// Di quante righe lo schermo sale sopra il fondo del livello, da 0 a `room`: segue con dolcezza la
/// testa del dinoshark, alla riga `head` dello schermo quando non sale (ADR 0054), e in ogni caso la
/// tiene [`HEADROOM`] punti sotto il bordo alto.
#[must_use]
pub fn lift(head: i32, room: i32) -> i32 {
    ((FOLLOW - head) / FOLLOW_STEP)
        .max(HEADROOM - head)
        .clamp(0, room.max(0))
}

/// Come leggere i bitplane per uno scorrimento: da quale byte di ogni riga e con quale ritardo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fetch {
    /// Il primo byte letto di ogni riga: un multiplo di 8.
    pub offset: usize,
    /// Il ritardo in quarti di punto, da 0 a 63 punti e tre quarti.
    pub shift: u16,
}

impl Fetch {
    /// La lettura che mette il punto `scroll` del livello, in quarti, sul bordo sinistro dello schermo.
    ///
    /// Si leggono sei blocchi da 64 punti a riga, uno prima del bordo, e il ritardo sposta
    /// l'immagine a destra di meno di 64 punti: con il blocco `block` e il ritardo `shift` il bordo mostra
    /// il punto `64 × block + 64 − shift` della riga. Nei piani il livello parte dal punto 64, dopo
    /// il margine vuoto, quindi il punto `scroll` del livello è il punto `scroll + 64` della riga.
    #[must_use]
    pub fn new(scroll: i32) -> Self {
        let block = (BLOCK * FINE).unsigned_abs();
        let point = scroll.max(0).unsigned_abs() + block;
        let first = point.div_ceil(block) - 1;
        Self {
            offset: first as usize * 8,
            shift: u16::try_from(block * (first + 1) - point).unwrap_or(0),
        }
    }

    /// Il punto della riga che si vede sul bordo sinistro dello schermo, il più vicino: l'inverso di
    /// [`Fetch::new`].
    #[must_use]
    pub fn edge(self) -> i32 {
        let first = i32::try_from(self.offset / 8).unwrap_or(0);
        (BLOCK * FINE * (first + 1) - i32::from(self.shift) + FINE / 2) / FINE
    }

    /// I bit di `BPLCON1` del ritardo per il primo playfield: `PF1H2–5`, `PF1H6–7` e, per i quarti di punto,
    /// `PF1H0–1`.
    #[must_use]
    pub fn front(self) -> u16 {
        self.shift >> 2 & 0xF | (self.shift >> 6 & 3) << 10 | (self.shift & 3) << 8
    }

    /// I bit di `BPLCON1` del ritardo per il secondo playfield: `PF2H2–5`, `PF2H6–7` e `PF2H0–1`.
    #[must_use]
    pub fn back(self) -> u16 {
        (self.shift >> 2 & 0xF) << 4 | (self.shift >> 6 & 3) << 14 | (self.shift & 3) << 12
    }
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

    /// A quanti quinti di passo dopo l'ultimo passo si è adesso, da 0 a 4 (vedi [`crate::motion`]).
    #[must_use]
    pub fn part(&self) -> i32 {
        (self.credit / 10).cast_signed()
    }
}

#[cfg(test)]
mod tests;
