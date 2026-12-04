//! La simulazione di una giornata: lo stesso oggetto usato dal gioco e dagli agenti (ADR 0003, ADR 0008).

use crate::controller::{Dinoshark, Event, step, tile_of};
use crate::intent::Intent;
use crate::level::{Level, Tile};
use crate::tuning::Tuning;

/// Una giornata in corso: livello, parametri, dinoshark e passi trascorsi.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    level: Level,
    tuning: Tuning,
    dinoshark: Dinoshark,
    tick: u64,
    day_over: bool,
}

impl Simulation {
    /// Una giornata appena iniziata: il dinoshark è sulla partenza.
    #[must_use]
    pub fn new(level: Level, tuning: Tuning) -> Self {
        let dinoshark = Dinoshark::new(level.start());
        Self {
            level,
            tuning,
            dinoshark,
            tick: 0,
            day_over: false,
        }
    }

    /// Avanza di un passo. Il letto viene segnalato solo la prima volta che lo si raggiunge.
    pub fn step(&mut self, intent: Intent) -> Vec<Event> {
        let (dinoshark, mut events) = step(&self.dinoshark, intent, &self.level, &self.tuning);
        self.dinoshark = dinoshark;
        self.tick += 1;
        if self.day_over {
            events.retain(|event| *event != Event::ReachedBed);
        } else if events.contains(&Event::ReachedBed) {
            self.day_over = true;
        }
        events
    }

    #[must_use]
    pub fn level(&self) -> &Level {
        &self.level
    }

    #[must_use]
    pub fn dinoshark(&self) -> &Dinoshark {
        &self.dinoshark
    }

    /// Passi trascorsi dall'inizio della giornata.
    #[must_use]
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Il dinoshark ha raggiunto il letto.
    #[must_use]
    pub fn day_over(&self) -> bool {
        self.day_over
    }

    /// Il livello disegnato a caratteri, `columns` colonne centrate sul dinoshark.
    ///
    /// `#` solido, `.` vuoto, `B` letto, `D` il dinoshark.
    #[must_use]
    pub fn render_view(&self, columns: i32) -> String {
        let width = self.level.width();
        let visible = columns.clamp(1, width);
        let body_center = self.dinoshark.center(self.tuning.body_size);
        let center = tile_of(body_center.x);
        let left = (center - visible / 2).clamp(0, width - visible);
        let marker = (center, tile_of(body_center.y));

        (0..self.level.height())
            .rev()
            .map(|y| {
                (left..left + visible)
                    .map(|x| {
                        if (x, y) == marker {
                            'D'
                        } else {
                            match self.level.tile(x, y) {
                                Tile::Solid => '#',
                                Tile::Bed => 'B',
                                Tile::Empty => '.',
                            }
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Horizontal;

    fn simulation(text: &str) -> Simulation {
        Simulation::new(Level::from_ascii(text).unwrap(), Tuning::default())
    }

    fn right() -> Intent {
        Intent::new(Horizontal::Right, false)
    }

    #[test]
    fn given_a_new_day_when_it_starts_then_the_dinoshark_is_on_the_start_at_tick_zero() {
        let simulation = simulation("S.\n##");

        assert_eq!(simulation.tick(), 0);
        assert_eq!(simulation.dinoshark().position, simulation.level().start());
        assert!(!simulation.day_over());
    }

    #[test]
    fn given_a_new_day_when_stepping_then_the_tick_advances_and_events_are_returned() {
        let mut simulation = simulation("S.\n##");

        let first = simulation.step(Intent::default());
        let second = simulation.step(Intent::default());

        assert_eq!(first, vec![Event::Landed]);
        assert!(second.is_empty());
        assert_eq!(simulation.tick(), 2);
    }

    #[test]
    fn given_a_bed_ahead_when_the_dinoshark_reaches_it_then_the_bed_is_reported_once_and_the_day_is_over()
     {
        let mut simulation = simulation("S.B\n###");

        let events: Vec<Event> = (0..120).flat_map(|_| simulation.step(right())).collect();

        assert_eq!(
            events
                .iter()
                .filter(|event| **event == Event::ReachedBed)
                .count(),
            1
        );
        assert!(simulation.day_over());
    }

    #[test]
    fn given_a_narrow_level_when_rendering_a_wide_view_then_the_whole_level_is_drawn() {
        let mut simulation = simulation("....\nS..B\n####");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(80), "....\nD..B\n####");
    }

    #[test]
    fn given_a_wide_level_when_rendering_a_narrow_view_then_it_is_centered_on_the_dinoshark() {
        let mut simulation = simulation("..........\n....S.....\n##########");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(4), "....\n..D.\n####");
    }

    #[test]
    fn given_the_dinoshark_near_an_edge_when_rendering_a_narrow_view_then_the_view_stays_inside_the_level()
     {
        let mut at_left = simulation("S........B\n##########");
        let mut at_right = simulation("........BS\n##########");
        at_left.step(Intent::default());
        at_right.step(Intent::default());

        assert_eq!(at_left.render_view(4), "D...\n####");
        assert_eq!(at_right.render_view(4), "..BD\n####");
    }

    #[test]
    fn given_a_view_of_zero_columns_when_rendering_then_one_column_is_drawn() {
        let mut simulation = simulation("S.\n##");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(0), "D\n#");
    }

    #[test]
    fn given_a_dinoshark_rising_in_a_jump_when_rendering_then_it_is_drawn_where_the_center_of_its_body_is()
     {
        let mut simulation = simulation("...\n...\nS..\n###");
        simulation.step(Intent::default());
        simulation.step(Intent::new(Horizontal::Still, true));
        simulation.step(Intent::new(Horizontal::Still, true));
        let center = simulation.dinoshark().center(Tuning::default().body_size);
        assert!(center.y > 1.75 && center.y < 2.0, "centro a {center}");

        assert_eq!(simulation.render_view(3), "...\n...\nD..\n###");
    }
}
