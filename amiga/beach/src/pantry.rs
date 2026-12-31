//! I cibi, animati, nei bitplane del livello (ADR 0047).
//!
//! Un cibo riempie la sua casella, larga 32 punti: due parole giuste per riga, senza spostamenti. La
//! casella per il resto è vuota, quindi cambiare quadro è scrivere le sue parole, senza leggere né
//! cancellare prima: a metà lavoro si vede al più un pezzo del quadro di prima.

use dinoshark_core::Food;

use crate::TILE;
use crate::art::FOODS;
#[cfg(not(target_arch = "m68k"))]
use crate::art::symbol;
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

/// Un quadro pronto per i bitplane: le sue righe da 32 punti, piano per piano.
type Cell = [[u32; ROWS]; PLANES];

/// I byte di un quadro, quelli dei primi quadri di tutti i cibi, quelli degli altri quadri di un cibo e
/// di tutti (vedi [`crate::data`]).
const CELL_BYTES: usize = size_of::<Cell>();
pub const STILL_BYTES: usize = FOODS.len() * CELL_BYTES;
pub const FOOD_BYTES: usize = (FRAMES - 1) * CELL_BYTES;
pub const MOVING_BYTES: usize = FOODS.len() * FOOD_BYTES;

/// I cibi letti dal disco: il primo quadro di ognuno e, se si animano, gli altri.
#[derive(Debug, Clone, Copy)]
pub struct Pantry<'a> {
    still: &'a [Cell],
    moving: &'a [Cell],
}

impl<'a> Pantry<'a> {
    /// I cibi nelle parole `still` e `moving`; `moving` è vuoto se restano fermi.
    #[must_use]
    pub fn new(still: &'a [u32], moving: &'a [u32]) -> Self {
        let cells = |words: &'a [u32]| words.as_chunks().0.as_chunks().0;
        Self {
            still: cells(still),
            moving: cells(moving),
        }
    }

    /// Il quadro `frame` di `food`; quello fermo se gli altri non ci sono.
    fn cell(self, food: Food, frame: usize) -> Option<&'a Cell> {
        let food = food.index();
        (frame % FRAMES)
            .checked_sub(1)
            .and_then(|frame| self.moving.get(food * (FRAMES - 1) + frame))
            .or_else(|| self.still.get(food))
    }
}

/// I cibi per il file dei dati: i primi quadri, e poi gli altri cibo per cibo.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn source() -> (Vec<u32>, Vec<u32>) {
    let (mut still, mut moving) = (Vec::new(), Vec::new());
    for frames in FOODS {
        still.extend_from_slice(cell(frames[0]).as_flattened());
        for rows in &frames[1..] {
            moving.extend_from_slice(cell(rows).as_flattened());
        }
    }
    (still, moving)
}

/// Il disegno `rows` diviso nei piani.
#[cfg(not(target_arch = "m68k"))]
const fn cell(rows: &[&str; ROWS]) -> Cell {
    let mut out = [[0; ROWS]; PLANES];
    let mut row = 0;
    while row < ROWS {
        let points = rows[row].as_bytes();
        let mut column = 0;
        while column < points.len() {
            let colour = symbol(points[column]);
            let mut plane = 0;
            while plane < PLANES {
                if colour >> plane & 1 == 1 {
                    out[plane][row] |= 0x8000_0000_u32 >> column;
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
pub fn serve(
    planes: &mut [u8],
    geometry: Geometry,
    pantry: Pantry,
    (x, y): (i32, i32),
    (food, frame): (Food, usize),
) {
    if let Some(cell) = pantry.cell(food, frame) {
        write(planes, geometry, (x, y), cell);
    }
}

/// Disegna `food` da fermo con l'angolo nel punto `place` dello schermo, sopra quello che c'è.
pub fn lay(planes: &mut [u8], geometry: Geometry, pantry: Pantry, place: (i32, i32), food: Food) {
    let Some(cell) = pantry.cell(food, 0) else {
        return;
    };
    let rows: [[ink::Word; WORDS]; ROWS] = core::array::from_fn(|row| {
        core::array::from_fn(|word| core::array::from_fn(|plane| half(cell[plane][row], word)))
    });
    ink::draw(planes, geometry, place, &rows);
}

/// La parola `word` di una riga da 32 punti.
fn half(row: u32, word: usize) -> u16 {
    u16::try_from(row >> (16 * (1 - word)) & 0xFFFF).unwrap_or(0)
}

/// Svuota la casella `(x, y)` del livello: il cibo è stato mangiato.
pub fn clear(planes: &mut [u8], geometry: Geometry, tile: (i32, i32)) {
    change(planes, geometry, tile, |_, _, _| 0);
}

/// I morsi che si vedono prima che il cibo sparisca, e quanti quadri dello schermo dura ognuno.
pub const BITES: usize = 3;
pub const BITE_PACE: u32 = 3;

/// Che cosa resta di un cibo dopo ogni morso, dato da sinistra.
static LEFTOVERS: [[u32; ROWS]; BITES] = {
    // Il centro e il raggio di ogni boccone, e quanti bocconi per morso.
    let bites = [(3, 15, 8), (9, 7, 8), (10, 21, 9), (17, 14, 10)];
    let counts = [1, 3, 4];
    let mut all = [[!0; ROWS]; BITES];
    let mut at = 0;
    while at < BITES * ROWS * 32 {
        let (stage, y, x) = (at / (ROWS * 32), at / 32 % ROWS, at % 32);
        let mut bite = 0;
        while bite < counts[stage] {
            let (left, top, far) = bites[bite];
            if x.abs_diff(left).pow(2) + y.abs_diff(top).pow(2) <= far * far {
                all[stage][y] &= !(0x8000_0000 >> x);
            }
            bite += 1;
        }
        at += 1;
    }
    all
};

/// Toglie al cibo nella casella `(x, y)` il morso numero `bite`, dato da sinistra o da destra.
pub fn bite(planes: &mut [u8], geometry: Geometry, tile: (i32, i32), bite: usize, from_left: bool) {
    let left = &LEFTOVERS[bite % BITES];
    change(planes, geometry, tile, |_, row, old| {
        old & if from_left {
            left[row]
        } else {
            left[row].reverse_bits()
        }
    });
}

/// Un cibo che il dinoshark sta mangiando: il suo numero nel livello, da quale parte, e da quanti
/// quadri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Meal {
    index: usize,
    from_left: bool,
    age: u32,
}

/// Quanti cibi si possono mangiare insieme; con uno in più il primo sparisce subito.
const MEALS: usize = 4;

/// I cibi mangiati da poco, un morso alla volta.
#[derive(Debug, Clone, Default)]
pub struct Table([Option<Meal>; MEALS]);

/// Che cosa cambia nella casella di un cibo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Bite {
        index: usize,
        bite: usize,
        from_left: bool,
    },
    Gone(usize),
}

impl Table {
    /// Il cibo numero `index` è stato mangiato. Se non c'è posto, quello mangiato da più tempo va tolto.
    pub fn start(&mut self, index: usize, from_left: bool) -> Option<Change> {
        let meal = Meal {
            index,
            from_left,
            age: 0,
        };
        let oldest =
            (0..MEALS).max_by_key(|place| self.0[*place].map_or(u32::MAX, |meal| meal.age));
        let gone = self.0[oldest.unwrap_or(0)].replace(meal);
        gone.map(|meal| Change::Gone(meal.index))
    }

    /// Un quadro dopo: che cosa cambia adesso, al più un cibo per quadro.
    pub fn step(&mut self) -> Option<Change> {
        let mut change = None;
        for place in &mut self.0 {
            let Some(meal) = place else {
                continue;
            };
            let due = meal.age.is_multiple_of(BITE_PACE);
            if due && change.is_some() {
                // Aspetta il prossimo quadro.
                continue;
            }
            let bite = usize::try_from(meal.age / BITE_PACE).unwrap_or(BITES);
            let (index, from_left) = (meal.index, meal.from_left);
            meal.age += 1;
            if due && bite < BITES {
                change = Some(Change::Bite {
                    index,
                    bite,
                    from_left,
                });
            } else if due {
                change = Some(Change::Gone(index));
                *place = None;
            }
        }
        change
    }
}

/// Scrive `cell` nella casella `(x, y)`; fuori dai bitplane non scrive niente.
fn write(planes: &mut [u8], geometry: Geometry, tile: (i32, i32), cell: &Cell) {
    change(planes, geometry, tile, |plane, row, _| cell[plane][row]);
}

/// Cambia le righe della casella `(x, y)`, piano per piano; `new` riceve il piano, la riga e quello che
/// c'è. Una riga sono 32 punti: una scrittura sola, perché ogni accesso alla Chip costa.
fn change(
    planes: &mut [u8],
    geometry: Geometry,
    (x, y): (i32, i32),
    new: impl Fn(usize, usize, u32) -> u32,
) {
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
    for plane in 0..PLANES {
        let mut at = plane * geometry.plane_bytes() + top * geometry.row_bytes + left;
        for row in 0..ROWS {
            if let Some(points) = planes[at..].first_chunk_mut::<4>() {
                *points = new(plane, row, u32::from_be_bytes(*points)).to_be_bytes();
            }
            at += geometry.row_bytes;
        }
    }
}

/// I cibi per le prove, come se fossero stati letti.
#[cfg(test)]
pub(crate) mod samples {
    use std::sync::LazyLock;

    use super::{Pantry, source};

    static WORDS: LazyLock<(Vec<u32>, Vec<u32>)> = LazyLock::new(source);

    pub fn pantry() -> Pantry<'static> {
        Pantry::new(&WORDS.0, &WORDS.1)
    }
}

#[cfg(test)]
mod tests;
