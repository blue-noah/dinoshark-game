//! Le ambientazioni delle giornate (ADR 0019): spiaggia, bosco e neve, una dopo l'altra. Ognuna ha
//! il suo livello, i suoi cibi, i suoi piani di sfondo, la sua terra, i suoi alberi e il suo tempo.

use bevy::prelude::*;
use dinoshark_core::Orchard;

use crate::living::{Grove, drawn};
use crate::ornament::{FOREST_ORNAMENTS, Ornament, SNOW_ORNAMENTS};
use crate::parallax::{BEACH, FOREST, Layer, SNOW};
use crate::weather::Weather;

/// Quanti livelli ha ogni posto: uno per giornata di un mondo.
pub const LEVELS_PER_PLACE: usize = 5;

/// Dove si svolge la giornata in corso.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Place {
    #[default]
    Beach,
    Forest,
    Snow,
}

impl Place {
    pub const ALL: [Self; 3] = [Self::Beach, Self::Forest, Self::Snow];

    /// L'ambientazione della giornata dopo `days_completed` giornate: si fa il giro e si ricomincia.
    #[must_use]
    pub fn of_day(days_completed: u32) -> Self {
        match days_completed % 3 {
            0 => Self::Beach,
            1 => Self::Forest,
            _ => Self::Snow,
        }
    }

    /// La posizione in [`Place::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Il nome usato per le cartelle dei disegni.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Beach => "beach",
            Self::Forest => "forest",
            Self::Snow => "snow",
        }
    }

    /// Il livello numero `variant` del posto, contando da 0, dentro `assets`.
    #[must_use]
    pub fn level_path(self, variant: usize) -> String {
        let name = match self {
            Self::Beach => "spiaggia",
            Self::Forest => "bosco",
            Self::Snow => "neve",
        };
        format!("levels/{name}-{}.txt", variant + 1)
    }

    /// Quale livello del suo posto si gioca dopo `days_completed` giornate: ogni posto li fa a
    /// turno, uno ogni volta che ci si torna, così in quindici giornate si vedono tutti.
    #[must_use]
    pub fn variant_of_day(days_completed: u32) -> usize {
        (days_completed / 3) as usize % LEVELS_PER_PLACE
    }

    /// I cibi che ci crescono.
    #[must_use]
    pub fn orchard(self) -> Orchard {
        match self {
            Self::Beach => Orchard::Beach,
            Self::Forest => Orchard::Forest,
            Self::Snow => Orchard::Snow,
        }
    }

    /// I piani dello sfondo, dal più lontano al primo piano.
    #[must_use]
    pub fn layers(self) -> &'static [Layer] {
        match self {
            Self::Beach => &BEACH,
            Self::Forest => &FOREST,
            Self::Snow => &SNOW,
        }
    }

    /// Alberi, erba e quant'altro vive nello sfondo.
    #[must_use]
    pub fn groves(self) -> &'static [Grove] {
        match self {
            Self::Beach => drawn::BEACH,
            Self::Forest => drawn::FOREST,
            Self::Snow => drawn::SNOW,
        }
    }

    /// I particolari dello sfondo che si muovono.
    #[must_use]
    pub fn ornaments(self) -> &'static [Ornament] {
        match self {
            Self::Beach => &[],
            Self::Forest => &FOREST_ORNAMENTS,
            Self::Snow => &SNOW_ORNAMENTS,
        }
    }

    /// Che cosa cade dal cielo: niente al mare, foglie nel bosco, fiocchi in montagna.
    #[must_use]
    pub fn weather(self) -> Option<Weather> {
        match self {
            Self::Beach => None,
            Self::Forest => Some(Weather::Leaves),
            Self::Snow => Some(Weather::Snow),
        }
    }
}

#[cfg(test)]
mod tests;
