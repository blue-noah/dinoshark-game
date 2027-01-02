//! Lo sfondo a fasce, il secondo playfield: al mare nuvole, isole, mare e dune dei piani del gioco, ognuna
//! con la sua velocità (ADR 0033).
//!
//! I suoi quattro bitplane sono larghi un margine di 64 punti, lo sfondo, che si ripete, e altri
//! 384 punti, la sua copia, perché lo schermo e l'ultimo blocco letto non escano mai dalla riga.

use crate::SCREEN_WIDTH;
use crate::art::{BACKGROUND_ROWS, BACKGROUND_WIDTH, BANDS, Backcloth, Band, MOST_LIFT};
#[cfg(not(target_arch = "m68k"))]
use crate::place::Place;
use crate::view::{BLOCK, FINE, Fetch};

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

/// I byte dello sfondo com'è nel file dei dati: quattro piani uno dopo l'altro, senza margini.
pub const SOURCE_BYTES: usize = SOURCE_ROW_BYTES * BACKGROUND_ROWS * PLANES;
/// Dove si leggono, in fondo ai bitplane: da lì [`paint_part`] li allarga senza altra memoria.
pub const SOURCE_AT: usize = BYTES - SOURCE_BYTES;
// Ogni riga scritta finisce prima della prossima da leggere, fino all'ultima.
const _: () = assert!(SOURCE_AT + SOURCE_ROW_BYTES >= ROW_BYTES);
const _: () = assert!(SOURCE_ROW_BYTES <= ROW_BYTES);

/// Lo sfondo di `place`, per il file dei dati.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn source(place: Place) -> &'static [u8] {
    match place {
        Place::Beach => include_bytes!("art/background-beach.bin"),
        Place::Forest => include_bytes!("art/background-forest.bin"),
    }
}

/// Le righe che si scrivono insieme, e in quanti pezzi si scrive lo sfondo.
const PART_ROWS: usize = 8;
pub const PARTS: usize = (PLANES * BACKGROUND_ROWS).div_ceil(PART_ROWS);

/// Scrive in `planes`, lungo [`BYTES`] e con lo sfondo letto da [`SOURCE_AT`] in poi, il pezzo `part`
/// di [`PARTS`]: ogni riga ripete lo sfondo dal margine in poi. I pezzi vanno scritti in ordine.
pub fn paint_part(planes: &mut [u8], part: usize) {
    let margin = BLOCK.unsigned_abs() as usize / 8;
    let first = part * PART_ROWS;
    for line in first..(first + PART_ROWS).min(PLANES * BACKGROUND_ROWS) {
        // L'ultima riga si scrive proprio dov'è: prima se ne fa una copia.
        let mut source = [0; SOURCE_ROW_BYTES];
        source.copy_from_slice(&planes[SOURCE_AT + line * SOURCE_ROW_BYTES..][..SOURCE_ROW_BYTES]);
        let row = &mut planes[line * ROW_BYTES..][..ROW_BYTES];
        // Il margine è la fine dello sfondo, poi lo sfondo intero e di nuovo il suo inizio.
        let (start, rest) = row.split_at_mut(margin);
        start.copy_from_slice(&source[SOURCE_ROW_BYTES - margin..]);
        let (picture, copy) = rest.split_at_mut(SOURCE_ROW_BYTES);
        picture.copy_from_slice(&source);
        copy.copy_from_slice(&source[..copy.len()]);
    }
}

/// Dove è arrivata la fascia `band` con il terreno scorso di `scroll` punti, dopo `frames` quadri:
/// un punto dello sfondo, che si ripete ogni [`BACKGROUND_WIDTH`]. Tutti in quarti di punto; ma il vento
/// sposta di punti interi, così sole, luna e stelle, disegnati nella fascia, restano fermi (ADR 0071).
#[must_use]
pub fn scroll(band: Band, scroll: i32, frames: u32) -> i32 {
    // Lo sfondo è largo una potenza di due: se il conto del vento passa i 32 bit, il punto resta giusto.
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    const WIDTH: i32 = FINE * BACKGROUND_WIDTH as i32;
    const _: () = assert!(WIDTH.count_ones() == 1);
    let ground = (scroll * band.speed) >> 8;
    let wind = frames.cast_signed().wrapping_mul(band.drift) >> 8;
    (ground + FINE * wind) & (WIDTH - 1)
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

/// Come leggere ogni fascia di `cloth`, dall'alto, con il terreno scorso di `ground` quarti di punto dopo `frames`
/// quadri.
#[must_use]
pub fn fetches(cloth: &Backcloth, ground: i32, frames: u32) -> [Fetch; BANDS] {
    cloth
        .bands
        .map(|band| Fetch::new(scroll(band, ground, frames)))
}

#[cfg(test)]
mod tests;
