//! I quattro bitplane del livello: 16 colori, disegnati una volta sola e poi fatti scorrere.
//!
//! Ogni piano è largo quanto tutto il livello più una parola vuota a sinistra, che serve allo
//! scorrimento fine quando lo schermo è all'inizio del livello (vedi [`crate::view::Fetch`]), e alto
//! quanto lo schermo. Il livello sta in fondo: sopra c'è il cielo, cioè il colore 0. Una casella è
//! larga 16 punti, cioè una parola per riga e per piano: si scrive a parole intere.

use dinoshark_core::Level;

use crate::art::{Look, look, pixel};
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// I bitplane: 16 colori.
pub const PLANES: usize = 4;

/// Le misure dei bitplane di un livello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    /// I byte di una riga di un piano.
    pub row_bytes: usize,
}

impl Geometry {
    /// I bitplane per un livello largo `width` caselle, e almeno quanto lo schermo.
    #[must_use]
    pub fn new(width: i32) -> Self {
        let tiles = usize::try_from(width.max(SCREEN_WIDTH / TILE)).unwrap_or(0);
        Self {
            row_bytes: (tiles + 1) * 2,
        }
    }

    /// I byte di un piano.
    #[must_use]
    pub fn plane_bytes(self) -> usize {
        self.row_bytes * SCREEN_HEIGHT.unsigned_abs() as usize
    }

    /// I byte di tutti i piani, uno dopo l'altro.
    #[must_use]
    pub fn bytes(self) -> usize {
        self.plane_bytes() * PLANES
    }

    /// Dove comincia la casella `(x, y)` del livello nel primo piano, se sta sullo schermo: le righe
    /// del livello si contano dal fondo, quelle dello schermo dalla cima.
    fn tile_offset(self, x: i32, y: i32) -> Option<usize> {
        let top = SCREEN_HEIGHT - TILE * (y + 1);
        let column = usize::try_from(x + 1).ok()?;
        let line = usize::try_from(top).ok()?;
        Some(line * self.row_bytes + column * 2)
    }
}

/// Disegna tutto il livello, cibi compresi, in `planes`, che è vuoto e lungo [`Geometry::bytes`].
pub fn paint_level(planes: &mut [u8], geometry: Geometry, level: &Level) {
    for y in 0..level.height() {
        for x in 0..level.width() {
            paint_tile(planes, geometry, x, y, look(level, x, y));
        }
    }
    for (tile, _) in level.foods() {
        paint_tile(planes, geometry, tile.x, tile.y, Look::Fruit);
    }
}

/// Disegna la casella `(x, y)` del livello con l'aspetto `look`, che sostituisce quello di prima.
pub fn paint_tile(planes: &mut [u8], geometry: Geometry, x: i32, y: i32, look: Look) {
    let Some(start) = geometry.tile_offset(x, y) else {
        return;
    };
    let rows = TILE.unsigned_abs() as usize;
    for row in 0..rows {
        let words = row_words(look, row);
        for (plane, word) in words.into_iter().enumerate() {
            let at = plane * geometry.plane_bytes() + start + row * geometry.row_bytes;
            planes[at..at + 2].copy_from_slice(&word.to_be_bytes());
        }
    }
}

/// Le quattro parole, una per piano, di una riga di una casella: il bit `p` del colore di ogni
/// punto va nel piano `p`, il primo punto nel bit più alto.
fn row_words(look: Look, row: usize) -> [u16; PLANES] {
    let mut words = [0; PLANES];
    for x in 0..16 {
        let colour = pixel(look, x, row);
        for (plane, word) in words.iter_mut().enumerate() {
            if colour >> plane & 1 == 1 {
                *word |= 0x8000 >> x;
            }
        }
    }
    words
}

#[cfg(test)]
mod tests;
