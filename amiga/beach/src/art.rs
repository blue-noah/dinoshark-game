//! I disegni e i colori, a 24 bit: l'AGA ne ha 8 per rosso, verde e blu.
//!
//! I disegni sono a caratteri, una cifra esadecimale per punto: il colore nella tavolozza, `.` per il
//! trasparente o lo sfondo. Quelli degli sprite (ADR 0029) e dello scenario (ADR 0030) vengono da
//! `amiga/art`, con `make art`.

use dinoshark_core::{Level, Species, Tile};

pub mod board;
pub(crate) mod drawings;
pub mod effects;
pub mod heaven;
pub mod title;
mod water;

pub use drawings::{
    BACKGROUND_ROWS, BACKGROUND_WIDTH, BEACH, BED, FOODS, FOREST, MOMENTS, MOST_LIFT,
    SCENERY_COLORS, SPRITE_COLORS,
};

/// Una fascia dello sfondo, dalla riga `line` dello schermo in giù e dalla riga `row` dei bitplane.
/// Quando lo schermo sale scende di `rise` 256esimi di quelle righe (ADR 0054). Scorre di `speed`
/// 256esimi dei punti del terreno, e da sola di `drift` punti ogni 256 quadri; prende `haze`
/// 256esimi del colore dell'orizzonte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Band {
    pub line: usize,
    pub row: usize,
    pub rise: i32,
    pub speed: i32,
    pub drift: i32,
    pub haze: u32,
}

/// Le fasce dello sfondo di ogni posto.
pub const BANDS: usize = 4;

/// Lo sfondo di un posto (ADR 0096): le fasce dall'alto, i loro 15 colori, la riga dell'orizzonte e
/// quella di metà cielo, e se la terza fascia è il mare, dove si specchia il sole.
#[derive(Debug, PartialEq, Eq)]
pub struct Backcloth {
    pub bands: [Band; BANDS],
    pub colors: [[u32; 15]; BANDS],
    pub horizon: i32,
    pub middle: i32,
    pub sea: bool,
}

/// Gli sfondi, nell'ordine di [`crate::place::Place::ALL`].
pub static BACKCLOTHS: [&Backcloth; 2] = [&BEACH, &FOREST];

/// Un momento della giornata del gioco (ADR 0034): il cielo in cima, a metà e all'orizzonte, e la
/// luce che illumina le cose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub zenith: u32,
    pub middle: u32,
    pub horizon: u32,
    pub light: u32,
    /// Il sole o la luna, il loro alone o la loro ombra, e le stelle.
    pub disc: u32,
    pub rim: u32,
    pub star: u32,
}

use crate::TILE;
use crate::planes::{PLANES, PlanarWord, planar};
use crate::view::BLOCK;

/// Un colore a 24 bit nelle due metà a 12 bit che si scrivono nei registri: i 4 bit alti di ogni
/// canale, e poi, con `LOCT` acceso in `BPLCON3`, i 4 bassi.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn halves(colour: u32) -> (u16, u16) {
    // Ogni canale ha due cifre: le prime tre nella parola alta, le seconde nella bassa.
    let pack = |digits: u32| (digits >> 8 & 0xF00 | digits >> 4 & 0xF0 | digits & 0xF) as u16;
    (pack(colour >> 4), pack(colour))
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

/// Le parole per i bitplane di ogni disegno dello scenario, calcolate dal compilatore.
type TileWords<const WORDS: usize> = [[[PlanarWord; WORDS]; TILE_POINTS]; 2];
const TILE_POINTS: usize = TILE.unsigned_abs() as usize;

/// Le righe dei ciuffi d'erba sopra le caselle di terra (ADR 0035).
const TUFTS: usize = drawings::GROUNDS[0].len() - TILE_POINTS;
/// Le stesse righe, verso l'alto, come coordinata.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const TUFTS_UP: i32 = TUFTS as i32;
/// Le varianti delle caselle di terra.
const GROUND_VARIANTS: usize = drawings::GROUNDS.len() / 16;

static GROUND_WORDS: [[[[PlanarWord; 2]; TILE_POINTS + TUFTS]; 2]; drawings::GROUNDS.len()] = {
    let mut all = [[[[[0; 1 + PLANES]; 2]; TILE_POINTS + TUFTS]; 2]; drawings::GROUNDS.len()];
    let mut index = 0;
    while index < all.len() {
        all[index] = variants(drawings::GROUNDS[index], 0, false);
        index += 1;
    }
    all
};
/// Il ponte, il capo sinistro e quello destro; poi gli stessi per i ponti sulle buche.
static BRIDGE_WORDS: [[TileWords<2>; 3]; 2] = [
    [
        variants(drawings::BRIDGES[0], 0, false),
        variants(drawings::BRIDGES[1], 0, false),
        variants(drawings::BRIDGES[1], 0, true),
    ],
    [
        variants(drawings::BRIDGES[2], 0, false),
        variants(drawings::BRIDGES[3], 0, false),
        variants(drawings::BRIDGES[3], 0, true),
    ],
];

/// L'acqua delle buche: in cima e sotto, nelle caselle pari e nelle dispari.
static WATER_WORDS: [[TileWords<2>; 2]; 2] = [
    [
        variants(&water::SURFACE[0], 0, false),
        variants(&water::SURFACE[1], 0, false),
    ],
    [
        variants(&water::DEPTH[0], 0, false),
        variants(&water::DEPTH[1], 0, false),
    ],
];

/// L'acqua di una buca nella colonna `x`, `depth` caselle sotto quella in cima (ADR 0061).
#[must_use]
pub fn water_stamp(x: i32, depth: i32) -> Stamp {
    let half = usize::from(x.rem_euclid(2) == 1);
    let (rows, below) = if depth == 0 {
        (&water::SURFACE[half], 0)
    } else {
        (&water::DEPTH[half], 1)
    };
    Stamp::new(rows, (0, 0), false, &WATER_WORDS[below][half])
}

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

/// Le cose sepolte nella terra piena, dopo le varianti (ADR 0088).
const BURIED: usize = 16 * GROUND_VARIANTS;

/// Quale si trova nella terra piena, ogni tredici colonne: una conchiglia, una lisca e qualche sasso in più.
const FINDS: [Option<usize>; 13] = [
    None,
    Some(0),
    None,
    None,
    Some(2),
    None,
    None,
    Some(1),
    None,
    Some(2),
    None,
    None,
    None,
];

/// Il posto della conchiglia tra le cose sepolte: c'è solo vicino al mare.
const SHELL: usize = 0;

/// Il disegno in [`drawings::GROUNDS`] della casella di terra `(x, y)`, vicino al mare se `sea`.
fn ground_index(level: &Level, x: i32, y: i32, sea: bool) -> usize {
    let open = usize::from(open_sides(level, x, y));
    let column = x.wrapping_mul(5).wrapping_add(y).rem_euclid(13);
    let find =
        FINDS[column.unsigned_abs() as usize].filter(|find| open == 0 && (sea || *find != SHELL));
    find.map_or_else(|| 16 * ground_variant(x, y) + open, |find| BURIED + find)
}

/// Il disegno della casella `(x, y)` del livello, vicino al mare se `sea`, se c'è. I cibi e il letto sono
/// animati e si disegnano a parte: vedi [`crate::pantry`] e [`crate::bed`].
#[must_use]
pub fn tile_stamp(level: &Level, x: i32, y: i32, sea: bool) -> Option<Stamp> {
    match level.tile(x, y) {
        Tile::Solid => {
            let index = ground_index(level, x, y, sea);
            // I ciuffi d'erba salgono nella casella sopra.
            Some(Stamp::new(
                drawings::GROUNDS[index],
                (0, -TUFTS_UP),
                false,
                &GROUND_WORDS[index],
            ))
        }
        Tile::Bridge => Some(bridge_stamp(level, x, y, false)),
        Tile::Bed | Tile::Empty => None,
    }
}

/// Il disegno del ponte nella casella `(x, y)`. I capi hanno la nuvola dalla parte dove il ponte finisce.
/// Sulle buche, con `pit`, i colori sono quelli che l'acqua lascia liberi (ADR 0080).
#[must_use]
pub fn bridge_stamp(level: &Level, x: i32, y: i32, pit: bool) -> Stamp {
    let bridge = |x| level.tile(x, y) == Tile::Bridge;
    let (tile, end) = if !bridge(x - 1) {
        (1, 1)
    } else if !bridge(x + 1) {
        (1, 2)
    } else {
        (0, 0)
    };
    let kind = usize::from(pit);
    let words = &BRIDGE_WORDS[kind][end];
    Stamp::new(drawings::BRIDGES[2 * kind + tile], (0, 0), end == 2, words)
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

/// La larghezza, l'altezza e i quadri di ogni animaletto (ADR 0044).
pub const CRITTER_WIDTH: usize = drawings::CRAB_0[0].len();
pub const CRITTER_ROWS: usize = drawings::CRAB_0.len();
pub const CRITTER_FRAMES: usize = drawings::CRAB.len();

/// I quadri di un'animazione di un animaletto, girato a destra.
pub type CritterDrawings = [&'static [&'static str; CRITTER_ROWS]; CRITTER_FRAMES];

/// I disegni di una specie, demoniaca o normale, con i colori di [`SPRITE_COLORS`].
#[must_use]
pub const fn critter(species: Species, demonic: bool) -> CritterDrawings {
    match (species, demonic) {
        (Species::Crab, false) => drawings::CRAB,
        (Species::Crab, true) => drawings::CRAB_DEMON,
        (Species::Snail, false) => drawings::SNAIL,
        (Species::Snail, true) => drawings::SNAIL_DEMON,
        (Species::Imp, false) => drawings::IMP,
        (Species::Imp, true) => drawings::IMP_DEMON,
        (Species::Hedgehog, false) => drawings::HEDGEHOG,
        (Species::Hedgehog, true) => drawings::HEDGEHOG_DEMON,
        (Species::Penguin, false) => drawings::PENGUIN,
        (Species::Penguin, true) => drawings::PENGUIN_DEMON,
    }
}

/// Il quadro da mostrare di un animaletto nel punto `x` del livello: chi cammina cambia quadro ogni
/// 3 punti di strada, chi vola batte le ali col tempo, un quadro ogni 4 dello schermo.
#[must_use]
pub fn critter_frame(species: Species, x: i32, facing_right: bool, time: u32) -> usize {
    if species.flies() {
        return usize::try_from(time / 4).unwrap_or(0) % CRITTER_FRAMES;
    }
    // Verso sinistra la strada è al contrario, i passi no.
    let road = if facing_right { x } else { -x };
    let frames = i32::try_from(CRITTER_FRAMES).unwrap_or(1);
    usize::try_from(road.div_euclid(3).rem_euclid(frames)).unwrap_or(0)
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
