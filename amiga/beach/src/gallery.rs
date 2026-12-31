//! I dati di tutti gli sprite, già nelle parole che legge l'hardware.
//!
//! Le pose del dinoshark le calcola il compilatore e stanno nel programma, perché servono sempre. Gli
//! animaletti stanno nel file dei dati (vedi [`crate::data`]). Sono tutti girati a destra. Quelli girati a sinistra li ricava [`mirrored`] mentre si riempie la Chip: tenerli
//! pronti costava più di 100 KB, e sull'A1200 di serie anche il programma sta in Chip.
//! Sono tutti coppie di sprite agganciati, con i 15 colori di
//! [`crate::art::SPRITE_COLORS`]: il pari prende i due bit bassi del colore, il dispari i due alti.

#[cfg(not(target_arch = "m68k"))]
use dinoshark_core::Species;

#[cfg(not(target_arch = "m68k"))]
use crate::art::critter;
use crate::art::{CRITTER_FRAMES, CRITTER_ROWS, Pose};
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

/// Le parole di un quadro di un animaletto, con i suoi due pezzi, e di una specie intera.
pub const CRITTER_WORDS: usize = PIECES * CRITTER_ROWS * sprite::ROW_WORDS;
pub const SPECIES_WORDS: usize = 2 * CRITTER_FRAMES * CRITTER_WORDS;
pub const SPECIES_BYTES: usize = 2 * SPECIES_WORDS;

/// I quadri di una specie, per il file dei dati: prima quelli normali, poi quelli demoniaci.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn critters(species: Species) -> Vec<u16> {
    [false, true]
        .into_iter()
        .flat_map(|demonic| critter(species, demonic))
        .flat_map(|art| halves(art).as_flattened().as_flattened().to_vec())
        .collect()
}

/// Le pose del dinoshark.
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
}

fn flatten<const ROWS: usize>(pieces: &'static Pair<ROWS>) -> [&'static [u16]; PIECES] {
    core::array::from_fn(|piece| pieces[piece].as_flattened())
}

#[cfg(test)]
mod tests;
