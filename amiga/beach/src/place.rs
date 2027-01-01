//! I posti delle giornate sull'Amiga (ADR 0096): la spiaggia e il bosco, a turno, ognuno con il suo sfondo, i
//! suoi livelli e i suoi cibi.

use alloc::vec::Vec;

use dinoshark_core::{Food, Level, LevelError, Orchard, RAINBOW_WORLD, Species};

use crate::art::{BACKCLOTHS, Backcloth};
use crate::planes::Geometry;

/// Quanti livelli ha ogni posto.
pub const LEVELS: usize = 5;

/// Gli animaletti di tutti i posti: i loro disegni restano sempre in memoria, così da un posto all'altro dal disco
/// si legge solo lo sfondo.
pub const RESIDENTS: [Species; 4] = [
    Species::Imp,
    Species::Crab,
    Species::Snail,
    Species::Hedgehog,
];

/// Gli animaletti da lasciare fuori da ogni livello, perché se ne vedono al più quanti sono gli sprite: se no quelli
/// in più sparirebbero. Li calcola la prova `leave_out`, e un'altra controlla che bastino.
const AWAY: [[&[usize]; LEVELS]; 2] = [
    [
        &[1],
        &[5, 6, 7, 8],
        &[0, 1, 3, 5, 6],
        &[0, 1, 3, 5, 6, 7],
        &[1, 6, 7, 8],
    ],
    [
        &[1, 2, 5, 8, 9],
        &[5, 7, 8, 9],
        &[3, 7, 8],
        &[2, 5, 7, 8],
        &[2, 3, 4, 5],
    ],
];

/// Le misure dei bitplane di un livello: le stesse per tutti, quelle del più alto, così uno prende il posto
/// dell'altro.
#[must_use]
pub fn geometry() -> Geometry {
    Geometry::new(72, 11)
}

/// Dove si svolge una giornata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Beach,
    Forest,
}

/// Il testo del livello `$name`.
macro_rules! level {
    ($name:literal) => {
        include_str!(concat!("../../../assets/levels/", $name, ".txt"))
    };
}

impl Place {
    pub const ALL: [Self; 2] = [Self::Beach, Self::Forest];

    /// Il posto della giornata dopo `days` giornate: a turno.
    #[must_use]
    pub const fn of_day(days: u32) -> Self {
        if days.is_multiple_of(2) {
            Self::Beach
        } else {
            Self::Forest
        }
    }

    /// La posizione in [`Place::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub fn backcloth(self) -> &'static Backcloth {
        BACKCLOTHS[self.index()]
    }

    /// I livelli, come testo.
    #[must_use]
    pub const fn levels(self) -> [&'static str; LEVELS] {
        match self {
            Self::Beach => [
                level!("spiaggia-1"),
                level!("spiaggia-2"),
                level!("spiaggia-3"),
                level!("spiaggia-4"),
                level!("spiaggia-5"),
            ],
            Self::Forest => [
                level!("bosco-1"),
                level!("bosco-2"),
                level!("bosco-3"),
                level!("bosco-4"),
                level!("bosco-5"),
            ],
        }
    }

    /// I cibi di qui, un colore dopo l'altro.
    #[must_use]
    pub fn menu(self) -> Vec<Food> {
        self.orchard().menu(RAINBOW_WORLD)
    }

    const fn orchard(self) -> Orchard {
        match self {
            Self::Beach => Orchard::Beach,
            Self::Forest => Orchard::Forest,
        }
    }
}

/// Quale livello del suo posto si gioca dopo `days` giornate.
fn turn(days: u32) -> usize {
    usize::try_from(days / 2).unwrap_or(0) % LEVELS
}

/// Il livello della giornata dopo `days` giornate, con i cibi del suo posto: ogni volta che si torna in un posto si
/// gioca il suo livello seguente.
///
/// # Errors
///
/// Se il disegno del livello non è valido: le prove li leggono tutti.
pub fn level_of_day(days: u32) -> Result<Level, LevelError> {
    let place = Place::of_day(days);
    let level = Level::from_ascii(place.levels()[turn(days)])?;
    Ok(level
        .serve(&place.menu())
        .without_critters(AWAY[place.index()][turn(days)]))
}

#[cfg(test)]
mod tests;
