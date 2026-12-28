//! La progressione tra le giornate: ogni 5 giornate finisce un mondo e si accende la placca del
//! suo colore sulla cresta del dinoshark.

use crate::food::Rainbow;

/// Giornate (livelli) in un mondo.
pub const DAYS_PER_WORLD: u32 = 5;

/// Fin dove è arrivato il giocatore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    days_completed: u32,
}

impl Progress {
    /// Riprende da un numero di giornate già completate, per esempio da un salvataggio.
    #[must_use]
    pub fn from_days_completed(days_completed: u32) -> Self {
        Self { days_completed }
    }

    /// Giornate completate dall'inizio del gioco.
    #[must_use]
    pub fn days_completed(self) -> u32 {
        self.days_completed
    }

    /// Il mondo in corso, da 0. Dopo i 6 mondi colorati si resta nel mondo arcobaleno, il settimo.
    #[must_use]
    pub fn world(self) -> u32 {
        (self.days_completed / DAYS_PER_WORLD).min(RAINBOW_WORLD)
    }

    /// Il dinoshark è andato a letto: la giornata è completata. Se era l'ultima del mondo,
    /// restituisce il colore della placca che si accende.
    pub fn complete_day(&mut self) -> Option<Rainbow> {
        self.days_completed += 1;
        if !self.days_completed.is_multiple_of(DAYS_PER_WORLD) {
            return None;
        }
        // Il mondo n (da 1) ha il colore n dell'arcobaleno; il mondo arcobaleno non ne ha.
        let finished_world = self.worlds_completed();
        Rainbow::ALL
            .into_iter()
            .zip(1..)
            .find(|(_, world)| *world == finished_world)
            .map(|(color, _)| color)
    }

    /// La placca di questo colore è accesa.
    #[must_use]
    pub fn is_lit(self, color: Rainbow) -> bool {
        usize::try_from(self.worlds_completed()).is_ok_and(|worlds| color.index() < worlds)
    }

    fn worlds_completed(self) -> u32 {
        self.days_completed / DAYS_PER_WORLD
    }
}

/// Il mondo finale, dopo i 6 colorati.
const RAINBOW_WORLD: u32 = 6;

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
}
