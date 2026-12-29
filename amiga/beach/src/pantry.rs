//! I cibi, animati, nei bitplane del livello (ADR 0047).
//!
//! Un cibo riempie la sua casella, larga 32 punti: due parole giuste per riga, senza spostamenti. La
//! casella per il resto è vuota, quindi cambiare quadro è scrivere le sue parole, senza leggere né
//! cancellare prima: a metà lavoro si vede al più un pezzo del quadro di prima.

use dinoshark_core::Food;

use crate::TILE;
use crate::art::{FOODS, symbol};
use crate::ink;
use crate::planes::{Geometry, PLANES};
use crate::view::BLOCK;

/// Le righe di un cibo, e le parole di una riga in un piano.
const ROWS: usize = TILE.unsigned_abs() as usize;
const WORDS: usize = ROWS / 16;
/// I quadri dell'animazione.
pub const FRAMES: usize = FOODS[0].len();
/// Quanti quadri dello schermo dura un quadro dell'animazione: il giro dura circa un secondo. I cibi
/// si dividono in altrettanti gruppi, uno per quadro dello schermo, e il lavoro resta poco e uguale.
pub const PACE: u32 = 6;

/// Un quadro pronto per i bitplane: le sue righe, piano per piano.
type Cell = [[[u16; WORDS]; ROWS]; PLANES];

// Il compilatore ci mette qualche secondo, ma finisce.
#[allow(long_running_const_eval)]
static CELLS: [[Cell; FRAMES]; FOODS.len()] = {
    let mut all = [[[[[0; WORDS]; ROWS]; PLANES]; FRAMES]; FOODS.len()];
    let mut food = 0;
    while food < FOODS.len() {
        let mut frame = 0;
        while frame < FRAMES {
            all[food][frame] = cell(FOODS[food][frame]);
            frame += 1;
        }
        food += 1;
    }
    all
};

/// Il disegno `rows` diviso nei piani.
const fn cell(rows: &[&str; ROWS]) -> Cell {
    let mut out = [[[0; WORDS]; ROWS]; PLANES];
    let mut row = 0;
    while row < ROWS {
        let points = rows[row].as_bytes();
        let mut column = 0;
        while column < points.len() {
            let colour = symbol(points[column]);
            let mut plane = 0;
            while plane < PLANES {
                if colour >> plane & 1 == 1 {
                    out[plane][row][column / 16] |= 0x8000_u16 >> (column % 16);
                }
                plane += 1;
            }
            column += 1;
        }
        row += 1;
    }
    out
}

/// Il quadro del cibo numero `index` del livello da disegnare adesso, al quadro `time` dello
/// schermo; `None` se non tocca a lui. Cibi vicini sono in punti diversi del giro.
#[must_use]
pub fn turn(index: usize, time: u32) -> Option<usize> {
    let index = u32::try_from(index).unwrap_or(0);
    let step = time / PACE + 3 * index;
    (time % PACE == index % PACE).then(|| usize::try_from(step).unwrap_or(0) % FRAMES)
}

/// Disegna il quadro `frame` di `food` nella casella `(x, y)` del livello, al posto di quello che
/// c'è.
pub fn serve(planes: &mut [u8], geometry: Geometry, (x, y): (i32, i32), food: Food, frame: usize) {
    let food = Food::ALL
        .iter()
        .position(|other| *other == food)
        .unwrap_or(0);
    write(planes, geometry, (x, y), &CELLS[food][frame % FRAMES]);
}

/// Disegna `food` da fermo con l'angolo nel punto `place` dello schermo, sopra quello che c'è.
pub fn lay(planes: &mut [u8], geometry: Geometry, place: (i32, i32), food: Food) {
    let cell = &CELLS[food.index()][0];
    let rows: [[ink::Word; WORDS]; ROWS] = core::array::from_fn(|row| {
        core::array::from_fn(|word| core::array::from_fn(|plane| cell[plane][row][word]))
    });
    ink::draw(planes, geometry, place, &rows);
}

/// Svuota la casella `(x, y)` del livello: il cibo è stato mangiato.
pub fn clear(planes: &mut [u8], geometry: Geometry, tile: (i32, i32)) {
    write(planes, geometry, tile, &[[[0; WORDS]; ROWS]; PLANES]);
}

/// Scrive `cell` nella casella `(x, y)`; fuori dai bitplane non scrive niente.
fn write(planes: &mut [u8], geometry: Geometry, (x, y): (i32, i32), cell: &Cell) {
    let top = i32::try_from(geometry.lines).unwrap_or(0) - TILE * (y + 1);
    let (Ok(top), Ok(left)) = (
        usize::try_from(top),
        usize::try_from((BLOCK + TILE * x) / 8),
    ) else {
        return;
    };
    if top + ROWS > geometry.lines || left + 2 * WORDS > geometry.row_bytes {
        return;
    }
    for (plane, rows) in cell.iter().enumerate() {
        let start = plane * geometry.plane_bytes() + top * geometry.row_bytes + left;
        let lines = planes[start..].chunks_mut(geometry.row_bytes);
        for (line, words) in lines.zip(rows) {
            for (bytes, word) in line.as_chunks_mut::<2>().0.iter_mut().zip(words) {
                *bytes = word.to_be_bytes();
            }
        }
    }
}

#[cfg(test)]
mod tests;
