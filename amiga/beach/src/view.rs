//! Dove guarda lo schermo e quando avanza la simulazione.

use dinoshark_core::{Fixed, FixedVec2};

use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// I bitplane si leggono una parola prima del bordo sinistro, per lo scorrimento fine: 21 parole a
/// riga invece di 20.
pub const FETCH_BYTES: usize = 42;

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
    /// Il valore di `BPLCON1`: lo stesso ritardo, da 0 a 15 punti, per i piani pari e dispari.
    pub delay: u16,
}

impl Fetch {
    /// La lettura che mette il punto `scroll` del livello sul bordo sinistro dello schermo.
    ///
    /// Si leggono 21 parole a riga, una prima del bordo, e il ritardo sposta l'immagine a destra
    /// di 0–15 punti: con la parola `word` e il ritardo `delay` il bordo mostra il punto
    /// `16 × word + 16 − delay` della riga. Nei piani il livello parte dal punto 16, dopo la
    /// parola vuota, quindi il punto `scroll` del livello è il punto `scroll + 16` della riga.
    #[must_use]
    pub fn new(scroll: i32) -> Self {
        let point = scroll.max(0).unsigned_abs() + 16;
        let word = point.div_ceil(16) - 1;
        let delay = u16::try_from(16 * (word + 1) - point).unwrap_or(0);
        Self {
            offset: word as usize * 2,
            delay: delay | delay << 4,
        }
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
}

#[cfg(test)]
mod tests;
