//! I quattro bitplane del livello, il primo playfield: 15 colori, disegnati una volta sola e poi
//! fatti scorrere.
//!
//! Ogni piano è largo quanto tutto il livello più un blocco vuoto a sinistra, che serve allo
//! scorrimento fine quando lo schermo è all'inizio del livello (vedi [`crate::view::Fetch`]), e alto
//! quanto il livello con il cielo per i salti più alti, o lo schermo se è più alto. Il livello sta in
//! fondo: il cielo è il colore 0. Lo schermo ne mostra le ultime righe, e sale quando il dinoshark salta in alto.

use dinoshark_core::{Level, Pit, Tile};

use crate::art::{Stamp, bridge_stamp, symbol, tile_stamp, water_stamp};
use crate::pantry::Pantry;
use crate::view::BLOCK;
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};
use crate::{bed, pantry};

/// I bitplane del livello: il primo playfield, 15 colori più il trasparente (vedi [`crate::copper`]).
pub const PLANES: usize = 4;

/// Le caselle libere che servono sopra la piattaforma più alta: il salto pieno del dinoshark, il suo
/// corpo e [`crate::view::HEADROOM`] punti di margine (ADR 0060).
const JUMP_TILES: i32 = 4;

/// Le misure dei bitplane di un livello.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    /// I byte di una riga di un piano.
    pub row_bytes: usize,
    /// Le righe di un piano: tutto il livello con il suo cielo, e almeno lo schermo.
    pub lines: usize,
}

impl Geometry {
    /// I bitplane di `level`, con il cielo che serve sopra perché saltando dalla piattaforma più
    /// alta il dinoshark resti sullo schermo.
    #[must_use]
    pub fn of(level: &Level) -> Self {
        let stands = |y: &i32| {
            (0..level.width()).any(|x| matches!(level.tile(x, *y), Tile::Solid | Tile::Bridge))
        };
        let ground = (0..level.height()).rev().find(stands).map_or(0, |y| y + 1);
        Self::new(level.width(), level.height().max(ground + JUMP_TILES))
    }

    /// I bitplane larghi `width` caselle e alti `height`, e almeno quanto lo schermo.
    #[must_use]
    pub fn new(width: i32, height: i32) -> Self {
        let tiles = width.max((SCREEN_WIDTH + TILE - 1) / TILE).unsigned_abs() as usize;
        let block = BLOCK.unsigned_abs() as usize;
        let points = block + tiles * TILE.unsigned_abs() as usize;
        // Il margine vuoto prima del livello, il livello e un blocco in più per l'ultima lettura:
        // l'hardware legge a blocchi da 64 punti, 8 byte, e ogni riga ne è un multiplo.
        Self {
            row_bytes: (points.div_ceil(block) + 1) * 8,
            lines: (height * TILE).max(SCREEN_HEIGHT).unsigned_abs() as usize,
        }
    }

    /// I byte di un piano.
    #[must_use]
    pub fn plane_bytes(self) -> usize {
        self.row_bytes * self.lines
    }

    /// Di quante righe lo schermo può salire sopra il fondo del livello.
    #[must_use]
    pub fn room(self) -> i32 {
        i32::try_from(self.lines).unwrap_or(0) - SCREEN_HEIGHT
    }

    /// I byte di tutti i piani, uno dopo l'altro.
    #[must_use]
    pub fn bytes(self) -> usize {
        self.plane_bytes() * PLANES
    }
}

/// Una parola di un disegno pronta per i bitplane: la maschera dei punti disegnati, poi i loro bit
/// nei sei piani.
pub type PlanarWord = [u16; 1 + PLANES];

/// Il disegno `rows` in parole per i bitplane, calcolato dal compilatore: spostato di `shift` punti
/// (da 0 a 15) a destra nella prima parola, girato se `mirrored`, in `WORDS` parole per riga.
#[must_use]
// Nel calcolo del compilatore non si possono usare `From` e `try_from`: i valori sono piccoli.
#[allow(clippy::cast_lossless, clippy::cast_possible_truncation)]
pub const fn planar<const ROWS: usize, const WORDS: usize>(
    rows: &[&str; ROWS],
    shift: usize,
    mirrored: bool,
) -> [[PlanarWord; WORDS]; ROWS] {
    let mut out = [[[0; 1 + PLANES]; WORDS]; ROWS];
    let mut row = 0;
    while row < ROWS {
        let points = rows[row].as_bytes();
        let mut column = 0;
        while column < points.len() {
            let source = if mirrored {
                points.len() - 1 - column
            } else {
                column
            };
            let colour = symbol(points[source]);
            let bit = shift + column;
            if colour != 0 && bit / 16 < WORDS {
                let point = 0x8000_u16 >> (bit % 16);
                let word = &mut out[row][bit / 16];
                word[0] |= point;
                let mut plane = 0;
                while plane < PLANES {
                    if colour >> plane & 1 == 1 {
                        word[1 + plane] |= point;
                    }
                    plane += 1;
                }
            }
            column += 1;
        }
        row += 1;
    }
    out
}

/// Disegna tutto il livello, letto e cibi compresi, in `planes`, che è vuoto e lungo [`Geometry::bytes`].
pub fn paint_level(planes: &mut [u8], geometry: Geometry, level: &Level, pantry: Pantry) {
    let pits = level.pits();
    for part in 0..level_parts(level, &pits) {
        paint_part(planes, geometry, (level, &pits, true), pantry, part);
    }
}

/// Il primo pezzo che disegna un cibo: solo da lì in poi servono i loro disegni.
#[must_use]
pub fn first_food(level: &Level, pits: &[Pit]) -> usize {
    level_parts(level, pits) - level.foods().len()
}

/// In quanti pezzi si disegna `level`, con le sue buche `pits`: una casella d'acqua, una del livello, il
/// letto, un cibo.
#[must_use]
pub fn level_parts(level: &Level, pits: &[Pit]) -> usize {
    water_tiles(pits) + tiles(level) + 1 + level.foods().len()
}

/// Le caselle d'acqua: ogni buca è piena dal fondo fino a `top` compresa.
fn water_tiles(pits: &[Pit]) -> usize {
    pits.iter()
        .map(|pit| ((pit.right - pit.left) * (pit.top + 1)).unsigned_abs() as usize)
        .sum()
}

fn tiles(level: &Level) -> usize {
    (level.width() * level.height()).unsigned_abs() as usize
}

/// Disegna il pezzo `part` del livello, vicino al mare se `sea`. L'ordine conta: i ponti passano sopra l'acqua, il letto e i
/// cibi sopra tutto.
pub fn paint_part(
    planes: &mut [u8],
    geometry: Geometry,
    (level, pits, sea): (&Level, &[Pit], bool),
    pantry: Pantry,
    part: usize,
) {
    let water = water_tiles(pits);
    let tiles = tiles(level);
    if part < water {
        let mut water = pits.iter().flat_map(|pit| {
            let column = move |x| (0..=pit.top).map(move |y| (x, y, pit.top - y));
            (pit.left..pit.right).flat_map(column)
        });
        if let Some((x, y, depth)) = water.nth(part) {
            paint_stamp(planes, geometry, x, y, water_stamp(x, depth));
        }
    } else if part < water + tiles {
        let at = i32::try_from(part - water).unwrap_or(0);
        let (x, y) = (at % level.width(), at / level.width());
        let pit = |pit: &Pit| y == pit.top && (pit.left..pit.right).contains(&x);
        let stamp = if level.tile(x, y) == Tile::Bridge && pits.iter().any(pit) {
            Some(bridge_stamp(level, x, y, true))
        } else {
            tile_stamp(level, x, y, sea)
        };
        if let Some(stamp) = stamp {
            paint_stamp(planes, geometry, x, y, stamp);
        }
    } else if part == water + tiles {
        if let Some(tile) = bed::tile(level) {
            bed::make(planes, geometry, tile, 0);
        }
    } else if let Some((tile, food)) = level.foods().get(part - water - tiles - 1) {
        pantry::serve(planes, geometry, pantry, (tile.x, tile.y), (*food, 0));
    }
}

/// Disegna `stamp` nella sua posizione rispetto alla casella `(x, y)` del livello, con le sue parole
/// già pronte: ogni parola di ogni piano si legge e si scrive una volta sola. I punti trasparenti
/// lasciano quello che c'è; le parole fuori dai bitplane non si disegnano.
pub fn paint_stamp(planes: &mut [u8], geometry: Geometry, x: i32, y: i32, stamp: Stamp) {
    each_word(geometry, x, y, stamp, |at, word| {
        for plane in 0..PLANES {
            let start = plane * geometry.plane_bytes() + at;
            let old = u16::from_be_bytes([planes[start], planes[start + 1]]);
            let new = old & !word[0] | word[1 + plane];
            planes[start..start + 2].copy_from_slice(&new.to_be_bytes());
        }
    });
}

/// Chiama `visit` con il byte del primo piano e la parola pronta di ogni parola di `stamp` nella
/// casella `(x, y)` che sta nei bitplane e ha qualcosa di disegnato.
fn each_word(
    geometry: Geometry,
    x: i32,
    y: i32,
    stamp: Stamp,
    mut visit: impl FnMut(usize, &PlanarWord),
) {
    let top = i32::try_from(geometry.lines).unwrap_or(0) - TILE * (y + 1) + stamp.top;
    // Il margine vuoto a sinistra sposta il livello di un blocco nei bitplane.
    let first = (BLOCK + TILE * x + stamp.left).div_euclid(16);
    let words = stamp.words[x.rem_euclid(2).unsigned_abs() as usize];
    let columns = geometry.row_bytes / 2;
    for (row, words) in words.chunks(stamp.width.max(1)).enumerate() {
        let Ok(line) = usize::try_from(top + i32::try_from(row).unwrap_or(0)) else {
            continue;
        };
        if line >= geometry.lines {
            continue;
        }
        for (index, word) in words.iter().enumerate() {
            let column = usize::try_from(first + i32::try_from(index).unwrap_or(0));
            let Ok(column) = column else {
                continue;
            };
            if column >= columns || word[0] == 0 {
                continue;
            }
            visit(line * geometry.row_bytes + 2 * column, word);
        }
    }
}

#[cfg(test)]
mod tests;
