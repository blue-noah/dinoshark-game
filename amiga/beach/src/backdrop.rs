//! Lo sfondo a fasce, il secondo playfield: nuvole, isole, mare e dune dei piani del gioco, ognuna
//! con la sua velocità (ADR 0033).
//!
//! I suoi quattro bitplane sono larghi un margine di 64 punti, lo sfondo, che si ripete, e altri
//! 384 punti, la sua copia, perché lo schermo e l'ultimo blocco letto non escano mai dalla riga.

use crate::SCREEN_WIDTH;
use crate::art::{BACKGROUND, BACKGROUND_ROWS, BACKGROUND_WIDTH, BANDS, Band, MOST_LIFT};
use crate::view::{BLOCK, Fetch};

/// I bitplane dello sfondo.
pub const PLANES: usize = 4;
/// I byte di una riga di un piano dello sfondo.
pub const ROW_BYTES: usize = (2 * BLOCK as usize + BACKGROUND_WIDTH + SCREEN_WIDTH as usize) / 8;
/// I byte di un piano.
pub const PLANE_BYTES: usize = ROW_BYTES * BACKGROUND_ROWS;
/// I byte di tutti i piani.
pub const BYTES: usize = PLANE_BYTES * PLANES;
/// I byte di una riga dello sfondo, senza margine e senza copia.
const SOURCE_ROW_BYTES: usize = BACKGROUND_WIDTH / 8;

/// Le righe che si scrivono insieme, e in quanti pezzi si scrive lo sfondo.
const PART_ROWS: usize = 8;
pub const PARTS: usize = PLANES * BACKGROUND_ROWS.div_ceil(PART_ROWS);

/// Scrive in `planes`, lungo [`BYTES`], il pezzo `part` di [`PARTS`] dello sfondo: ogni riga lo ripete
/// dal margine in poi.
pub fn paint_part(planes: &mut [u8], part: usize) {
    let margin = BLOCK.unsigned_abs() as usize / 8;
    let (plane, first) = (part % PLANES, part / PLANES * PART_ROWS);
    for line in first..(first + PART_ROWS).min(BACKGROUND_ROWS) {
        let source =
            &BACKGROUND[(plane * BACKGROUND_ROWS + line) * SOURCE_ROW_BYTES..][..SOURCE_ROW_BYTES];
        let row = &mut planes[plane * PLANE_BYTES + line * ROW_BYTES..][..ROW_BYTES];
        // Il margine è la fine dello sfondo, poi lo sfondo intero e di nuovo il suo inizio.
        let (start, rest) = row.split_at_mut(margin);
        start.copy_from_slice(&source[SOURCE_ROW_BYTES - margin..]);
        let (picture, copy) = rest.split_at_mut(SOURCE_ROW_BYTES);
        picture.copy_from_slice(source);
        copy.copy_from_slice(&source[..copy.len()]);
    }
}

/// Dove è arrivata la fascia `band` con il terreno scorso di `scroll` punti, dopo `frames` quadri:
/// un punto dello sfondo, che si ripete ogni [`BACKGROUND_WIDTH`].
#[must_use]
pub fn scroll(band: Band, scroll: i32, frames: u32) -> i32 {
    let width = i32::try_from(BACKGROUND_WIDTH).unwrap_or(1);
    let frames = i64::from(frames);
    let point = (i64::from(scroll) * i64::from(band.speed) + frames * i64::from(band.drift)) >> 8;
    i32::try_from(point.rem_euclid(i64::from(width))).unwrap_or(0)
}

/// Di quante righe scende la fascia `band` con lo schermo salito di `lift` (ADR 0054).
#[must_use]
pub const fn drop(band: Band, lift: i32) -> usize {
    let lift = if lift < 0 {
        0
    } else if lift > MOST_LIFT {
        MOST_LIFT
    } else {
        lift
    };
    ((lift * band.rise) >> 8).unsigned_abs() as usize
}

/// Come leggere ogni fascia, dall'alto, con il terreno scorso di `ground` punti dopo `frames`
/// quadri.
#[must_use]
pub fn fetches(ground: i32, frames: u32) -> [Fetch; BANDS.len()] {
    BANDS.map(|band| Fetch::new(scroll(band, ground, frames)))
}

#[cfg(test)]
mod tests;
