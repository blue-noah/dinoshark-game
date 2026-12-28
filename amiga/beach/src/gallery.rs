//! I dati di tutti gli sprite, preparati una volta sola all'avvio.
//!
//! Ogni posa del dinoshark e ogni animaletto, girati a destra e a sinistra, già nelle parole che
//! legge l'hardware: a ogni quadro basta copiarle in memoria Chip, senza ridisegnare punto per punto.

use alloc::vec::Vec;

use dinoshark_core::Species;

use crate::art::{Pose, critter};
use crate::cast::Kind;
use crate::sprite;

/// Le righe di ogni sprite: i disegni sono alti una casella.
pub const ROWS: usize = 16;
/// Le parole di dati di uno sprite, due per riga.
const PIECE: usize = 2 * ROWS;
/// I pezzi del dinoshark: il pari e il dispari della coppia di sinistra, poi quelli di destra.
const DINOSHARK_PIECES: usize = 4;

/// I dati di tutti gli sprite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gallery {
    dinoshark: Vec<u16>,
    critters: Vec<u16>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self::new()
    }
}

impl Gallery {
    /// Prepara i dati di ogni posa e di ogni animaletto, nei due versi.
    #[must_use]
    pub fn new() -> Self {
        let mut dinoshark = Vec::new();
        for pose in Pose::ALL {
            for facing_right in [true, false] {
                for piece in 0..DINOSHARK_PIECES {
                    let from = 16 * (piece / 2);
                    let shift = u32::try_from(2 * (piece % 2)).unwrap_or(0);
                    dinoshark.extend(sprite::data(pose.drawing(), facing_right, from, shift));
                }
            }
        }
        let mut critters = Vec::new();
        for species in Species::ALL {
            for demonic in [false, true] {
                for facing_right in [true, false] {
                    critters.extend(sprite::data(
                        critter(species, demonic).rows,
                        facing_right,
                        0,
                        0,
                    ));
                }
            }
        }
        Self {
            dinoshark,
            critters,
        }
    }

    /// I quattro pezzi del dinoshark in quella posa e verso: il pari e il dispari della coppia di
    /// sinistra, poi quelli della coppia di destra, 16 punti più in là.
    #[must_use]
    pub fn dinoshark(&self, pose: Pose, facing_right: bool) -> [&[u16]; DINOSHARK_PIECES] {
        let pose = Pose::ALL
            .iter()
            .position(|other| *other == pose)
            .unwrap_or(0);
        let first = (2 * pose + usize::from(!facing_right)) * DINOSHARK_PIECES;
        core::array::from_fn(|piece| {
            let start = (first + piece) * PIECE;
            &self.dinoshark[start..start + PIECE]
        })
    }

    /// I dati di un animaletto di quel tipo, nel verso dato.
    #[must_use]
    pub fn critter(&self, kind: Kind, facing_right: bool) -> &[u16] {
        let species = Species::ALL
            .iter()
            .position(|other| *other == kind.species)
            .unwrap_or(0);
        let index = (2 * species + usize::from(kind.demonic)) * 2 + usize::from(!facing_right);
        &self.critters[index * PIECE..(index + 1) * PIECE]
    }
}

#[cfg(test)]
mod tests;
