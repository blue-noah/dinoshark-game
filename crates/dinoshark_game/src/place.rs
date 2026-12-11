//! Le ambientazioni delle giornate (ADR 0019): spiaggia, bosco e neve, una dopo l'altra. Ognuna ha
//! il suo livello, i suoi cibi, i suoi piani di sfondo, la sua terra, i suoi alberi e il suo tempo.

use bevy::prelude::*;
use dinoshark_core::Food;

use crate::parallax::{BEACH, FOREST, Layer, SNOW};
use crate::trees::{BEACH_GROVE, FOREST_GROVE, Grove, SNOW_GROVE};
use crate::weather::Weather;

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

    /// Il livello, dentro `assets`.
    #[must_use]
    pub fn level_path(self) -> &'static str {
        match self {
            Self::Beach => "levels/prototipo.txt",
            Self::Forest => "levels/bosco.txt",
            Self::Snow => "levels/neve.txt",
        }
    }

    /// I cibi che crescono nel posto, gli unici che il suo livello può usare: la frutta dell'estate
    /// al mare, quella del bosco e dell'orto nel bosco, gli agrumi e le zucche dell'inverno sulla neve.
    #[must_use]
    pub fn foods(self) -> &'static [Food] {
        match self {
            Self::Beach => &[
                Food::Watermelon,
                Food::Cherry,
                Food::Tomato,
                Food::RedPepper,
                Food::Apricot,
            ],
            Self::Forest => &[Food::Strawberry, Food::RedApple, Food::Radish, Food::Carrot],
            Self::Snow => &[Food::Orange, Food::Mandarin, Food::Pumpkin],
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

    /// Gli alberi che ondeggiano sul piano di dietro.
    #[must_use]
    pub fn grove(self) -> &'static Grove {
        match self {
            Self::Beach => &BEACH_GROVE,
            Self::Forest => &FOREST_GROVE,
            Self::Snow => &SNOW_GROVE,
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
