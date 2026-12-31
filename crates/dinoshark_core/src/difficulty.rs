//! Le tre difficoltà del gioco (ADR 0062): trasformano i livelli e i parametri, non sono altri
//! livelli. Il gioco comincia sempre dalla più facile, per chi non sa ancora leggere il menu.

use crate::fixed::Fixed;
use crate::level::Level;
use crate::tuning::Tuning;

/// Quanto è difficile il gioco.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Difficulty {
    /// Ogni buca è chiusa da un ponte: non si cade mai.
    #[default]
    Easy,
    /// I livelli come sono disegnati.
    Normal,
    /// Nessun ponte sulle buche, e gli animaletti demoniaci corrono di più.
    Hard,
}

/// Quanto corrono di più gli animaletti demoniaci nel gioco difficile.
const HARD_PACE: Fixed = Fixed::ratio(3, 2);

impl Difficulty {
    /// Dalla più facile alla più difficile, come nel menu.
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];

    /// La posizione in [`Difficulty::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Il nome per l'interfaccia per agenti e la riga di comando.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Normal => "normal",
            Self::Hard => "hard",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|difficulty| difficulty.name() == name)
    }

    /// Quella dopo; dalla più difficile si torna alla più facile.
    #[must_use]
    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    /// Quella prima; dalla più facile si va alla più difficile.
    #[must_use]
    pub fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// Il livello `level` a questa difficoltà.
    #[must_use]
    pub fn level(self, level: Level) -> Level {
        match self {
            Self::Easy => level.bridge_pits(),
            Self::Normal => level,
            Self::Hard => level.open_pits(),
        }
    }

    /// I parametri del movimento a questa difficoltà.
    #[must_use]
    pub fn tuning(self) -> Tuning {
        let critter_pace = match self {
            Self::Easy | Self::Normal => Fixed::ONE,
            Self::Hard => HARD_PACE,
        };
        Tuning {
            critter_pace,
            ..Tuning::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Tile;

    /// Una buca aperta e una chiusa da un ponte.
    const LEVEL: &str = "S.......B\n##..#==##\n##..#..##";

    fn bridges(difficulty: Difficulty) -> Vec<i32> {
        let level = difficulty.level(Level::from_ascii(LEVEL).unwrap());
        (0..level.width())
            .filter(|x| level.tile(*x, 1) == Tile::Bridge)
            .collect()
    }

    #[test]
    fn given_no_choice_when_starting_then_the_game_is_easy() {
        assert_eq!(Difficulty::default(), Difficulty::Easy);
    }

    #[test]
    fn given_a_difficulty_when_going_forward_and_back_then_the_menu_goes_round() {
        let forward = Difficulty::ALL.map(Difficulty::next);
        let back = Difficulty::ALL.map(Difficulty::previous);

        assert_eq!(
            forward,
            [Difficulty::Normal, Difficulty::Hard, Difficulty::Easy]
        );
        assert_eq!(
            back,
            [Difficulty::Hard, Difficulty::Easy, Difficulty::Normal]
        );
    }

    #[test]
    fn given_every_difficulty_when_reading_its_name_then_it_comes_back() {
        for difficulty in Difficulty::ALL {
            assert_eq!(Difficulty::from_name(difficulty.name()), Some(difficulty));
        }
        assert_eq!(Difficulty::from_name("impossible"), None);
    }

    #[test]
    fn given_a_level_when_choosing_the_difficulty_then_only_the_bridges_on_the_pits_change() {
        assert_eq!(bridges(Difficulty::Easy), [2, 3, 5, 6]);
        assert_eq!(bridges(Difficulty::Normal), [5, 6]);
        assert_eq!(bridges(Difficulty::Hard), [0; 0]);
    }

    #[test]
    fn given_the_hard_game_when_reading_its_tuning_then_only_the_critters_are_faster() {
        assert_eq!(Difficulty::Easy.tuning(), Tuning::default());
        assert_eq!(Difficulty::Normal.tuning(), Tuning::default());
        assert_eq!(
            Difficulty::Hard.tuning(),
            Tuning {
                critter_pace: Fixed::ratio(3, 2),
                ..Tuning::default()
            }
        );
    }
}
