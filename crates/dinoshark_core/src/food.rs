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

/// Un cibo sano. Per ora quelli dei primi due mondi, rosso e arancione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Food {
    Strawberry,
    Cherry,
    Watermelon,
    RedApple,
    Tomato,
    RedPepper,
    Radish,
    Orange,
    Apricot,
    Mandarin,
    Carrot,
    Pumpkin,
}

impl Food {
    /// Tutti i cibi.
    pub const ALL: [Self; 12] = [
        Self::Strawberry,
        Self::Cherry,
        Self::Watermelon,
        Self::RedApple,
        Self::Tomato,
        Self::RedPepper,
        Self::Radish,
        Self::Orange,
        Self::Apricot,
        Self::Mandarin,
        Self::Carrot,
        Self::Pumpkin,
    ];

    /// Il colore del cibo: decide le scintille quando viene mangiato.
    #[must_use]
    pub fn color(self) -> Rainbow {
        match self {
            Self::Strawberry
            | Self::Cherry
            | Self::Watermelon
            | Self::RedApple
            | Self::Tomato
            | Self::RedPepper
            | Self::Radish => Rainbow::Red,
            Self::Orange | Self::Apricot | Self::Mandarin | Self::Carrot | Self::Pumpkin => {
                Rainbow::Orange
            }
        }
    }

    /// Il carattere che lo rappresenta nei livelli disegnati a caratteri: l'iniziale italiana,
    /// o una lettera del nome quando l'iniziale è già presa.
    #[must_use]
    pub fn symbol(self) -> char {
        match self {
            Self::Strawberry => 'f',
            Self::Cherry => 'c',
            Self::Watermelon => 'a',
            Self::RedApple => 'm',
            Self::Tomato => 'p',
            Self::RedPepper => 'e',
            Self::Radish => 'r',
            Self::Orange => 'o',
            Self::Apricot => 'l',
            Self::Mandarin => 'n',
            Self::Carrot => 't',
            Self::Pumpkin => 'z',
        }
    }

    /// Il cibo rappresentato da un carattere, se ce n'è uno.
    #[must_use]
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Self::ALL.into_iter().find(|food| food.symbol() == symbol)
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
            Self::Orange => "orange",
            Self::Apricot => "apricot",
            Self::Mandarin => "mandarin",
            Self::Carrot => "carrot",
            Self::Pumpkin => "pumpkin",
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
    fn given_every_food_when_reading_its_symbol_back_then_the_same_food_comes_out() {
        for food in Food::ALL {
            assert_eq!(Food::from_symbol(food.symbol()), Some(food), "{food:?}");
        }
    }

    #[test]
    fn given_the_level_symbols_when_looking_for_a_food_then_none_is_found() {
        for symbol in ['#', '.', ' ', 'S', 'B', 'x'] {
            assert_eq!(Food::from_symbol(symbol), None, "{symbol:?}");
        }
    }

    #[test]
    fn given_every_food_when_naming_it_then_names_and_symbols_are_all_different() {
        let names: HashSet<&str> = Food::ALL.into_iter().map(Food::name).collect();
        let symbols: HashSet<char> = Food::ALL.into_iter().map(Food::symbol).collect();

        assert_eq!(names.len(), Food::ALL.len());
        assert_eq!(symbols.len(), Food::ALL.len());
    }

    #[test]
    fn given_the_foods_of_the_first_worlds_when_reading_their_color_then_they_match_the_design() {
        let red = [
            Food::Strawberry,
            Food::Cherry,
            Food::Watermelon,
            Food::RedApple,
            Food::Tomato,
            Food::RedPepper,
            Food::Radish,
        ];
        let orange = [
            Food::Orange,
            Food::Apricot,
            Food::Mandarin,
            Food::Carrot,
            Food::Pumpkin,
        ];

        assert!(red.into_iter().all(|food| food.color() == Rainbow::Red));
        assert!(
            orange
                .into_iter()
                .all(|food| food.color() == Rainbow::Orange)
        );
    }

    #[test]
    fn given_some_foods_when_naming_them_then_the_names_are_the_english_ones() {
        assert_eq!(Food::Strawberry.name(), "strawberry");
        assert_eq!(Food::RedApple.name(), "red_apple");
        assert_eq!(Food::Pumpkin.name(), "pumpkin");
    }
}
