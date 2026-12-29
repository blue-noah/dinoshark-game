//! I colori dell'arcobaleno e i cibi che il dinoshark mangia.

/// I 6 colori dell'arcobaleno, nell'ordine dei mondi e delle placche della cresta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Rainbow {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Rainbow {
    /// Tutti i colori, dalla prima all'ultima placca.
    pub const ALL: [Self; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Violet,
    ];

    /// La posizione del colore nell'arcobaleno, da 0.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Il nome usato dagli agenti e nei file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Violet => "violet",
        }
    }

    /// Il colore con questo nome, se c'è.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|color| color.name() == name)
    }
}

/// Un cibo sano, di uno dei colori dell'arcobaleno.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Food {
    Strawberry,
    Cherry,
    Watermelon,
    RedApple,
    Tomato,
    RedPepper,
    Radish,
    Pomegranate,
    Orange,
    Apricot,
    Mandarin,
    Carrot,
    Pumpkin,
    Banana,
    Pineapple,
    Lemon,
    Corn,
    Pear,
    Kiwi,
    Broccoli,
    Peas,
    GreenApple,
    Cucumber,
    Lime,
    Blueberry,
    Plum,
    Grapes,
    Eggplant,
    Fig,
    Blackberry,
    PurpleCabbage,
}

impl Food {
    /// Tutti i cibi, colore per colore.
    pub const ALL: [Self; 31] = [
        Self::Strawberry,
        Self::Cherry,
        Self::Watermelon,
        Self::RedApple,
        Self::Tomato,
        Self::RedPepper,
        Self::Radish,
        Self::Pomegranate,
        Self::Orange,
        Self::Apricot,
        Self::Mandarin,
        Self::Carrot,
        Self::Pumpkin,
        Self::Banana,
        Self::Pineapple,
        Self::Lemon,
        Self::Corn,
        Self::Pear,
        Self::Kiwi,
        Self::Broccoli,
        Self::Peas,
        Self::GreenApple,
        Self::Cucumber,
        Self::Lime,
        Self::Blueberry,
        Self::Plum,
        Self::Grapes,
        Self::Eggplant,
        Self::Fig,
        Self::Blackberry,
        Self::PurpleCabbage,
    ];

    /// Il colore del cibo: decide in quale mondo cresce e le scintille quando viene mangiato.
    #[must_use]
    pub fn color(self) -> Rainbow {
        match self {
            Self::Strawberry
            | Self::Cherry
            | Self::Watermelon
            | Self::RedApple
            | Self::Tomato
            | Self::RedPepper
            | Self::Radish
            | Self::Pomegranate => Rainbow::Red,
            Self::Orange | Self::Apricot | Self::Mandarin | Self::Carrot | Self::Pumpkin => {
                Rainbow::Orange
            }
            Self::Banana | Self::Pineapple | Self::Lemon | Self::Corn | Self::Pear => {
                Rainbow::Yellow
            }
            Self::Kiwi
            | Self::Broccoli
            | Self::Peas
            | Self::GreenApple
            | Self::Cucumber
            | Self::Lime => Rainbow::Green,
            Self::Blueberry | Self::Plum => Rainbow::Blue,
            Self::Grapes | Self::Eggplant | Self::Fig | Self::Blackberry | Self::PurpleCabbage => {
                Rainbow::Violet
            }
        }
    }

    /// La posizione in [`Food::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Il nome usato dagli agenti e nei file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Strawberry => "strawberry",
            Self::Cherry => "cherry",
            Self::Watermelon => "watermelon",
            Self::RedApple => "red_apple",
            Self::Tomato => "tomato",
            Self::RedPepper => "red_pepper",
            Self::Radish => "radish",
            Self::Pomegranate => "pomegranate",
            Self::Orange => "orange",
            Self::Apricot => "apricot",
            Self::Mandarin => "mandarin",
            Self::Carrot => "carrot",
            Self::Pumpkin => "pumpkin",
            Self::Banana => "banana",
            Self::Pineapple => "pineapple",
            Self::Lemon => "lemon",
            Self::Corn => "corn",
            Self::Pear => "pear",
            Self::Kiwi => "kiwi",
            Self::Broccoli => "broccoli",
            Self::Peas => "peas",
            Self::GreenApple => "green_apple",
            Self::Cucumber => "cucumber",
            Self::Lime => "lime",
            Self::Blueberry => "blueberry",
            Self::Plum => "plum",
            Self::Grapes => "grapes",
            Self::Eggplant => "eggplant",
            Self::Fig => "fig",
            Self::Blackberry => "blackberry",
            Self::PurpleCabbage => "purple_cabbage",
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn given_the_rainbow_when_listing_its_colors_then_each_has_its_place_in_order() {
        let indices: Vec<usize> = Rainbow::ALL.into_iter().map(Rainbow::index).collect();

        assert_eq!(indices, vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn given_the_rainbow_when_naming_its_colors_then_every_name_is_different() {
        let names: HashSet<&str> = Rainbow::ALL.into_iter().map(Rainbow::name).collect();

        assert_eq!(names.len(), Rainbow::ALL.len());
        assert_eq!(Rainbow::Red.name(), "red");
        assert_eq!(Rainbow::Violet.name(), "violet");
    }

    #[test]
    fn given_every_color_when_reading_its_name_back_then_the_same_color_comes_out() {
        for color in Rainbow::ALL {
            assert_eq!(Rainbow::from_name(color.name()), Some(color));
        }
        assert_eq!(Rainbow::from_name("pink"), None);
    }

    #[test]
    fn given_every_food_when_asking_its_place_then_it_is_the_one_in_the_list() {
        for (index, food) in Food::ALL.into_iter().enumerate() {
            assert_eq!(food.index(), index, "{food:?}");
        }
    }

    #[test]
    fn given_every_food_when_naming_it_then_every_name_is_different() {
        let names: HashSet<&str> = Food::ALL.into_iter().map(Food::name).collect();

        assert_eq!(names.len(), Food::ALL.len());
    }

    #[test]
    fn given_every_color_when_looking_for_its_foods_then_there_are_some_and_they_come_in_rainbow_order()
     {
        let colors: Vec<Rainbow> = Food::ALL.into_iter().map(Food::color).collect();

        assert!(colors.is_sorted_by_key(|color| color.index()));
        for color in Rainbow::ALL {
            assert!(colors.contains(&color), "{color:?}");
        }
    }

    #[test]
    fn given_some_foods_when_reading_their_color_then_they_match_the_design() {
        let expected = [
            (Food::Strawberry, Rainbow::Red),
            (Food::Pomegranate, Rainbow::Red),
            (Food::Orange, Rainbow::Orange),
            (Food::Pumpkin, Rainbow::Orange),
            (Food::Banana, Rainbow::Yellow),
            (Food::Pear, Rainbow::Yellow),
            (Food::Kiwi, Rainbow::Green),
            (Food::Lime, Rainbow::Green),
            (Food::Blueberry, Rainbow::Blue),
            (Food::Plum, Rainbow::Blue),
            (Food::Grapes, Rainbow::Violet),
            (Food::PurpleCabbage, Rainbow::Violet),
        ];

        for (food, color) in expected {
            assert_eq!(food.color(), color, "{food:?}");
        }
    }

    #[test]
    fn given_some_foods_when_naming_them_then_the_names_are_the_english_ones() {
        assert_eq!(Food::Strawberry.name(), "strawberry");
        assert_eq!(Food::RedApple.name(), "red_apple");
        assert_eq!(Food::PurpleCabbage.name(), "purple_cabbage");
        assert_eq!(Food::Lime.name(), "lime");
    }
}
