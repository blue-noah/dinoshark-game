//! I dati di tutti gli sprite, calcolati dal compilatore.
//!
//! Ogni posa del dinoshark e ogni quadro degli animaletti, girati a destra, già nelle parole che legge
//! l'hardware. Quelli girati a sinistra li ricava [`mirrored`] mentre si riempie la Chip: tenerli
//! pronti costava più di 100 KB, e sull'A1200 di serie anche il programma sta in Chip.
//! Sono tutti coppie di sprite agganciati, con i 15 colori di
//! [`crate::art::SPRITE_COLORS`]: il pari prende i due bit bassi del colore, il dispari i due alti.

use dinoshark_core::Species;

use crate::art::{CRITTER_FRAMES, CRITTER_ROWS, Pose, critter};
use crate::cast::Kind;
use crate::sprite;

/// Le righe del dinoshark.
pub const ROWS: usize = 32;
/// I pezzi di una coppia agganciata: il pari e il dispari.
pub const PIECES: usize = 2;
/// La larghezza del disegno del dinoshark, dentro lo sprite largo [`sprite::WIDTH`].
pub const DINOSHARK_WIDTH: usize = Pose::ALL[0].drawing()[0].len();

/// Le parole di dati di uno sprite alto `ROWS` righe, otto per riga.
type Piece<const ROWS: usize> = [[u16; sprite::ROW_WORDS]; ROWS];
/// Una coppia agganciata.
type Pair<const ROWS: usize> = [Piece<ROWS>; PIECES];

/// Le due metà agganciate del disegno `art`, girato a destra.
const fn halves<const ROWS: usize>(art: &[&str; ROWS]) -> Pair<ROWS> {
    [sprite::data(art, true, 0), sprite::data(art, true, 2)]
}

/// Le parole di una riga in un piano, girate a sinistra: i punti dentro la larghezza `width` del
/// disegno cambiano verso.
#[must_use]
pub fn mirrored(plane: [u16; 4], width: usize) -> [u16; 4] {
    let shift = sprite::WIDTH - width;
    // Il primo punto va in fondo ai 64; poi tutto torna all'inizio di quanto il disegno è più stretto.
    let words: [u16; 4] = core::array::from_fn(|word| plane[3 - word].reverse_bits());
    let (skip, bits) = (shift / 16, shift % 16);
    core::array::from_fn(|word| {
        let at = |word: usize| u32::from(words.get(word).copied().unwrap_or(0));
        let both = at(word + skip) << 16 | at(word + skip + 1);
        u16::try_from(both << bits >> 16 & 0xFFFF).unwrap_or(0)
    })
}

/// Il dinoshark per posa.
static DINOSHARK: [Pair<ROWS>; Pose::ALL.len()] = {
    let mut all = [[[[0; sprite::ROW_WORDS]; ROWS]; PIECES]; Pose::ALL.len()];
    let mut pose = 0;
    while pose < Pose::ALL.len() {
        all[pose] = halves(Pose::ALL[pose].drawing());
        pose += 1;
    }
    all
};

/// I quadri di un'animazione di un animaletto.
type Cycle = [Pair<CRITTER_ROWS>; CRITTER_FRAMES];

/// L'animazione di una specie, demoniaca o normale. La calcola solo il compilatore: la pila
/// dell'Amiga non c'entra.
#[allow(clippy::large_stack_arrays)]
const fn cycle(species: Species, demonic: bool) -> Cycle {
    let drawings = critter(species, demonic);
    let mut all = [[[[0; sprite::ROW_WORDS]; CRITTER_ROWS]; PIECES]; CRITTER_FRAMES];
    let mut frame = 0;
    while frame < CRITTER_FRAMES {
        all[frame] = halves(drawings[frame]);
        frame += 1;
    }
    all
}

// Una costante per animazione: tutte insieme sarebbero un calcolo troppo lungo per il compilatore.
static CRAB: Cycle = cycle(Species::Crab, false);
static CRAB_DEMON: Cycle = cycle(Species::Crab, true);
static SNAIL: Cycle = cycle(Species::Snail, false);
static SNAIL_DEMON: Cycle = cycle(Species::Snail, true);
static IMP: Cycle = cycle(Species::Imp, false);
static IMP_DEMON: Cycle = cycle(Species::Imp, true);
static HEDGEHOG: Cycle = cycle(Species::Hedgehog, false);
static HEDGEHOG_DEMON: Cycle = cycle(Species::Hedgehog, true);
static PENGUIN: Cycle = cycle(Species::Penguin, false);
static PENGUIN_DEMON: Cycle = cycle(Species::Penguin, true);

/// I dati di tutti gli sprite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gallery;

impl Gallery {
    /// I due pezzi del dinoshark in quella posa, girato a destra.
    #[must_use]
    pub fn dinoshark(self, pose: Pose) -> [&'static [u16]; PIECES] {
        let pose = Pose::ALL
            .iter()
            .position(|other| *other == pose)
            .unwrap_or(0);
        flatten(&DINOSHARK[pose])
    }

    /// I due pezzi di un animaletto di quel tipo, nel quadro `frame`, girato a destra.
    #[must_use]
    pub fn critter(self, kind: Kind, frame: usize) -> [&'static [u16]; PIECES] {
        let cycle = match (kind.species, kind.demonic) {
            (Species::Crab, false) => &CRAB,
            (Species::Crab, true) => &CRAB_DEMON,
            (Species::Snail, false) => &SNAIL,
            (Species::Snail, true) => &SNAIL_DEMON,
            (Species::Imp, false) => &IMP,
            (Species::Imp, true) => &IMP_DEMON,
            (Species::Hedgehog, false) => &HEDGEHOG,
            (Species::Hedgehog, true) => &HEDGEHOG_DEMON,
            (Species::Penguin, false) => &PENGUIN,
            (Species::Penguin, true) => &PENGUIN_DEMON,
        };
        flatten(&cycle[frame % CRITTER_FRAMES])
    }
}

fn flatten<const ROWS: usize>(pieces: &'static Pair<ROWS>) -> [&'static [u16]; PIECES] {
    core::array::from_fn(|piece| pieces[piece].as_flattened())
}

#[cfg(test)]
mod tests;
