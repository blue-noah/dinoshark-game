//! I dati di tutti gli sprite, calcolati dal compilatore.
//!
//! Ogni posa del dinoshark e ogni animaletto, girati a destra e a sinistra, già nelle parole che
//! legge l'hardware: a ogni quadro basta copiarle in memoria Chip, e all'avvio non c'è niente da
//! preparare.

use dinoshark_core::Species;

use crate::art::{Pose, critter};
use crate::cast::Kind;
use crate::sprite;

/// Le righe di ogni sprite: i disegni sono alti 24 punti, tre quarti di casella.
pub const ROWS: usize = 24;
/// I pezzi del dinoshark: il pari e il dispari di una coppia agganciata.
const DINOSHARK_PIECES: usize = 2;
/// La larghezza del disegno del dinoshark, dentro lo sprite largo [`sprite::WIDTH`].
pub const DINOSHARK_WIDTH: usize = Pose::ALL[0].drawing()[0].len();

/// Le parole di dati di uno sprite, quattro per riga.
type Piece = [[u16; sprite::ROW_WORDS]; ROWS];

/// Il dinoshark per posa, verso (prima a destra) e pezzo.
static DINOSHARK: [[[Piece; DINOSHARK_PIECES]; 2]; Pose::ALL.len()] = {
    let mut all = [[[[[0; sprite::ROW_WORDS]; ROWS]; DINOSHARK_PIECES]; 2]; Pose::ALL.len()];
    let mut pose = 0;
    while pose < Pose::ALL.len() {
        let mut facing = 0;
        while facing < 2 {
            let mut piece = 0;
            while piece < DINOSHARK_PIECES {
                let shift = if piece == 1 { 2 } else { 0 };
                all[pose][facing][piece] =
                    sprite::data(Pose::ALL[pose].drawing(), facing == 0, shift);
                piece += 1;
            }
            facing += 1;
        }
        pose += 1;
    }
    all
};

/// Gli animaletti per specie, demoniaci o no, e verso (prima a destra).
static CRITTERS: [[[Piece; 2]; 2]; Species::ALL.len()] = {
    let mut all = [[[[[0; sprite::ROW_WORDS]; ROWS]; 2]; 2]; Species::ALL.len()];
    let mut species = 0;
    while species < Species::ALL.len() {
        let mut demonic = 0;
        while demonic < 2 {
            let mut facing = 0;
            while facing < 2 {
                let art = critter(Species::ALL[species], demonic == 1);
                all[species][demonic][facing] = sprite::data(art.rows, facing == 0, 0);
                facing += 1;
            }
            demonic += 1;
        }
        species += 1;
    }
    all
};

/// I dati di tutti gli sprite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gallery;

impl Gallery {
    /// I due pezzi del dinoshark in quella posa e verso: il pari e il dispari della coppia
    /// agganciata.
    #[must_use]
    pub fn dinoshark(self, pose: Pose, facing_right: bool) -> [&'static [u16]; DINOSHARK_PIECES] {
        let pose = Pose::ALL
            .iter()
            .position(|other| *other == pose)
            .unwrap_or(0);
        let pieces = &DINOSHARK[pose][usize::from(!facing_right)];
        core::array::from_fn(|piece| pieces[piece].as_flattened())
    }

    /// I dati di un animaletto di quel tipo, nel verso dato.
    #[must_use]
    pub fn critter(self, kind: Kind, facing_right: bool) -> &'static [u16] {
        let species = Species::ALL
            .iter()
            .position(|other| *other == kind.species)
            .unwrap_or(0);
        CRITTERS[species][usize::from(kind.demonic)][usize::from(!facing_right)].as_flattened()
    }
}

#[cfg(test)]
mod tests;
