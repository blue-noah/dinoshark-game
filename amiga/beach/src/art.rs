//! I disegni e i colori, a 24 bit: l'AGA ne ha 8 per rosso, verde e blu.
//!
//! I colori sono quelli dei disegni SVG del gioco. I disegni sono a caratteri, una cifra
//! esadecimale per punto: il colore nella tavolozza, `.` per il trasparente o lo sfondo. Quelli
//! degli sprite vengono dagli SVG del gioco, ridotti da `make art` (ADR 0029); quelli delle caselle
//! sono ancora fatti a mano.

use dinoshark_core::{Level, Species, Tile};

mod drawings;

pub use drawings::DINOSHARK_COLORS;

use crate::SCREEN_HEIGHT;

/// I colori dei bitplane. Lo 0 è il cielo: lo cambia il copper riga per riga.
pub const PALETTE: [u32; 16] = [
    0x00_0000, // il cielo, scritto dal copper
    0x6E_4426, // terra scura
    0x9A_6640, // terra
    0xC4_925F, // terra chiara
    0x3F_8A32, // erba scura
    0x6C_C04A, // erba
    0x9B_E07A, // erba chiara
    0xFF_8E86, // ponte: rosso
    0xFC_9E47, // ponte: arancio
    0xFF_D84A, // ponte: giallo
    0x75_D079, // ponte: verde
    0x7F_C8F8, // ponte: azzurro
    0xD5_9BFF, // ponte: viola
    0xF1_9CC0, // coperta
    0xF7_E8F0, // cuscino e lucido della frutta
    0xE8_344E, // frutta
];

/// Il colore del cielo in cima allo schermo, all'orizzonte e in fondo.
const SKY_TOP: u32 = 0x4A_7FC1;
const SKY_HORIZON: u32 = 0xBF_E3F7;
const SKY_BOTTOM: u32 = 0xE6_F4FB;
/// La riga dell'orizzonte, dove il cielo è più chiaro.
const HORIZON_LINE: i32 = 180;

/// Il colore del cielo nella riga `line` dello schermo, da 0 in cima.
#[must_use]
pub fn sky(line: i32) -> u32 {
    if line < HORIZON_LINE {
        blend(SKY_TOP, SKY_HORIZON, line, HORIZON_LINE)
    } else {
        blend(
            SKY_HORIZON,
            SKY_BOTTOM,
            line - HORIZON_LINE,
            SCREEN_HEIGHT - HORIZON_LINE,
        )
    }
}

/// Il colore a `step` passi su `steps` da `from` a `to`, canale per canale.
fn blend(from: u32, to: u32, step: i32, steps: i32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |colour, shift| {
        let start = i32::from(channel(from, shift));
        let end = i32::from(channel(to, shift));
        let value = start + (end - start) * step / steps;
        colour | (u32::try_from(value).unwrap_or(0) << shift)
    })
}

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

/// Come appare una casella.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Empty,
    /// Terra con l'erba in cima: un blocco solido senza un altro blocco solido sopra.
    Grass,
    /// Terra: un blocco solido sotto un altro.
    Ground,
    Bridge,
    Bed,
    Fruit,
}

/// Come appare la casella `(x, y)` del livello. I cibi non sono caselle: si disegnano a parte.
#[must_use]
pub fn look(level: &Level, x: i32, y: i32) -> Look {
    match level.tile(x, y) {
        Tile::Solid if level.is_solid(x, y + 1) => Look::Ground,
        Tile::Solid => Look::Grass,
        Tile::Bridge => Look::Bridge,
        Tile::Bed => Look::Bed,
        Tile::Empty => Look::Empty,
    }
}

const GROUND: [&str; 16] = [
    "2222222222222222",
    "2223222222222322",
    "2222222212222222",
    "2222222222222222",
    "2232222222222222",
    "2222222222322222",
    "2222122222222222",
    "2222222222222212",
    "2222222222222222",
    "2222232222222222",
    "2122222222222222",
    "2222222222232222",
    "2222222122222222",
    "2222222222222222",
    "2232222222222222",
    "2222222222221222",
];

const GRASS_TOP: [&str; 4] = [
    "5655565556555655",
    "5555555555555555",
    "5545554555455545",
    "4444444444444444",
];

const BRIDGE: [&str; 16] = [
    "7777777777777777",
    "8888888888888888",
    "9999999999999999",
    "aaaaaaaaaaaaaaaa",
    "bbbbbbbbbbbbbbbb",
    "cccccccccccccccc",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

const BED: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "11..............",
    "11..............",
    "11..............",
    "11eeee..........",
    "11eeeedddddddddd",
    "11eedddddddddddd",
    "11dddddddddddddd",
    "11dddddddddddddd",
    "1111111111111111",
    "11............11",
    "11............11",
    "11............11",
];

const FRUIT: [&str; 16] = [
    "................",
    "................",
    "........4.......",
    ".......455......",
    "........4.......",
    "....fff..fff....",
    "...ffffffffff...",
    "...feffffffff...",
    "...feffffffff...",
    "...ffffffffff...",
    "...ffffffffff...",
    "....ffffffff....",
    ".....ffffff.....",
    "......f..f......",
    "................",
    "................",
];

/// Il colore del punto `(x, y)` di una casella, da 0 a 15, con `y` da 0 in cima.
#[must_use]
pub fn pixel(look: Look, x: usize, y: usize) -> u8 {
    let row = match look {
        Look::Empty => return 0,
        Look::Grass if y < GRASS_TOP.len() => GRASS_TOP[y],
        Look::Grass | Look::Ground => GROUND[y],
        Look::Bridge => BRIDGE[y],
        Look::Bed => BED[y],
        Look::Fruit => FRUIT[y],
    };
    digit(row.as_bytes()[x])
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
    Jump,
    Fall,
}

impl Pose {
    pub const ALL: [Self; 8] = [
        Self::Stand,
        Self::Breathe,
        Self::Walk0,
        Self::Walk1,
        Self::Walk2,
        Self::Walk3,
        Self::Jump,
        Self::Fall,
    ];
    /// I quattro passi, in ordine.
    pub const WALK: [Self; 4] = [Self::Walk0, Self::Walk1, Self::Walk2, Self::Walk3];

    /// Il disegno del dinoshark in questa posa, girato a destra: 21 × 16 punti, con i colori di
    /// [`DINOSHARK_COLORS`].
    #[must_use]
    pub fn drawing(self) -> &'static [&'static str; 16] {
        match self {
            Self::Stand => &drawings::DINOSHARK_STAND,
            Self::Breathe => &drawings::DINOSHARK_BREATHE,
            Self::Walk0 => &drawings::DINOSHARK_WALK_0,
            Self::Walk1 => &drawings::DINOSHARK_WALK_1,
            Self::Walk2 => &drawings::DINOSHARK_WALK_2,
            Self::Walk3 => &drawings::DINOSHARK_WALK_3,
            Self::Jump => &drawings::DINOSHARK_JUMP,
            Self::Fall => &drawings::DINOSHARK_FALL,
        }
    }
}

/// Il disegno di un animaletto, girato a destra, con i suoi tre colori.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CritterArt {
    pub colours: [u32; 3],
    pub rows: &'static [&'static str; 16],
}

/// Il disegno di un animaletto di quella specie, demoniaco o tornato normale.
#[must_use]
pub fn critter(species: Species, demonic: bool) -> CritterArt {
    use drawings::{
        CRAB, CRAB_COLORS, CRAB_DEMON, CRAB_DEMON_COLORS, HEDGEHOG, HEDGEHOG_COLORS,
        HEDGEHOG_DEMON, HEDGEHOG_DEMON_COLORS, IMP, IMP_COLORS, IMP_DEMON, IMP_DEMON_COLORS,
        PENGUIN, PENGUIN_COLORS, PENGUIN_DEMON, PENGUIN_DEMON_COLORS, SNAIL, SNAIL_COLORS,
        SNAIL_DEMON, SNAIL_DEMON_COLORS,
    };
    let (colours, rows) = match (species, demonic) {
        (Species::Crab, false) => (CRAB_COLORS, &CRAB),
        (Species::Crab, true) => (CRAB_DEMON_COLORS, &CRAB_DEMON),
        (Species::Snail, false) => (SNAIL_COLORS, &SNAIL),
        (Species::Snail, true) => (SNAIL_DEMON_COLORS, &SNAIL_DEMON),
        (Species::Imp, false) => (IMP_COLORS, &IMP),
        (Species::Imp, true) => (IMP_DEMON_COLORS, &IMP_DEMON),
        (Species::Hedgehog, false) => (HEDGEHOG_COLORS, &HEDGEHOG),
        (Species::Hedgehog, true) => (HEDGEHOG_DEMON_COLORS, &HEDGEHOG_DEMON),
        (Species::Penguin, false) => (PENGUIN_COLORS, &PENGUIN),
        (Species::Penguin, true) => (PENGUIN_DEMON_COLORS, &PENGUIN_DEMON),
    };
    CritterArt { colours, rows }
}

/// Il valore di una cifra esadecimale di un disegno; `.` e ogni altro carattere valgono 0.
#[must_use]
pub fn digit(character: u8) -> u8 {
    match character {
        b'0'..=b'9' => character - b'0',
        b'a'..=b'f' => character - b'a' + 10,
        _ => 0,
    }
}

#[cfg(test)]
mod tests;
