//! Il conto dei cibi mangiati e degli animaletti tornati buoni: quello di una giornata e quello
//! dall'inizio del gioco, che si porta dietro da un mondo all'altro (ADR 0055).

use alloc::{format, string::String, vec::Vec};

use crate::critter::Species;
use crate::food::Food;
use crate::simulation::Simulation;

/// Le righe del salvataggio con il conto.
const FOODS_ROW: &str = "foods";
const CRITTERS_ROW: &str = "critters";

/// Quanti cibi e quanti animaletti, specie per specie. Un conto pieno resta al massimo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Nell'ordine di [`Food::ALL`].
    foods: [u32; Food::ALL.len()],
    /// Nell'ordine di [`Species::ALL`].
    critters: [u32; Species::ALL.len()],
}

impl Default for Tally {
    fn default() -> Self {
        Self {
            foods: [0; Food::ALL.len()],
            critters: [0; Species::ALL.len()],
        }
    }
}

impl Tally {
    /// Il conto di una giornata, fin dove è arrivata: ogni cibo mangiato e ogni animaletto che non
    /// è più demoniaco.
    #[must_use]
    pub fn of_day(day: &Simulation) -> Self {
        let mut tally = Self::default();
        for food in day.meal() {
            tally.foods[food.index()] += 1;
        }
        for critter in day.critters().iter().filter(|critter| !critter.demonic) {
            tally.critters[critter.species.index()] += 1;
        }
        tally
    }

    /// Quante volte si è mangiato questo cibo.
    #[must_use]
    pub fn food(&self, food: Food) -> u32 {
        self.foods[food.index()]
    }

    /// Quanti animaletti di questa specie sono tornati buoni.
    #[must_use]
    pub fn critter(&self, species: Species) -> u32 {
        self.critters[species.index()]
    }

    /// Tutti i cibi mangiati.
    #[must_use]
    pub fn all_foods(&self) -> u32 {
        sum(&self.foods)
    }

    /// Tutti gli animaletti tornati buoni.
    #[must_use]
    pub fn all_critters(&self) -> u32 {
        sum(&self.critters)
    }

    /// Questo conto più quello di `day`.
    #[must_use]
    pub fn plus(mut self, day: &Self) -> Self {
        let mine = self.foods.iter_mut().chain(&mut self.critters);
        for (count, more) in mine.zip(day.foods.iter().chain(&day.critters)) {
            *count = count.saturating_add(*more);
        }
        self
    }

    /// Le righe da aggiungere al salvataggio di [`crate::Progress`], che [`Tally::from_text`]
    /// rilegge.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!(
            "{FOODS_ROW} {}\n{CRITTERS_ROW} {}\n",
            row(Food::ALL.map(Food::name), &self.foods),
            row(Species::ALL.map(Species::name), &self.critters)
        )
    }

    /// Rilegge il conto da un salvataggio. Non fallisce mai: quello che manca, come nei salvataggi
    /// di prima, o che non si capisce vale zero, e il resto del salvataggio resta buono.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut tally = Self::default();
        for line in text.lines() {
            match line.trim().split_once(' ') {
                Some((FOODS_ROW, row)) => {
                    read(row, Food::ALL.map(Food::name), &mut tally.foods);
                }
                Some((CRITTERS_ROW, row)) => {
                    read(row, Species::ALL.map(Species::name), &mut tally.critters);
                }
                _ => {}
            }
        }
        tally
    }
}

fn sum(counts: &[u32]) -> u32 {
    counts.iter().copied().fold(0, u32::saturating_add)
}

/// I conti diversi da zero, come `crab:2 snail:1`.
fn row<const N: usize>(names: [&str; N], counts: &[u32; N]) -> String {
    let entries: Vec<String> = names
        .into_iter()
        .zip(counts)
        .filter(|(_, count)| **count != 0)
        .map(|(name, count)| format!("{name}:{count}"))
        .collect();
    entries.join(" ")
}

fn read<const N: usize>(row: &str, names: [&str; N], counts: &mut [u32; N]) {
    for (name, count) in row.split_whitespace().filter_map(|one| one.split_once(':')) {
        let index = names.iter().position(|known| *known == name);
        if let (Some(index), Ok(count)) = (index, count.parse()) {
            counts[index] = count;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Horizontal, Intent, Level, Progress, Tuning};

    fn tally(foods: &[(Food, u32)], critters: &[(Species, u32)]) -> Tally {
        let mut tally = Tally::default();
        for (food, count) in foods {
            tally.foods[food.index()] = *count;
        }
        for (species, count) in critters {
            tally.critters[species.index()] = *count;
        }
        tally
    }

    fn day(text: &str, menu: &[Food]) -> Simulation {
        let level = Level::from_ascii(text).unwrap().serve(menu);
        Simulation::new(level, Tuning::default())
    }

    #[test]
    fn given_a_new_day_when_counting_it_then_there_is_nothing_and_demonic_critters_do_not_count() {
        let day = day("S.*G.B\n######", &[Food::Kiwi]);

        assert_eq!(Tally::of_day(&day), Tally::default());
        assert_eq!(Tally::default().all_foods(), 0);
        assert_eq!(Tally::default().all_critters(), 0);
    }

    #[test]
    fn given_a_day_with_a_repeated_menu_when_eating_then_each_food_is_counted_on_its_own() {
        let mut day = day("S***.B\n######", &[Food::Kiwi, Food::Lime]);
        for _ in 0..600 {
            day.step(Intent::new(Horizontal::Right, false));
        }

        let tally = Tally::of_day(&day);

        assert_eq!(day.meal().len(), 3);
        assert_eq!(tally.food(Food::Kiwi), 2);
        assert_eq!(tally.food(Food::Lime), 1);
        assert_eq!(tally.food(Food::Cherry), 0);
        assert_eq!(tally.all_foods(), 3);
        assert_eq!(tally.all_critters(), 0);
    }

    #[test]
    fn given_a_critter_turned_good_when_the_day_goes_on_then_it_counts_once() {
        // Il dinoshark cade sul granchio chiuso tra due muri.
        let mut day = day("S....\n.....\n.....\nG#...\n#####", &[]);
        for _ in 0..240 {
            day.step(Intent::default());
        }

        let tally = Tally::of_day(&day);

        assert_eq!(tally.critter(Species::Crab), 1);
        assert_eq!(tally.critter(Species::Snail), 0);
        assert_eq!(tally.all_critters(), 1);
        assert_eq!(tally.all_foods(), 0);
    }

    #[test]
    fn given_two_tallies_when_adding_them_then_each_count_is_the_sum() {
        let before = tally(&[(Food::Kiwi, 4)], &[(Species::Imp, 1)]);
        let today = tally(
            &[(Food::Kiwi, 2), (Food::Fig, 3)],
            &[(Species::Imp, 1), (Species::Crab, 5)],
        );

        let after = before.plus(&today);

        assert_eq!(
            after,
            tally(
                &[(Food::Kiwi, 6), (Food::Fig, 3)],
                &[(Species::Imp, 2), (Species::Crab, 5)]
            )
        );
        assert_eq!(after.all_foods(), 9);
        assert_eq!(after.all_critters(), 7);
    }

    #[test]
    fn given_full_counts_when_adding_more_then_they_stay_full() {
        let full = tally(
            &[(Food::Kiwi, u32::MAX), (Food::Fig, 1)],
            &[(Species::Imp, u32::MAX), (Species::Crab, 1)],
        );

        let after = full.plus(&full);

        assert_eq!(after.food(Food::Kiwi), u32::MAX);
        assert_eq!(after.critter(Species::Imp), u32::MAX);
        assert_eq!(after.all_foods(), u32::MAX);
        assert_eq!(after.all_critters(), u32::MAX);
    }

    #[test]
    fn given_a_tally_when_saving_and_reading_it_back_then_it_is_the_same() {
        let tally = tally(
            &[(Food::Strawberry, 3), (Food::PurpleCabbage, 12)],
            &[(Species::Crab, 2), (Species::Penguin, 1)],
        );

        let text = tally.to_text();

        assert_eq!(
            text,
            "foods strawberry:3 purple_cabbage:12\ncritters crab:2 penguin:1\n"
        );
        assert_eq!(Tally::from_text(&text), tally);
    }

    #[test]
    fn given_an_empty_tally_when_saving_it_then_it_reads_back_empty() {
        let text = Tally::default().to_text();

        assert_eq!(text, "foods \ncritters \n");
        assert_eq!(Tally::from_text(&text), Tally::default());
    }

    #[test]
    fn given_progress_and_tally_in_one_save_when_reading_them_then_neither_disturbs_the_other() {
        let progress = Progress::from_days_completed(7);
        let tally = tally(&[(Food::Orange, 9)], &[(Species::Snail, 4)]);
        let text = format!("{}{}", progress.to_text(), tally.to_text());

        assert_eq!(Progress::from_text(&text), Ok(progress));
        assert_eq!(Tally::from_text(&text), tally);
    }

    #[test]
    fn given_an_older_save_when_reading_the_tally_then_it_starts_from_zero() {
        let text = Progress::from_days_completed(12).to_text();

        assert_eq!(Tally::from_text(&text), Tally::default());
    }

    #[test]
    fn given_a_spoiled_tally_when_reading_it_then_the_good_counts_and_the_progress_are_kept() {
        let progress = Progress::from_days_completed(3);
        let text = format!(
            "{}  foods kiwi:2 pizza:4 fig:molti lime banana:-1 plum:99999999999 pear:5\ncritters\n",
            progress.to_text()
        );

        assert_eq!(
            Tally::from_text(&text),
            tally(&[(Food::Kiwi, 2), (Food::Pear, 5)], &[])
        );
        assert_eq!(Progress::from_text(&text), Ok(progress));
    }
}
