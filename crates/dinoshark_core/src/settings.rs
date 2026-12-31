//! Le scelte che restano da una partita all'altra e non sono progressi (ADR 0062).

use alloc::{format, string::String};

/// La riga del salvataggio con il suono.
const SOUND_ROW: &str = "sound";
const ON: &str = "on";
const OFF: &str = "off";

/// Le scelte di chi gioca.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Settings {
    /// Niente musica né suoni.
    pub muted: bool,
}

impl Settings {
    /// Le righe da aggiungere al salvataggio di [`crate::Progress`], che [`Settings::from_text`]
    /// rilegge.
    #[must_use]
    pub fn to_text(self) -> String {
        let sound = if self.muted { OFF } else { ON };
        format!("{SOUND_ROW} {sound}\n")
    }

    /// Rilegge le scelte da un salvataggio. Non fallisce mai: senza la riga, come nei salvataggi di
    /// prima, o se non si capisce, il suono è acceso.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let muted = text
            .lines()
            .any(|line| line.trim().split_once(' ') == Some((SOUND_ROW, OFF)));
        Self { muted }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progress::Progress;
    use crate::tally::Tally;

    #[test]
    fn given_the_sound_on_or_off_when_saving_and_reading_then_it_stays_so() {
        for muted in [false, true] {
            let settings = Settings { muted };

            assert_eq!(Settings::from_text(&settings.to_text()), settings);
        }
    }

    #[test]
    fn given_a_save_without_the_sound_or_a_strange_one_when_reading_then_the_sound_is_on() {
        for text in ["", "sound", "sound boh\n", "food off\n"] {
            assert_eq!(Settings::from_text(text), Settings::default(), "{text}");
        }
    }

    #[test]
    fn given_a_whole_save_when_reading_then_every_part_finds_its_own_lines() {
        let (progress, tally) = (Progress::from_days_completed(12), Tally::default());
        let settings = Settings { muted: true };
        let text = progress.to_text() + &tally.to_text() + &settings.to_text();

        assert_eq!(Progress::from_text(&text), Ok(progress));
        assert_eq!(Tally::from_text(&text), tally);
        assert_eq!(Settings::from_text(&text), settings);
    }
}
