//! I cibi che crescono in ogni posto: quelli della spiaggia, del bosco e della neve. Sono uguali in tutte le
//! versioni del gioco.

use alloc::vec::Vec;

use crate::food::{Food, Rainbow};
use crate::progress::Progress;

/// L'orto di un posto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orchard {
    Beach,
    Forest,
    Snow,
}

impl Orchard {
    pub const ALL: [Self; 3] = [Self::Beach, Self::Forest, Self::Snow];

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
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::progress::RAINBOW_WORLD;

    #[test]
    fn given_every_orchard_and_color_when_listing_its_foods_then_there_is_at_least_one_and_all_of_that_color()
     {
        for orchard in Orchard::ALL {
            for color in Rainbow::ALL {
                let foods = orchard.foods(color);

                assert!(!foods.is_empty(), "{orchard:?} {color:?}");
                assert!(
                    foods.iter().all(|food| food.color() == color),
                    "{orchard:?} {color:?}"
                );
            }
        }
    }

    #[test]
    fn given_every_food_when_looking_for_where_it_grows_then_it_grows_somewhere() {
        for food in Food::ALL {
            let grows = Orchard::ALL
                .into_iter()
                .any(|orchard| orchard.foods(food.color()).contains(&food));

            assert!(grows, "{food:?}");
        }
    }

    #[test]
    fn given_a_colored_world_when_setting_the_menu_then_only_foods_of_its_color_are_served() {
        for orchard in Orchard::ALL {
            for world in 0..RAINBOW_WORLD {
                let color = Progress::color_of(world).unwrap();

                assert_eq!(
                    orchard.menu(world),
                    orchard.foods(color),
                    "{orchard:?} {world}"
                );
            }
        }
    }

    #[test]
    fn given_the_rainbow_world_when_setting_the_menu_then_every_food_of_the_orchard_is_served_one_color_after_another()
     {
        for orchard in Orchard::ALL {
            let menu = orchard.menu(RAINBOW_WORLD);
            let colors: Vec<Rainbow> = menu.iter().map(|food| food.color()).collect();
            let all: HashSet<Food> = Rainbow::ALL
                .into_iter()
                .flat_map(|color| orchard.foods(color).iter().copied())
                .collect();

            assert_eq!(colors[..6], Rainbow::ALL, "{orchard:?}");
            assert_eq!(menu.iter().copied().collect::<HashSet<Food>>(), all);
            assert_eq!(menu.len(), all.len());
        }
    }
}
