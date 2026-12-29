//! Disegnare in un punto qualsiasi dei bitplane, e non solo nelle caselle: serve al riepilogo della
//! sera (ADR 0057), che ha figure e cifre dove capita.
//!
//! I punti si contano dal bordo sinistro dello schermo; il margine vuoto dei bitplane si aggiunge
//! qui. Chi disegna fuori dai bitplane non scrive niente.

use crate::art::symbol;
use crate::planes::{Geometry, PLANES};
use crate::view::BLOCK;

/// Una parola di un disegno nei piani: i punti con tutti i bit a zero sono trasparenti.
pub type Word = [u16; PLANES];

/// Il disegno `rows` in parole, calcolato dal compilatore.
#[must_use]
pub const fn words<const ROWS: usize, const WORDS: usize>(
    rows: &[&str; ROWS],
) -> [[Word; WORDS]; ROWS] {
    let mut out = [[[0; PLANES]; WORDS]; ROWS];
    let mut row = 0;
    while row < ROWS {
        let points = rows[row].as_bytes();
        let mut column = 0;
        while column < points.len() {
            let colour = symbol(points[column]);
            let mut plane = 0;
            while plane < PLANES {
                if colour >> plane & 1 == 1 {
                    out[row][column / 16][plane] |= 0x8000_u16 >> (column % 16);
                }
                plane += 1;
            }
            column += 1;
        }
        row += 1;
    }
    out
}

/// Una parola tutta del colore `colour`.
#[must_use]
pub fn solid(colour: u8) -> Word {
    core::array::from_fn(|plane| if colour >> plane & 1 == 1 { 0xFFFF } else { 0 })
}

/// Disegna le righe `rows` con l'angolo in alto a sinistra nel punto `(x, y)`. I punti trasparenti
/// lasciano quello che c'è.
///
/// Si va piano per piano e riga per riga, senza rifare i conti del posto a ogni parola: sull'A1200
/// di serie una moltiplicazione costa quanto tutto il resto.
pub fn draw<const WORDS: usize>(
    planes: &mut [u8],
    geometry: Geometry,
    (x, y): (i32, i32),
    rows: &[[Word; WORDS]],
) {
    let (Ok(left), Ok(top)) = (usize::try_from(x + BLOCK), usize::try_from(y)) else {
        return;
    };
    let (first, shift) = (left / 16 * 2, left % 16);
    if first + 2 * WORDS + 2 > geometry.row_bytes || top >= geometry.lines {
        return;
    }
    let plane_bytes = geometry.plane_bytes();
    let start = top * geometry.row_bytes;
    for (plane, bytes) in planes
        .chunks_exact_mut(plane_bytes)
        .enumerate()
        .take(PLANES)
    {
        let lines = bytes[start..].chunks_exact_mut(geometry.row_bytes);
        for (line, row) in lines.zip(rows) {
            let mut at = first;
            for word in row {
                let mask = word[0] | word[1] | word[2] | word[3];
                // La parola spostata cade a cavallo di due.
                if mask != 0
                    && let Some(bytes) = line.get_mut(at..at + 4)
                    && let Some(bytes) = bytes.first_chunk_mut::<4>()
                {
                    let place = |bits: u16| (u32::from(bits) << 16) >> shift;
                    let old = u32::from_be_bytes(*bytes);
                    *bytes = (old & !place(mask) | place(word[plane])).to_be_bytes();
                }
                at += 2;
            }
        }
    }
}

/// Riempie del colore `colour`, da `(x, y)`, `columns` colonne da 16 punti alte 16 righe al massimo.
pub fn fill(
    planes: &mut [u8],
    geometry: Geometry,
    (x, y): (i32, i32),
    (columns, rows): (usize, usize),
    colour: u8,
) {
    let column = [[solid(colour)]; 16];
    let points = i32::try_from(16 * columns).unwrap_or(0);
    for left in (x..x + points).step_by(16) {
        draw(planes, geometry, (left, y), &column[..rows.min(16)]);
    }
}

#[cfg(test)]
pub(crate) mod tests;
