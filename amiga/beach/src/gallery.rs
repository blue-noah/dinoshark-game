//! I dati di tutti gli sprite, calcolati dal compilatore.
//!
//! Ogni posa del dinoshark e ogni quadro degli animaletti, girati a destra e a sinistra, già nelle
//! parole che legge l'hardware: a ogni quadro basta copiarle in memoria Chip, e all'avvio non c'è
//! niente da preparare. Sono tutti coppie di sprite agganciati, con i 15 colori di
//! [`crate::art::SPRITE_COLORS`]: il pari prende i due bit bassi del colore, il dispari i due alti.

use crate::art::{Creature, EAGLE, EAGLE_DEMON, FROG, FROG_DEMON, OPOSSUM, OPOSSUM_DEMON, Pose};
use crate::cast::Kind;
use crate::sprite;

/// Le righe del dinoshark.
pub const ROWS: usize = 24;
/// Le righe più alte di uno sprite: l'aquila, alta 41 punti, sta sotto.
pub const MOST_ROWS: usize = 48;
/// I pezzi di una coppia agganciata: il pari e il dispari.
pub const PIECES: usize = 2;
/// La larghezza del disegno del dinoshark, dentro lo sprite largo [`sprite::WIDTH`].
pub const DINOSHARK_WIDTH: usize = Pose::ALL[0].drawing()[0].len();

/// Le parole di dati di uno sprite alto `ROWS` righe, otto per riga.
type Piece<const ROWS: usize> = [[u16; sprite::ROW_WORDS]; ROWS];
/// Una coppia agganciata in un verso, nei due versi.
type Turns<const ROWS: usize> = [[Piece<ROWS>; PIECES]; 2];

/// Le due metà agganciate del disegno `art`, nei due versi (prima a destra).
const fn turns<const ROWS: usize>(art: &[&str; ROWS]) -> Turns<ROWS> {
    let mut all = [[[[0; sprite::ROW_WORDS]; ROWS]; PIECES]; 2];
    let mut facing = 0;
    while facing < 2 {
        let mut piece = 0;
        while piece < PIECES {
            let shift = if piece == 1 { 2 } else { 0 };
            all[facing][piece] = sprite::data(art, facing == 0, shift);
            piece += 1;
        }
        facing += 1;
    }
    all
}

/// I quadri `frames` di un animaletto, normali e demoniaci (`demons`).
const fn creature<const ROWS: usize, const FRAMES: usize>(
    frames: [&[&str; ROWS]; FRAMES],
    demons: [&[&str; ROWS]; FRAMES],
) -> [[Turns<ROWS>; FRAMES]; 2] {
    let mut all = [[[[[[0; sprite::ROW_WORDS]; ROWS]; PIECES]; 2]; FRAMES]; 2];
    let mut frame = 0;
    while frame < FRAMES {
        all[0][frame] = turns(frames[frame]);
        all[1][frame] = turns(demons[frame]);
        frame += 1;
    }
    all
}

/// Il dinoshark per posa.
static DINOSHARK: [Turns<ROWS>; Pose::ALL.len()] = {
    let mut all = [[[[[0; sprite::ROW_WORDS]; ROWS]; PIECES]; 2]; Pose::ALL.len()];
    let mut pose = 0;
    while pose < Pose::ALL.len() {
        all[pose] = turns(Pose::ALL[pose].drawing());
        pose += 1;
    }
    all
};

/// Gli animaletti, per demoniaco o no, quadro, verso e pezzo.
static OPOSSUMS: [[Turns<28>; 6]; 2] = creature(OPOSSUM, OPOSSUM_DEMON);
static FROGS: [[Turns<32>; 3]; 2] = creature(FROG, FROG_DEMON);
static EAGLES: [[Turns<41>; 4]; 2] = creature(EAGLE, EAGLE_DEMON);

/// I dati di tutti gli sprite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gallery;

impl Gallery {
    /// I due pezzi del dinoshark in quella posa e verso.
    #[must_use]
    pub fn dinoshark(self, pose: Pose, facing_right: bool) -> [&'static [u16]; PIECES] {
        let pose = Pose::ALL
            .iter()
            .position(|other| *other == pose)
            .unwrap_or(0);
        flatten(&DINOSHARK[pose][usize::from(!facing_right)])
    }

    /// I due pezzi di un animaletto di quel tipo, nel quadro `frame` e nel verso dato.
    #[must_use]
    pub fn critter(self, kind: Kind, frame: usize, facing_right: bool) -> [&'static [u16]; PIECES] {
        self.creature(
            Creature::of(kind.species),
            kind.demonic,
            frame,
            facing_right,
        )
    }

    /// I due pezzi di `creature`, demoniaco o no, nel quadro `frame` e nel verso dato.
    #[must_use]
    pub fn creature(
        self,
        creature: Creature,
        demonic: bool,
        frame: usize,
        facing_right: bool,
    ) -> [&'static [u16]; PIECES] {
        let (demonic, facing) = (usize::from(demonic), usize::from(!facing_right));
        match creature {
            Creature::Opossum => flatten(&OPOSSUMS[demonic][frame % 6][facing]),
            Creature::Frog => flatten(&FROGS[demonic][frame % 3][facing]),
            Creature::Eagle => flatten(&EAGLES[demonic][frame % 4][facing]),
        }
    }
}

fn flatten<const ROWS: usize>(pieces: &'static [Piece<ROWS>; PIECES]) -> [&'static [u16]; PIECES] {
    core::array::from_fn(|piece| pieces[piece].as_flattened())
}

#[cfg(test)]
mod tests;
