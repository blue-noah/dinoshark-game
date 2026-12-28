//! La progressione tra le giornate: ogni 5 giornate finisce un mondo e si accende la placca del
//! suo colore sulla cresta del dinoshark. Dalla mappa si può andare in qualunque mondo, e le
//! placche già accese restano accese. La progressione si salva in poche righe di testo.

use alloc::{format, string::String, vec::Vec};
use core::fmt;

use crate::food::Rainbow;

/// Giornate (livelli) in un mondo.
pub const DAYS_PER_WORLD: u32 = 5;

/// Il mondo arcobaleno, l'ultimo, dopo i 6 colorati: si resta lì.
pub const RAINBOW_WORLD: u32 = 6;

/// La prima riga di un salvataggio: il nome del gioco e la versione del formato.
const SAVE_HEADER: &str = "dinoshark 1";

/// Fin dove è arrivato il giocatore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    /// Giornate completate dall'inizio del gioco: decidono il posto della giornata.
    days_completed: u32,
    world: u32,
    /// Giornate completate nel mondo in corso.
    day: u32,
    /// Le placche accese, un bit per colore nell'ordine di [`Rainbow::ALL`].
    lit: u8,
}

impl Progress {
    /// La progressione di chi ha completato `days_completed` giornate senza mai cambiare mondo.
    #[must_use]
    pub fn from_days_completed(days_completed: u32) -> Self {
        let world = (days_completed / DAYS_PER_WORLD).min(RAINBOW_WORLD);
        Self {
            days_completed,
            world,
            day: days_completed % DAYS_PER_WORLD,
            // Accese le placche dei mondi colorati prima di quello in corso: i primi `world` bit.
            lit: (1 << world) - 1,
        }
    }

    /// Giornate completate dall'inizio del gioco.
    #[must_use]
    pub fn days_completed(self) -> u32 {
        self.days_completed
    }

    /// Il mondo in corso, da 0 a [`RAINBOW_WORLD`].
    #[must_use]
    pub fn world(self) -> u32 {
        self.world
    }

    /// Giornate già completate nel mondo in corso, da 0 a [`DAYS_PER_WORLD`] escluso.
    #[must_use]
    pub fn day(self) -> u32 {
        self.day
    }

    /// Il colore del mondo `world`; il mondo arcobaleno non ne ha uno solo.
    #[must_use]
    pub fn color_of(world: u32) -> Option<Rainbow> {
        usize::try_from(world)
            .ok()
            .and_then(|index| Rainbow::ALL.get(index))
            .copied()
    }

    /// Il dinoshark è andato a letto: la giornata è completata. Se era l'ultima del mondo, si
    /// passa al mondo dopo e si restituisce il colore della placca che si accende.
    pub fn complete_day(&mut self) -> Option<Rainbow> {
        self.days_completed += 1;
        self.day += 1;
        if self.day < DAYS_PER_WORLD {
            return None;
        }
        self.day = 0;
        let finished = Self::color_of(self.world);
        if let Some(color) = finished {
            self.lit |= plate(color);
        }
        self.world = (self.world + 1).min(RAINBOW_WORLD);
        finished
    }

    /// Va all'inizio del mondo `world`, scelto sulla mappa; oltre l'ultimo resta nell'ultimo.
    pub fn go_to_world(&mut self, world: u32) {
        self.world = world.min(RAINBOW_WORLD);
        self.day = 0;
    }

    /// La placca di questo colore è accesa.
    #[must_use]
    pub fn is_lit(self, color: Rainbow) -> bool {
        self.lit & plate(color) != 0
    }

    /// Il testo da salvare, che [`Progress::from_text`] rilegge.
    #[must_use]
    pub fn to_text(self) -> String {
        let plates: Vec<&str> = Rainbow::ALL
            .into_iter()
            .filter(|color| self.is_lit(*color))
            .map(Rainbow::name)
            .collect();
        format!(
            "{SAVE_HEADER}\ndays {}\nworld {}\nday {}\nplates {}\n",
            self.days_completed,
            self.world,
            self.day,
            plates.join(" ")
        )
    }

    /// Rilegge un salvataggio scritto da [`Progress::to_text`]. Le righe che non conosce le salta,
    /// così un salvataggio di una versione più nuova dello stesso formato si legge ancora.
    ///
    /// # Errors
    ///
    /// [`SaveError`] se il testo non è un salvataggio, se manca una riga o se un valore non va bene.
    pub fn from_text(text: &str) -> Result<Self, SaveError> {
        let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
        if lines.next() != Some(SAVE_HEADER) {
            return Err(SaveError::NotASave);
        }
        let fields: Vec<(&str, &str)> = lines
            .map(|line| line.split_once(' ').unwrap_or((line, "")))
            .collect();
        let field = |key: &'static str| {
            fields
                .iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.trim())
                .ok_or(SaveError::Missing(key))
        };
        let number = |key: &'static str, below: u32| {
            field(key)?
                .parse::<u32>()
                .ok()
                .filter(|value| *value < below)
                .ok_or(SaveError::Invalid(key))
        };
        let lit = field("plates")?
            .split_whitespace()
            .try_fold(0, |lit, name| {
                Rainbow::from_name(name).map(|color| lit | plate(color))
            })
            .ok_or(SaveError::Invalid("plates"))?;
        Ok(Self {
            // Deve starci ancora una giornata completata.
            days_completed: number("days", u32::MAX)?,
            world: number("world", RAINBOW_WORLD + 1)?,
            day: number("day", DAYS_PER_WORLD)?,
            lit,
        })
    }
}

/// Il bit della placca di un colore.
fn plate(color: Rainbow) -> u8 {
    1 << color.index()
}

/// Perché un testo non è un salvataggio valido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveError {
    /// Non inizia con la riga del gioco e della versione.
    NotASave,
    /// Manca la riga con questo nome.
    Missing(&'static str),
    /// La riga con questo nome ha un valore che non va bene.
    Invalid(&'static str),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASave => write!(f, "non è un salvataggio di Dinoshark"),
            Self::Missing(field) => write!(f, "manca la riga {field}"),
            Self::Invalid(field) => write!(f, "la riga {field} non è valida"),
        }
    }
}

impl core::error::Error for SaveError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(progress: Progress) -> Vec<Rainbow> {
        Rainbow::ALL
            .into_iter()
            .filter(|color| progress.is_lit(*color))
            .collect()
    }

    #[test]
    fn given_a_new_game_when_looking_at_the_crest_then_every_plate_is_off_in_the_first_world() {
        let progress = Progress::default();

        assert_eq!(progress.world(), 0);
        assert_eq!(progress.days_completed(), 0);
        assert_eq!(lit(progress), [] as [Rainbow; 0]);
    }

    #[test]
    fn given_the_first_days_of_a_world_when_completing_them_then_no_plate_lights_up() {
        let mut progress = Progress::default();

        for _ in 1..DAYS_PER_WORLD {
            assert_eq!(progress.complete_day(), None);
        }

        assert_eq!(progress.world(), 0);
        assert_eq!(lit(progress), [] as [Rainbow; 0]);
    }

    #[test]
    fn given_the_last_day_of_the_first_world_when_completing_it_then_the_red_plate_lights_up() {
        let mut progress = Progress::from_days_completed(DAYS_PER_WORLD - 1);

        let plate = progress.complete_day();

        assert_eq!(plate, Some(Rainbow::Red));
        assert_eq!(progress.world(), 1);
        assert_eq!(lit(progress), vec![Rainbow::Red]);
    }

    #[test]
    fn given_the_last_day_of_the_second_world_when_completing_it_then_the_orange_plate_lights_up_too()
     {
        let mut progress = Progress::from_days_completed(2 * DAYS_PER_WORLD - 1);

        let plate = progress.complete_day();

        assert_eq!(plate, Some(Rainbow::Orange));
        assert_eq!(lit(progress), vec![Rainbow::Red, Rainbow::Orange]);
    }

    #[test]
    fn given_the_six_colored_worlds_completed_when_looking_at_the_crest_then_it_is_all_rainbow() {
        let mut progress = Progress::from_days_completed(6 * DAYS_PER_WORLD - 1);

        let plate = progress.complete_day();

        assert_eq!(plate, Some(Rainbow::Violet));
        assert_eq!(lit(progress), Rainbow::ALL.to_vec());
        assert_eq!(progress.world(), 6);
    }

    #[test]
    fn given_the_rainbow_world_when_completing_it_then_no_new_plate_lights_up_and_the_world_stays()
    {
        let mut progress = Progress::from_days_completed(7 * DAYS_PER_WORLD - 1);

        let plate = progress.complete_day();

        assert_eq!(plate, None);
        assert_eq!(progress.world(), 6);
        assert_eq!(progress.days_completed(), 7 * DAYS_PER_WORLD);
    }

    #[test]
    fn given_a_few_days_in_a_world_when_reading_the_progress_then_world_and_day_in_it_are_known() {
        let progress = Progress::from_days_completed(2 * DAYS_PER_WORLD + 3);

        assert_eq!(progress.world(), 2);
        assert_eq!(progress.day(), 3);
        assert_eq!(lit(progress), vec![Rainbow::Red, Rainbow::Orange]);
    }

    #[test]
    fn given_many_days_in_the_rainbow_world_when_reading_the_progress_then_the_days_keep_counting()
    {
        let progress = Progress::from_days_completed(8 * DAYS_PER_WORLD + 2);

        assert_eq!(progress.world(), RAINBOW_WORLD);
        assert_eq!(progress.day(), 2);
        assert_eq!(lit(progress), Rainbow::ALL.to_vec());
    }

    #[test]
    fn given_each_world_when_asking_its_color_then_the_colored_ones_follow_the_rainbow() {
        let colors: Vec<Option<Rainbow>> =
            (0..=RAINBOW_WORLD + 1).map(Progress::color_of).collect();

        assert_eq!(
            colors,
            [
                Some(Rainbow::Red),
                Some(Rainbow::Orange),
                Some(Rainbow::Yellow),
                Some(Rainbow::Green),
                Some(Rainbow::Blue),
                Some(Rainbow::Violet),
                None,
                None,
            ]
        );
    }

    #[test]
    fn given_some_plates_lit_when_going_to_an_earlier_world_then_it_starts_there_and_the_plates_stay()
     {
        let mut progress = Progress::from_days_completed(3 * DAYS_PER_WORLD + 2);

        progress.go_to_world(0);

        assert_eq!(progress.world(), 0);
        assert_eq!(progress.day(), 0);
        assert_eq!(progress.days_completed(), 3 * DAYS_PER_WORLD + 2);
        assert_eq!(
            lit(progress),
            vec![Rainbow::Red, Rainbow::Orange, Rainbow::Yellow]
        );
    }

    #[test]
    fn given_a_world_beyond_the_last_when_going_there_then_the_rainbow_world_is_chosen() {
        let mut progress = Progress::default();

        progress.go_to_world(RAINBOW_WORLD + 4);

        assert_eq!(progress.world(), RAINBOW_WORLD);
    }

    #[test]
    fn given_a_world_chosen_on_the_map_when_finishing_it_then_its_plate_lights_up_and_the_next_one_begins()
     {
        let mut progress = Progress::default();
        progress.go_to_world(4);

        let plates: Vec<Option<Rainbow>> = (0..DAYS_PER_WORLD)
            .map(|_| progress.complete_day())
            .collect();

        assert_eq!(plates[..4], [None; 4]);
        assert_eq!(plates[4], Some(Rainbow::Blue));
        assert_eq!(lit(progress), vec![Rainbow::Blue]);
        assert_eq!(progress.world(), 5);
        assert_eq!(progress.day(), 0);
        assert_eq!(progress.days_completed(), DAYS_PER_WORLD);
    }

    #[test]
    fn given_a_progress_when_saving_and_reading_it_back_then_it_is_the_same() {
        let mut progress = Progress::from_days_completed(2 * DAYS_PER_WORLD + 1);
        progress.go_to_world(5);
        progress.complete_day();

        let text = progress.to_text();

        assert_eq!(
            text,
            "dinoshark 1\ndays 12\nworld 5\nday 1\nplates red orange\n"
        );
        assert_eq!(Progress::from_text(&text), Ok(progress));
    }

    #[test]
    fn given_a_new_game_when_saving_it_then_no_plate_is_written_and_it_reads_back() {
        let text = Progress::default().to_text();

        assert_eq!(text, "dinoshark 1\ndays 0\nworld 0\nday 0\nplates \n");
        assert_eq!(Progress::from_text(&text), Ok(Progress::default()));
    }

    #[test]
    fn given_a_save_with_blank_lines_spaces_and_unknown_rows_when_reading_it_then_they_are_skipped()
    {
        let text =
            "\n  dinoshark 1\n\nsound loud\n plates  violet   red \nday 4\nworld 6\ndays 99\n";

        let progress = Progress::from_text(text).unwrap();

        assert_eq!(progress.days_completed(), 99);
        assert_eq!(progress.world(), RAINBOW_WORLD);
        assert_eq!(progress.day(), 4);
        assert_eq!(lit(progress), vec![Rainbow::Red, Rainbow::Violet]);
    }

    #[test]
    fn given_a_save_naming_a_plate_twice_when_reading_it_then_the_plate_is_lit() {
        let text = "dinoshark 1\ndays 0\nworld 0\nday 0\nplates red red";

        assert_eq!(lit(Progress::from_text(text).unwrap()), vec![Rainbow::Red]);
    }

    #[test]
    fn given_texts_that_are_not_saves_when_reading_them_then_they_are_refused() {
        for text in ["", "dinoshark 2\ndays 0", "days 0\ndinoshark 1", "ciao"] {
            assert_eq!(
                Progress::from_text(text),
                Err(SaveError::NotASave),
                "{text:?}"
            );
        }
    }

    #[test]
    fn given_a_save_missing_a_row_when_reading_it_then_the_missing_row_is_named() {
        let full = ["days 3", "world 1", "day 2", "plates red"];
        for (skipped, name) in ["days", "world", "day", "plates"].into_iter().enumerate() {
            let rows: Vec<&str> = full
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != skipped)
                .map(|(_, row)| *row)
                .collect();
            let text = format!("dinoshark 1\n{}", rows.join("\n"));

            assert_eq!(
                Progress::from_text(&text),
                Err(SaveError::Missing(name)),
                "{text}"
            );
        }
    }

    #[test]
    fn given_a_save_with_a_bad_value_when_reading_it_then_the_bad_row_is_named() {
        let cases = [
            ("days x", "days"),
            ("days -1", "days"),
            ("days 4294967295", "days"),
            ("world 7", "world"),
            ("world", "world"),
            ("day 5", "day"),
            ("plates red pink", "plates"),
        ];
        for (row, name) in cases {
            let mut rows = ["days 3", "world 1", "day 2", "plates red"];
            let index = rows
                .iter()
                .position(|r| r.split(' ').next() == Some(name))
                .unwrap();
            rows[index] = row;
            let text = format!("dinoshark 1\n{}", rows.join("\n"));

            assert_eq!(
                Progress::from_text(&text),
                Err(SaveError::Invalid(name)),
                "{row}"
            );
        }
    }

    #[test]
    fn given_the_highest_values_allowed_when_reading_a_save_then_they_are_accepted() {
        let text = "dinoshark 1\ndays 4294967294\nworld 6\nday 4\nplates red orange yellow green blue violet";

        let progress = Progress::from_text(text).unwrap();

        assert_eq!(progress.days_completed(), u32::MAX - 1);
        assert_eq!(progress.world(), RAINBOW_WORLD);
        assert_eq!(progress.day(), DAYS_PER_WORLD - 1);
        assert_eq!(lit(progress), Rainbow::ALL.to_vec());
    }

    #[test]
    fn given_each_save_error_when_displaying_it_then_the_message_explains_the_problem() {
        assert_eq!(
            SaveError::NotASave.to_string(),
            "non è un salvataggio di Dinoshark"
        );
        assert_eq!(SaveError::Missing("day").to_string(), "manca la riga day");
        assert_eq!(
            SaveError::Invalid("world").to_string(),
            "la riga world non è valida"
        );
    }
}
