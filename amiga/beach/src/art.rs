//! I disegni e i colori, a 24 bit: l'AGA ne ha 8 per rosso, verde e blu.
//!
//! I colori sono quelli dei disegni SVG del gioco. I disegni sono a caratteri, una cifra
//! esadecimale per punto: il colore nella tavolozza, `.` per il trasparente o lo sfondo. Quelli
//! degli sprite (ADR 0029) e dello scenario (ADR 0030) vengono dagli SVG del gioco, ridotti da
//! `make art`.

use dinoshark_core::{Food, Level, Species, Tile};

mod drawings;

pub use drawings::{
    BACKGROUND_COLORS, BACKGROUND_WIDTH, BANDS, EAGLE, EAGLE_DEMON, FROG, FROG_DEMON, HORIZON_LINE,
    MIDDLE_LINE, MOMENTS, OPOSSUM, OPOSSUM_DEMON, SCENERY_COLORS, SPRITE_COLORS,
};

/// I bitplane dello sfondo, uno dopo l'altro: quattro piani di 256 righe larghe
/// [`BACKGROUND_WIDTH`] punti (ADR 0033).
pub static BACKGROUND: &[u8] = include_bytes!("art/background.bin");

/// Una fascia dello sfondo: dalla riga `line` in giù scorre di `speed` 256esimi dei punti del
/// terreno, e da sola di `drift` punti ogni 256 quadri; prende `haze` 256esimi del colore
/// dell'orizzonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub line: usize,
    pub speed: i32,
    pub drift: i32,
    pub haze: u32,
}

/// Un momento della giornata del gioco (ADR 0034): il cielo in cima, a metà e all'orizzonte, e la
/// luce che illumina le cose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub zenith: u32,
    pub middle: u32,
    pub horizon: u32,
    pub light: u32,
}

use crate::TILE;
use crate::planes::{PLANES, PlanarWord, planar};
use crate::view::BLOCK;

fn channel(colour: u32, shift: u32) -> u8 {
    u8::try_from(colour >> shift & 0xFF).unwrap_or(0)
}

/// Un colore a 24 bit nelle due metà a 12 bit che si scrivono nei registri: i 4 bit alti di ogni
/// canale, e poi, con `LOCT` acceso in `BPLCON3`, i 4 bassi.
#[must_use]
pub fn halves(colour: u32) -> (u16, u16) {
    let nibbles = |low: u32| {
        [16, 8, 0].into_iter().fold(0, |word, shift| {
            let nibble = u16::from(channel(colour, shift) >> low & 0xF);
            word << 4 | nibble
        })
    };
    (nibbles(4), nibbles(0))
}

/// I lati liberi di una casella di terra, come nel gioco: ognuno è un bit dell'indice in
/// [`drawings::GROUNDS`].
pub const OPEN_TOP: u8 = 1;
pub const OPEN_RIGHT: u8 = 2;
pub const OPEN_BOTTOM: u8 = 4;
pub const OPEN_LEFT: u8 = 8;

/// Quali lati della casella `(x, y)` sono liberi. Ai lati il mondo continua e sotto il livello c'è
/// altra terra: lì il bordo non si vede.
#[must_use]
pub fn open_sides(level: &Level, x: i32, y: i32) -> u8 {
    let open = |x, y| y >= 0 && !level.is_solid(x, y);
    [
        (OPEN_TOP, open(x, y + 1)),
        (OPEN_RIGHT, open(x + 1, y)),
        (OPEN_BOTTOM, open(x, y - 1)),
        (OPEN_LEFT, open(x - 1, y)),
    ]
    .into_iter()
    .filter(|(_, free)| *free)
    .fold(0, |sides, (side, _)| sides | side)
}

/// Un disegno dello scenario e dove metterlo: lo scostamento, in punti, dall'angolo in alto a
/// sinistra della sua casella, e se va girato. Con lui le sue parole per i bitplane, già pronte:
/// `width` parole per riga, che cominciano dalla parola dei bitplane in cui cade `left`.
///
/// Le parole sono due serie, `words[0]` per le caselle pari e `words[1]` per le dispari: con la
/// casella da 32 punti cominciano tutte all'inizio di una parola e le due serie sono uguali, ma
/// restano separate perché la misura della casella possa cambiare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub rows: &'static [&'static str],
    pub left: i32,
    pub top: i32,
    pub mirrored: bool,
    pub words: [&'static [PlanarWord]; 2],
    pub width: usize,
}

impl Stamp {
    fn new<const ROWS: usize, const WORDS: usize>(
        rows: &'static [&'static str],
        (left, top): (i32, i32),
        mirrored: bool,
        words: &'static [[[PlanarWord; WORDS]; ROWS]; 2],
    ) -> Self {
        Self {
            rows,
            left,
            top,
            mirrored,
            words: [words[0].as_flattened(), words[1].as_flattened()],
            width: WORDS,
        }
    }
}

/// Dove cade il punto `left` di una casella pari e di una dispari dentro la sua parola dei
/// bitplane, che hanno un margine vuoto di 64 punti prima del livello.
// Nel calcolo del compilatore non si può usare `try_from`: i valori stanno fra 0 e 15.
#[allow(clippy::cast_possible_truncation)]
const fn shifts(left: i32) -> [usize; 2] {
    let even = (BLOCK + left).rem_euclid(16).unsigned_abs() as usize;
    let odd = (BLOCK + TILE + left).rem_euclid(16).unsigned_abs() as usize;
    [even, odd]
}

/// Le parole del disegno `rows` per le caselle pari e per quelle dispari, con lo scostamento `left`.
const fn variants<const ROWS: usize, const WORDS: usize>(
    rows: &[&str; ROWS],
    left: i32,
    mirrored: bool,
) -> [[[PlanarWord; WORDS]; ROWS]; 2] {
    let [even, odd] = shifts(left);
    [planar(rows, even, mirrored), planar(rows, odd, mirrored)]
}

/// Lo scostamento del letto, largo 1,6 caselle e centrato sulla sua, e quello dei cibi, larghi 0,7.
/// Il letto, 51 punti da 9 prima della casella, prende quattro parole.
const BED_LEFT: i32 = -(BED_WIDTH - TILE) / 2;
const BED_WIDTH: i32 = TILE * 8 / 5;
// I cibi, larghi 0,7 caselle più il contorno, stanno nel mezzo della loro casella.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const FOOD_CORNER: i32 = (TILE - drawings::FOODS[0].len() as i32) / 2;

/// Le parole per i bitplane di ogni disegno dello scenario, calcolate dal compilatore.
type TileWords<const WORDS: usize> = [[[PlanarWord; WORDS]; TILE_POINTS]; 2];
const TILE_POINTS: usize = TILE.unsigned_abs() as usize;
const FOOD_POINTS: usize = drawings::FOODS[0].len();

/// Le righe dei ciuffi d'erba sopra le caselle di terra (ADR 0035).
const TUFTS: usize = drawings::GROUNDS[0].len() - TILE_POINTS;
/// Le stesse righe, verso l'alto, come coordinata.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const TUFTS_UP: i32 = TUFTS as i32;
/// Le varianti delle caselle di terra.
const GROUND_VARIANTS: usize = drawings::GROUNDS.len() / 16;

static GROUND_WORDS: [[[[PlanarWord; 2]; TILE_POINTS + TUFTS]; 2]; 16 * GROUND_VARIANTS] = {
    let mut all = [[[[[0; 1 + PLANES]; 2]; TILE_POINTS + TUFTS]; 2]; 16 * GROUND_VARIANTS];
    let mut index = 0;
    while index < all.len() {
        all[index] = variants(drawings::GROUNDS[index], 0, false);
        index += 1;
    }
    all
};
static BRIDGE_WORDS: TileWords<2> = variants(&drawings::BRIDGE, 0, false);
static BRIDGE_START_WORDS: TileWords<2> = variants(&drawings::BRIDGE_END, 0, false);
static BRIDGE_FINISH_WORDS: TileWords<2> = variants(&drawings::BRIDGE_END, 0, true);
static BED_WORDS: TileWords<4> = variants(&drawings::BED, BED_LEFT, false);
static FOOD_WORDS: [[[[PlanarWord; 2]; FOOD_POINTS]; 2]; 31] = {
    let mut all = [[[[[0; 1 + PLANES]; 2]; FOOD_POINTS]; 2]; 31];
    let mut index = 0;
    while index < all.len() {
        all[index] = variants(drawings::FOODS[index], FOOD_CORNER, false);
        index += 1;
    }
    all
};

/// La variante della casella di terra `(x, y)`: cambia in modo irregolare, perché non si veda un
/// motivo che si ripete.
#[must_use]
pub fn ground_variant(x: i32, y: i32) -> usize {
    let mixed = x
        .wrapping_mul(7)
        .wrapping_add(y.wrapping_mul(13))
        .rem_euclid(5);
    usize::from(mixed < 2) % GROUND_VARIANTS
}

/// Il disegno della casella `(x, y)` del livello, se c'è. I cibi non sono caselle: vedi
/// [`food_stamp`].
#[must_use]
pub fn tile_stamp(level: &Level, x: i32, y: i32) -> Option<Stamp> {
    let bridge = |x| level.tile(x, y) == Tile::Bridge;
    let corner = (0, 0);
    match level.tile(x, y) {
        Tile::Solid => {
            let index = 16 * ground_variant(x, y) + usize::from(open_sides(level, x, y));
            // I ciuffi d'erba salgono nella casella sopra.
            Some(Stamp::new(
                drawings::GROUNDS[index],
                (0, -TUFTS_UP),
                false,
                &GROUND_WORDS[index],
            ))
        }
        // I capi del ponte: la nuvola sta dalla parte dove il ponte finisce.
        Tile::Bridge if !bridge(x - 1) => Some(Stamp::new(
            &drawings::BRIDGE_END,
            corner,
            false,
            &BRIDGE_START_WORDS,
        )),
        Tile::Bridge if !bridge(x + 1) => Some(Stamp::new(
            &drawings::BRIDGE_END,
            corner,
            true,
            &BRIDGE_FINISH_WORDS,
        )),
        Tile::Bridge => Some(Stamp::new(&drawings::BRIDGE, corner, false, &BRIDGE_WORDS)),
        Tile::Bed => Some(Stamp::new(&drawings::BED, (BED_LEFT, 0), false, &BED_WORDS)),
        Tile::Empty => None,
    }
}

/// Il disegno di un cibo, largo 0,7 caselle, al centro della sua casella.
#[must_use]
pub fn food_stamp(food: Food) -> Stamp {
    let index = Food::ALL
        .iter()
        .position(|other| *other == food)
        .unwrap_or(0);
    Stamp::new(
        drawings::FOODS[index],
        (FOOD_CORNER, FOOD_CORNER),
        false,
        &FOOD_WORDS[index],
    )
}

/// Le pose del dinoshark, come nel gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pose {
    Stand,
    Breathe,
    Walk0,
    Walk1,
    Walk2,
    Walk3,
    Walk4,
    Walk5,
    Walk6,
    Walk7,
    Jump,
    Fall,
}

impl Pose {
    pub const ALL: [Self; 12] = [
        Self::Stand,
        Self::Breathe,
        Self::Walk0,
        Self::Walk1,
        Self::Walk2,
        Self::Walk3,
        Self::Walk4,
        Self::Walk5,
        Self::Walk6,
        Self::Walk7,
        Self::Jump,
        Self::Fall,
    ];
    /// Gli otto passi, in ordine.
    pub const WALK: [Self; 8] = [
        Self::Walk0,
        Self::Walk1,
        Self::Walk2,
        Self::Walk3,
        Self::Walk4,
        Self::Walk5,
        Self::Walk6,
        Self::Walk7,
    ];

    /// Il disegno del dinoshark in questa posa, girato a destra: 48 × 32 punti, con i colori di
    /// [`SPRITE_COLORS`].
    #[must_use]
    pub const fn drawing(self) -> &'static [&'static str; 32] {
        match self {
            Self::Stand => &drawings::DINOSHARK_STAND,
            Self::Breathe => &drawings::DINOSHARK_BREATHE,
            Self::Walk0 => &drawings::DINOSHARK_WALK_0,
            Self::Walk1 => &drawings::DINOSHARK_WALK_1,
            Self::Walk2 => &drawings::DINOSHARK_WALK_2,
            Self::Walk3 => &drawings::DINOSHARK_WALK_3,
            Self::Walk4 => &drawings::DINOSHARK_WALK_4,
            Self::Walk5 => &drawings::DINOSHARK_WALK_5,
            Self::Walk6 => &drawings::DINOSHARK_WALK_6,
            Self::Walk7 => &drawings::DINOSHARK_WALK_7,
            Self::Jump => &drawings::DINOSHARK_JUMP,
            Self::Fall => &drawings::DINOSHARK_FALL,
        }
    }
}

/// Gli animaletti di Sunny Land (ADR 0041): ogni specie del gioco ne prende uno, secondo come si
/// muove.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Creature {
    Opossum,
    Frog,
    Eagle,
}

impl Creature {
    pub const ALL: [Self; 3] = [Self::Opossum, Self::Frog, Self::Eagle];

    /// L'animaletto di una specie: il folletto vola, come l'aquila; il granchio e il riccio
    /// corrono, come l'opossum; la lumaca e il pinguino vanno piano, a salti come la rana.
    #[must_use]
    pub const fn of(species: Species) -> Self {
        match species {
            Species::Imp => Self::Eagle,
            Species::Crab | Species::Hedgehog => Self::Opossum,
            Species::Snail | Species::Penguin => Self::Frog,
        }
    }

    /// I quadri dell'animaletto.
    #[must_use]
    pub const fn frames(self) -> usize {
        match self {
            Self::Opossum => drawings::OPOSSUM.len(),
            Self::Frog => drawings::FROG.len(),
            Self::Eagle => drawings::EAGLE.len(),
        }
    }

    /// La larghezza e l'altezza dei disegni, in punti.
    #[must_use]
    pub const fn size(self) -> (usize, usize) {
        match self {
            Self::Opossum => (drawings::OPOSSUM_0[0].len(), drawings::OPOSSUM_0.len()),
            Self::Frog => (drawings::FROG_0[0].len(), drawings::FROG_0.len()),
            Self::Eagle => (drawings::EAGLE_0[0].len(), drawings::EAGLE_0.len()),
        }
    }

    /// Il quadro da mostrare: l'opossum corre con i passi, un quadro ogni 4 punti di strada; la rana
    /// salta e l'aquila batte le ali col tempo, un quadro ogni 6 quadri dello schermo.
    #[must_use]
    pub fn frame(self, x: i32, time: u32) -> usize {
        let step = match self {
            Self::Opossum => x.unsigned_abs() / 4,
            Self::Frog | Self::Eagle => time / 6,
        };
        usize::try_from(step).unwrap_or(0) % self.frames()
    }
}

/// I simboli dei disegni, come li scrive `amiga/artgen`: `.` vale 0, poi uno per colore fino al
/// 63; fino al 15 sono le cifre esadecimali.
pub const ALPHABET: &[u8; 64] = b".123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ#@";

/// Il colore di ogni carattere, calcolato dal compilatore: 0 per quelli fuori da [`ALPHABET`].
const SYMBOLS: [u8; 256] = {
    let mut table = [0; 256];
    let mut index = 0;
    while index < ALPHABET.len() {
        // Nel calcolo del compilatore non si può usare `try_from`; l'indice è sotto 64.
        #[allow(clippy::cast_possible_truncation)]
        let value = index as u8;
        table[ALPHABET[index] as usize] = value;
        index += 1;
    }
    table
};

/// Il colore di un simbolo di un disegno; ogni carattere fuori da [`ALPHABET`] vale 0.
#[must_use]
pub const fn symbol(character: u8) -> u8 {
    SYMBOLS[character as usize]
}

#[cfg(test)]
mod tests;
