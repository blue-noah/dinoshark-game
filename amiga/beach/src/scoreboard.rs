//! Il riepilogo della sera a tutto schermo (ADR 0057): sul cartello con il sole i cibi mangiati oggi
//! e gli animaletti tornati buoni, ognuno con il suo numero; sotto, con il cesto e il cuore alato, i
//! conti dall'inizio. Solo figure e cifre, come nel gioco (ADR 0055).
//!
//! Ha i suoi bitplane, grandi quanto lo schermo: [`Board::paint`] li dipinge un pezzo per quadro
//! mentre il dinoshark si addormenta e nessuno li vede, poi il copper li mostra al posto del livello.
//! Che cosa compare e quando lo dice [`Evening`].

use alloc::vec::Vec;

use dinoshark_core::{Food, Species, Tally};

use crate::art::board::{BASKET, DAY_PANEL, DIGITS, HEART, STAR, SUN, TOTAL_PANEL};
use crate::art::{CRITTER_ROWS, CRITTER_WIDTH};
use crate::cast::SLOTS;
use crate::ink::{self, Word, words};
use crate::pantry::{self, Pantry};
use crate::planes::{Geometry, PLANES};
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// I bitplane del riepilogo: lo schermo.
#[must_use]
pub fn geometry() -> Geometry {
    Geometry::new(SCREEN_WIDTH / TILE, SCREEN_HEIGHT / TILE)
}

/// I cartelli sono larghi quanto lo schermo meno 8 punti per parte.
const PANEL_LEFT: i32 = 8;
const PANEL_BYTES: usize = 38;
/// La cornice di un cartello, e lo spazio tra lei e le figure.
const FRAME: i32 = 8;
const AIR: i32 = 4;
/// Quanto è alto il cartello dei totali, quanto dista dall'altro e quanto spunta il sole.
const TOTAL_ROWS: i32 = 48;
const GAP: i32 = 6;
const SUN_ROWS: i32 = 21;
/// Una figura con il suo numero: i cibi in file da sei, gli animaletti in una fila sola.
const FOOD_CELL: (i32, i32) = (48, 34);
const FOODS_IN_ROW: usize = 6;
const FOOD_ROWS: usize = 3;
const CRITTER_CELL: (i32, i32) = (72, 42);
/// Il cartello di una giornata vuota ha posto per il dinoshark.
const LEAST_CONTENT: i32 = 48;

/// Una cifra occupa 9 punti, più il contorno dell'ultima.
const DIGIT_STEP: i32 = 9;
const DIGIT_ROWS: i32 = 15;
/// Il blu del cartello dei totali.
const TOTAL_COLOUR: u8 = 13;
/// Dove stanno le figure e i numeri dei totali.
const BASKET_X: i32 = 34;
const FOODS_X: i32 = 66;
const HEART_X: i32 = 164;
const CRITTERS_X: i32 = 214;

/// Le righe dipinte in un quadro: tutto lo schermo sono [`BANDS`] quadri, poi ci sono le figure.
const BAND_ROWS: i32 = 8;
const BANDS: usize = 32;
/// I pezzi da dipingere, uno per quadro, prima di mostrare il riepilogo.
pub const PIECES: usize = BANDS + 11;

/// Un cartello in nove pezzi: riga per riga i tre byte di ogni piano, a sinistra, in mezzo e a destra.
type Panel = [[[u8; 3]; PLANES]; 24];
static DAY: Panel = panel(&DAY_PANEL);
static TOTAL: Panel = panel(&TOTAL_PANEL);
static SUN_WORDS: [[Word; 2]; 21] = words(&SUN);
static HEART_WORDS: [[Word; 3]; 32] = words(&HEART);
static BASKET_WORDS: [[Word; 2]; 28] = words(&BASKET);
static STAR_WORDS: [[Word; 1]; 8] = words(&STAR);
static DIGIT_WORDS: [[[Word; 1]; 15]; 10] = {
    let mut all = [[[[0; PLANES]; 1]; 15]; 10];
    let mut digit = 0;
    while digit < all.len() {
        all[digit] = words(&DIGITS[digit]);
        digit += 1;
    }
    all
};

const fn panel(rows: &[&str; 24]) -> Panel {
    let drawing: [[Word; 2]; 24] = words(rows);
    let mut out = [[[0; 3]; PLANES]; 24];
    let mut row = 0;
    while row < 24 {
        let mut plane = 0;
        while plane < PLANES {
            let [left, middle] = drawing[row][0][plane].to_be_bytes();
            out[row][plane] = [left, middle, drawing[row][1][plane].to_be_bytes()[0]];
            plane += 1;
        }
        row += 1;
    }
    out
}

/// Una figura della giornata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Food(Food),
    Critter(Species),
}

/// Una figura, quante volte e l'angolo in alto a sinistra del suo posto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub item: Item,
    pub count: u32,
    pub x: i32,
    pub y: i32,
}

/// Il riepilogo di una giornata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// Che cosa compare, in ordine: prima i cibi, poi gli animaletti.
    pub entries: Vec<Entry>,
    /// La prima riga del cartello di oggi e di quello dei totali.
    day_top: i32,
    total_top: i32,
    /// I totali dei cibi e degli animaletti prima di oggi, e la giornata di oggi.
    before: [u32; 2],
    today: [u32; 2],
}

/// Disegna metà della figura `rows`, che ha l'angolo in alto a sinistra in `(x, y)`: quella di sopra se
/// `part` è 0, poi quella di sotto.
fn half<const WORDS: usize>(
    planes: &mut [u8],
    (x, y): (i32, i32),
    rows: &[[Word; WORDS]],
    part: usize,
) {
    let (top, bottom) = rows.split_at(rows.len() / 2);
    if part == 0 {
        ink::draw(planes, geometry(), (x, y), top);
    } else {
        ink::draw(planes, geometry(), (x, y + coordinate(top.len())), bottom);
    }
}

impl Board {
    /// Il riepilogo della giornata `today`, con i conti `before` di tutte le altre.
    ///
    /// C'è posto per 18 cibi diversi, più di quanti ne ha un livello, e per tanti animaletti quante
    /// sono le coppie di sprite: gli altri contano solo nei totali.
    #[must_use]
    pub fn new(before: &Tally, today: &Tally) -> Self {
        let foods: Vec<(Item, u32)> = Food::ALL
            .into_iter()
            .map(|food| (Item::Food(food), today.food(food)))
            .filter(|(_, count)| *count > 0)
            .take(FOODS_IN_ROW * FOOD_ROWS)
            .collect();
        let critters: Vec<(Item, u32)> = Species::ALL
            .into_iter()
            .map(|species| (Item::Critter(species), today.critter(species)))
            .filter(|(_, count)| *count > 0)
            .take(SLOTS)
            .collect();
        // File lunghe uguali: sette cibi sono quattro e tre, non sei e uno.
        let rows = foods.len().div_ceil(FOODS_IN_ROW);
        let in_row = foods.len().div_ceil(rows.max(1)).max(1);
        let content = coordinate(rows) * FOOD_CELL.1
            + if critters.is_empty() {
                0
            } else {
                CRITTER_CELL.1
            };
        let day_rows = content.max(LEAST_CONTENT) + 2 * (FRAME + AIR);
        let day_top = (SCREEN_HEIGHT - SUN_ROWS - day_rows - GAP - TOTAL_ROWS) / 2 + SUN_ROWS;
        let mut entries = Vec::with_capacity(foods.len() + critters.len());
        let mut y = day_top + (day_rows - content) / 2;
        let lines = foods
            .chunks(in_row)
            .map(|line| (line, FOOD_CELL))
            .chain(critters.chunks(SLOTS).map(|line| (line, CRITTER_CELL)));
        for (line, (width, height)) in lines {
            let left = (SCREEN_WIDTH - coordinate(line.len()) * width) / 2;
            entries.extend(line.iter().enumerate().map(|(index, (item, count))| Entry {
                item: *item,
                count: *count,
                x: left + coordinate(index) * width,
                y,
            }));
            y += height;
        }
        Self {
            entries,
            day_top,
            total_top: day_top + day_rows + GAP,
            before: [before.all_foods(), before.all_critters()],
            today: [today.all_foods(), today.all_critters()],
        }
    }

    /// Dove si siede il dinoshark, largo `width` punti e alto `rows`, se oggi non c'è niente da
    /// contare.
    #[must_use]
    pub fn guest(&self, width: i32, rows: i32) -> Option<(i32, i32)> {
        let middle = i32::midpoint(self.day_top, self.total_top - GAP);
        self.entries
            .is_empty()
            .then_some(((SCREEN_WIDTH - width) / 2, middle - rows / 2))
    }

    /// Dipinge il pezzo `piece` di [`PIECES`]: prima i due cartelli, a fasce di otto righe che
    /// cancellano il riepilogo di ieri, poi le figure e i totali di stamattina.
    pub fn paint(&self, planes: &mut [u8], piece: usize) {
        let to = geometry();
        let middle = self.total_top + TOTAL_ROWS / 2;
        match piece.checked_sub(BANDS) {
            None => {
                let first = coordinate(piece) * BAND_ROWS;
                for line in first..first + BAND_ROWS {
                    self.line(planes, line);
                }
            }
            // Le figure si fanno in due metà: intere, sull'A1200 di serie, prendono un terzo di quadro.
            Some(part @ 0..=1) => half(planes, (144, self.day_top - SUN_ROWS), &SUN_WORDS, part),
            Some(part @ 2..=3) => half(planes, (BASKET_X, middle - 14), &BASKET_WORDS, part - 2),
            Some(part @ 4..=5) => half(planes, (HEART_X, middle - 16), &HEART_WORDS, part - 4),
            Some(star @ 6..=8) => {
                let (x, y) = [(150, -14), (290, 5), (18, -15)][star - 6];
                ink::draw(planes, to, (x, middle + y), &STAR_WORDS);
            }
            Some(9) => self.total(planes, Total::Foods, self.before[0]),
            Some(10) => self.total(planes, Total::Critters, self.before[1]),
            Some(_) => {}
        }
    }

    /// Scrive la riga `line` dello schermo: quella di un cartello, o vuota.
    fn line(&self, planes: &mut [u8], line: i32) {
        let to = geometry();
        let Ok(at) = usize::try_from(line) else {
            return;
        };
        let day = (&DAY, self.day_top, self.total_top - GAP);
        let total = (&TOTAL, self.total_top, self.total_top + TOTAL_ROWS);
        let row = [day, total]
            .into_iter()
            .find(|(_, top, end)| (*top..*end).contains(&line))
            .map(|(panel, top, end)| &panel[slice(line - top, end - top)]);
        for plane in 0..PLANES {
            let start = plane * to.plane_bytes() + at * to.row_bytes;
            let bytes = &mut planes[start..start + to.row_bytes];
            bytes.fill(0);
            if let Some(row) = row {
                let [left, middle, right] = row[plane];
                let first = usize::try_from((crate::view::BLOCK + PANEL_LEFT) / 8).unwrap_or(0);
                let bytes = &mut bytes[first..first + PANEL_BYTES];
                bytes.fill(middle);
                bytes[0] = left;
                bytes[PANEL_BYTES - 1] = right;
            }
        }
    }

    /// Disegna la figura numero `index` con il suo numero in basso a destra, attaccato a lei: più
    /// lontano sembrerebbe della figura dopo. Gli animaletti sono
    /// sprite: qui c'è solo il numero.
    pub fn show(&self, planes: &mut [u8], pantry: Pantry, index: usize) {
        let Some(entry) = self.entries.get(index) else {
            return;
        };
        let (width, height) = match entry.item {
            Item::Food(food) => {
                pantry::lay(planes, geometry(), pantry, (entry.x, entry.y), food);
                (TILE - 3, TILE)
            }
            Item::Critter(_) => (coordinate(CRITTER_WIDTH) - 2, coordinate(CRITTER_ROWS)),
        };
        let digits = Digits::new(entry.count);
        let place = (entry.x + width, entry.y + height - DIGIT_ROWS);
        digits.draw(planes, place);
    }

    /// Scrive `value` al posto del totale `which`.
    pub fn total(&self, planes: &mut [u8], which: Total, value: u32) {
        let digits = Digits::new(value);
        let x = match which {
            Total::Foods => FOODS_X,
            Total::Critters => CRITTERS_X,
        };
        let place = (x, self.total_top + (TOTAL_ROWS - DIGIT_ROWS) / 2);
        // I conti salgono soltanto: il numero di prima non è mai più largo di questo.
        let width = usize::try_from(digits.width()).unwrap_or(0).div_ceil(16);
        let rows = DIGITS[0].len();
        ink::fill(planes, geometry(), place, (width, rows), TOTAL_COLOUR);
        digits.draw(planes, place);
    }
}

/// La riga del cartello di 24 righe da usare per la riga `row` di uno alto `rows`: le prime e le
/// ultime otto sono la cornice, in mezzo se ne ripete una.
fn slice(row: i32, rows: i32) -> usize {
    let at = if row < 8 {
        row
    } else if row >= rows - 8 {
        24 - (rows - row)
    } else {
        8
    };
    usize::try_from(at).unwrap_or(0)
}

fn coordinate(value: usize) -> i32 {
    i32::try_from(value).unwrap_or(0)
}

/// Il quadro in cui sta un animaletto dentro il suo posto: a sinistra, con il numero accanto.
const _: () = assert!(CRITTER_WIDTH == 48);

/// Le cifre di un numero, dalla prima. Oltre 99 999 il numero resta lì: è il posto che c'è.
struct Digits {
    digits: [u8; 5],
    first: usize,
}

const MOST: u32 = 99_999;

impl Digits {
    fn new(value: u32) -> Self {
        let mut digits = [0; 5];
        let mut left = value.min(MOST);
        let mut first = digits.len();
        while first > 0 && (left > 0 || first == digits.len()) {
            first -= 1;
            digits[first] = u8::try_from(left % 10).unwrap_or(0);
            left /= 10;
        }
        Self { digits, first }
    }

    fn width(&self) -> i32 {
        coordinate(self.digits.len() - self.first) * DIGIT_STEP + 1
    }

    fn draw(&self, planes: &mut [u8], (x, y): (i32, i32)) {
        for (index, digit) in self.digits[self.first..].iter().enumerate() {
            ink::draw(
                planes,
                geometry(),
                (x + coordinate(index) * DIGIT_STEP, y),
                &DIGIT_WORDS[usize::from(*digit)],
            );
        }
    }
}

/// I due conti dall'inizio del gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Total {
    Foods,
    Critters,
}

/// Quello che c'è da disegnare in un quadro: al massimo un pezzo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Nothing,
    /// La figura con quel numero.
    Item(usize),
    /// Un conto e il suo valore.
    Total(Total, u32),
}

/// I quadri da quando si vede il riepilogo alla prima figura, e tra una figura e l'altra.
pub const FIRST_ITEM: u32 = 25;
pub const ITEM_PACE: u32 = 14;
/// Il conto sale di uno scatto ogni tanto, e in non più di [`COUNT_STEPS`] scatti.
const COUNT_PACE: u32 = 5;
const COUNT_STEPS: u32 = 12;
/// Visto tutto, una pressione conta solo dopo un attimo; senza pressioni si va avanti da soli.
pub const REST: u32 = 35;
pub const HOLD: u32 = 200;
/// Quanto salta una figura appena comparsa, quadro per quadro.
const HOP: [i32; 10] = [2, 0, -3, -5, -6, -6, -5, -3, -1, 0];

/// Il riepilogo mentre si guarda: un quadro alla volta, un pezzo per quadro.
///
/// Il fuoco mostra subito tutto, e la volta dopo fa proseguire. Conta solo una pressione nuova, e non
/// prima che compaia la prima figura: chi sta ancora saltando nel letto non perde niente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evening {
    clock: u32,
    held: bool,
    hurry: bool,
    items: usize,
    last_item: u32,
    /// Quanto è già salito ogni conto.
    counted: [u32; 2],
    /// Quando si è visto tutto.
    complete: Option<u32>,
    done: bool,
}

impl Default for Evening {
    fn default() -> Self {
        Self {
            clock: 0,
            // Il fuoco già premuto quando compare il riepilogo non è una pressione nuova.
            held: true,
            hurry: false,
            items: 0,
            last_item: 0,
            counted: [0; 2],
            complete: None,
            done: false,
        }
    }
}

impl Evening {
    /// Se questo è il quadro in cui compare.
    #[must_use]
    pub fn first(&self) -> bool {
        self.clock <= 1
    }

    /// Un quadro del riepilogo `board`, con il fuoco premuto o no: che cosa disegnare.
    pub fn step(&mut self, board: &Board, fire: bool) -> Task {
        self.clock += 1;
        let pressed = fire && !self.held && self.clock > FIRST_ITEM;
        self.held = fire;
        if let Some(complete) = self.complete {
            let rest = self.clock - complete;
            self.done |= pressed && rest >= REST || rest >= HOLD;
            return Task::Nothing;
        }
        self.hurry |= pressed;
        if self.items < board.entries.len() {
            let next = if self.items == 0 {
                FIRST_ITEM
            } else {
                self.last_item + ITEM_PACE
            };
            if self.clock < next && !self.hurry {
                return Task::Nothing;
            }
            self.last_item = self.clock;
            self.items += 1;
            return Task::Item(self.items - 1);
        }
        for (index, which) in [Total::Foods, Total::Critters].into_iter().enumerate() {
            let (counted, today) = (self.counted[index], board.today[index]);
            if counted == today {
                continue;
            }
            let more = if self.hurry {
                today
            } else if !self.clock.is_multiple_of(COUNT_PACE)
                || self.clock < self.last_item + ITEM_PACE
            {
                return Task::Nothing;
            } else {
                today.div_ceil(COUNT_STEPS)
            };
            self.counted[index] = (counted + more).min(today);
            let value = board.before[index].saturating_add(self.counted[index]);
            return Task::Total(which, value);
        }
        self.complete = Some(self.clock);
        Task::Nothing
    }

    /// Si vede tutto.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.complete.is_some()
    }

    /// Si può andare avanti.
    #[must_use]
    pub fn done(&self) -> bool {
        self.done
    }

    /// Di quanto è spostata in basso la figura numero `index`, che appena comparsa fa un saltello;
    /// `None` se non si vede ancora.
    #[must_use]
    pub fn hop(&self, index: usize) -> Option<i32> {
        if index >= self.items {
            return None;
        }
        let time = usize::try_from(self.clock - self.last_item).unwrap_or(usize::MAX);
        let newest = index + 1 == self.items;
        Some(if newest {
            HOP.get(time).copied().unwrap_or(0)
        } else {
            0
        })
    }
}

#[cfg(test)]
mod tests;
