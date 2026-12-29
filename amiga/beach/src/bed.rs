//! Il letto, animato, nei bitplane del livello (ADR 0048).
//!
//! È largo e alto una casella e mezza, centrato sulla sua: comincia 8 punti prima, cioè a un byte
//! giusto. Cambiare quadro è scrivere i byte dove almeno un quadro ha qualcosa, senza leggere né
//! cancellare prima; gli altri byte, dove può esserci la terra vicina, non si toccano.

use dinoshark_core::Level;

use crate::TILE;
use crate::art::{BED, symbol};
use crate::planes::{Geometry, PLANES};
use crate::view::BLOCK;

/// La larghezza in punti, e da dove comincia rispetto alla sua casella.
pub const WIDTH: i32 = TILE * 3 / 2;
pub const LEFT: i32 = (TILE - WIDTH) / 2;
/// I quadri dell'animazione.
pub const FRAMES: usize = BED.len();
/// Quanti quadri dello schermo dura un quadro dell'animazione: un respiro dura circa due secondi.
pub const PACE: u32 = 12;

const ROWS: usize = BED[0].len();
const BYTES: usize = WIDTH.unsigned_abs() as usize / 8;

/// Le righe del letto in un piano.
type Rows = [[u8; BYTES]; ROWS];

/// I quadri pronti per i bitplane, piano per piano, e i byte toccati da almeno un quadro.
static CELLS: [[Rows; PLANES]; FRAMES] = SHAPES.0;
static COVER: Rows = SHAPES.1;

const SHAPES: ([[Rows; PLANES]; FRAMES], Rows) = {
    let mut cells = [[[[0; BYTES]; ROWS]; PLANES]; FRAMES];
    let mut cover = [[0; BYTES]; ROWS];
    let mut at = 0;
    while at < FRAMES * ROWS * 8 * BYTES {
        let (frame, row, column) = (
            at / (ROWS * 8 * BYTES),
            at / (8 * BYTES) % ROWS,
            at % (8 * BYTES),
        );
        let colour = symbol(BED[frame][row].as_bytes()[column]);
        let point = 0x80_u8 >> (column % 8);
        let mut plane = 0;
        while plane < PLANES {
            if colour >> plane & 1 == 1 {
                cells[frame][plane][row][column / 8] |= point;
                cover[row][column / 8] |= point;
            }
            plane += 1;
        }
        at += 1;
    }
    (cells, cover)
};

/// La casella del letto del livello.
#[must_use]
pub fn tile(level: &Level) -> Option<(i32, i32)> {
    level.bed().map(|bed| (bed.x.floor(), bed.y.floor()))
}

/// Il quadro da disegnare al quadro `time` dello schermo; `None` se resta quello di prima.
#[must_use]
pub fn turn(time: u32) -> Option<usize> {
    let frame = usize::try_from(time / PACE).unwrap_or(0) % FRAMES;
    time.is_multiple_of(PACE).then_some(frame)
}

/// Disegna il quadro `frame` del letto nella casella `(x, y)`, al posto di quello che c'è. Quello
/// che sta fuori dai bitplane non si disegna.
pub fn make(planes: &mut [u8], geometry: Geometry, (x, y): (i32, i32), frame: usize) {
    let bottom = i32::try_from(geometry.lines).unwrap_or(0) - TILE * y;
    let (Ok(bottom), Ok(left)) = (
        usize::try_from(bottom),
        usize::try_from((BLOCK + TILE * x + LEFT) / 8),
    ) else {
        return;
    };
    if bottom < ROWS || bottom > geometry.lines || left + BYTES > geometry.row_bytes {
        return;
    }
    for (plane, rows) in CELLS[frame % FRAMES].iter().enumerate() {
        let start = plane * geometry.plane_bytes() + (bottom - ROWS) * geometry.row_bytes + left;
        let lines = planes[start..].chunks_mut(geometry.row_bytes);
        for (line, (bytes, cover)) in lines.zip(rows.iter().zip(&COVER)) {
            for (point, (byte, covered)) in line.iter_mut().zip(bytes.iter().zip(cover)) {
                if *covered != 0 {
                    *point = *byte;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
