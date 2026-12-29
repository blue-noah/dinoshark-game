//! Le ambientazioni delle giornate (ADR 0019): spiaggia, bosco e neve, una dopo l'altra. Ognuna ha
//! il suo livello, i suoi cibi, i suoi piani di sfondo, la sua terra, i suoi alberi e il suo tempo.

use bevy::prelude::*;
use dinoshark_core::{Food, Progress, Rainbow};

use crate::ornament::{FOREST_ORNAMENTS, Ornament, SNOW_ORNAMENTS};
use crate::parallax::{BEACH, FOREST, Layer, SNOW};
use crate::trees::{BEACH_GROVE, FOREST_GROVE, Grove, SNOW_GROVE};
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

    /// I cibi di un colore che crescono nel posto: la frutta dell'estate al mare, quella del bosco
    /// e dell'orto nel bosco, agrumi, cavoli e frutti d'inverno sulla neve. Ogni posto ha almeno
    /// un cibo per colore, e un cibo può crescere in più posti.
    #[must_use]
    pub fn foods(self, color: Rainbow) -> &'static [Food] {
        match (self, color) {
            (Self::Beach, Rainbow::Red) => &[
                Food::Watermelon,
                Food::Cherry,
                Food::Tomato,
                Food::RedPepper,
            ],
            (Self::Beach, Rainbow::Orange) => &[Food::Apricot, Food::Orange],
            (Self::Beach, Rainbow::Yellow) => &[Food::Banana, Food::Pineapple],
            (Self::Beach, Rainbow::Green) => &[Food::Lime, Food::Cucumber],
            (Self::Beach, Rainbow::Blue) => &[Food::Plum],
            (Self::Beach, Rainbow::Violet) => &[Food::Fig, Food::Eggplant],
            (Self::Forest, Rainbow::Red) => &[Food::Strawberry, Food::RedApple, Food::Radish],
            (Self::Forest, Rainbow::Orange) => &[Food::Carrot, Food::Pumpkin],
            (Self::Forest, Rainbow::Yellow) => &[Food::Corn, Food::Pear],
            (Self::Forest, Rainbow::Green) => &[Food::Peas, Food::Broccoli, Food::GreenApple],
            (Self::Forest, Rainbow::Blue) => &[Food::Blueberry, Food::Plum],
            (Self::Forest, Rainbow::Violet) => &[Food::Blackberry, Food::Grapes],
            (Self::Snow, Rainbow::Red) => &[Food::Pomegranate, Food::RedApple],
            (Self::Snow, Rainbow::Orange) => &[Food::Orange, Food::Mandarin, Food::Pumpkin],
            (Self::Snow, Rainbow::Yellow) => &[Food::Lemon, Food::Banana],
            (Self::Snow, Rainbow::Green) => &[Food::Kiwi, Food::Broccoli],
            (Self::Snow, Rainbow::Blue) => &[Food::Blueberry],
            (Self::Snow, Rainbow::Violet) => &[Food::PurpleCabbage, Food::Grapes],
        }
    }

    /// I cibi da mettere nel livello del posto nel mondo `world`: solo quelli del colore del mondo,
    /// e nel mondo arcobaleno tutti, un colore dopo l'altro.
    #[must_use]
    pub fn menu(self, world: u32) -> Vec<Food> {
        if let Some(color) = Progress::color_of(world) {
            return self.foods(color).to_vec();
        }
        let rounds = Rainbow::ALL
            .into_iter()
            .map(|color| self.foods(color).len())
            .max()
            .unwrap_or(0);
        (0..rounds)
            .flat_map(|round| {
                Rainbow::ALL
                    .into_iter()
                    .filter_map(move |color| self.foods(color).get(round).copied())
            })
            .collect()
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
