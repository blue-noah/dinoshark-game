use dinoshark_core::{Event, Level, Tuning};

use super::*;
use crate::LEVEL;
use crate::place::level_of_day;

/// Gioca con il pilota fino al letto; restituisce i passi, se ci arriva entro `limit`.
fn ride(text: &str, limit: u32) -> Option<u32> {
    let mut simulation = Simulation::new(Level::from_ascii(text).unwrap(), Tuning::default());
    let mut pilot = Pilot::default();
    (1..=limit).find(|_| {
        let intent = pilot.intent(&simulation);
        simulation.step(intent);
        simulation.day_over()
    })
}

#[test]
fn given_the_first_beach_when_the_pilot_plays_then_it_reaches_the_bed_within_a_minute() {
    let ticks = ride(LEVEL, 60 * 60);

    assert!(ticks.is_some(), "il pilota non arriva al letto");
}

#[test]
fn given_every_level_when_the_pilot_plays_then_it_reaches_the_bed() {
    for day in 0..10 {
        let level = level_of_day(day).unwrap();
        let mut simulation = Simulation::new(level, Tuning::default());
        let mut pilot = Pilot::default();
        let arrived = (0..60 * 60).any(|_| {
            let intent = pilot.intent(&simulation);
            simulation.step(intent);
            simulation.day_over()
        });
        assert!(arrived, "giornata {day}");
    }
}

#[test]
fn given_a_pit_or_a_wall_ahead_when_running_then_the_pilot_jumps_over_it() {
    assert!(ride("S.....B\n##..###", 600).is_some());
    assert!(ride("......\nS.#..B\n######", 600).is_some());
}

#[test]
fn given_a_demonic_critter_ahead_when_running_then_the_pilot_jumps_on_it() {
    let text = "S...G....B\n##########";
    let mut simulation = Simulation::new(Level::from_ascii(text).unwrap(), Tuning::default());
    let mut pilot = Pilot::default();
    let mut purified = false;
    for _ in 0..600 {
        let intent = pilot.intent(&simulation);
        purified |= simulation
            .step(intent)
            .iter()
            .any(|event| matches!(event, Event::Purified(_)));
    }

    assert!(purified);
    assert!(simulation.day_over());
}

#[test]
fn given_a_jump_when_it_ends_then_the_pilot_lets_go_before_pressing_again() {
    let text = "S......................B\n#..#..#..#..#..#..#..#.#";
    let mut simulation = Simulation::new(Level::from_ascii(text).unwrap(), Tuning::default());
    let mut pilot = Pilot::default();
    let mut presses = Vec::new();
    for _ in 0..240 {
        let intent = pilot.intent(&simulation);
        presses.push(intent.jump);
        simulation.step(intent);
    }

    let runs: Vec<usize> = presses
        .split(|pressed| !pressed)
        .map(<[bool]>::len)
        .filter(|run| *run > 0)
        .collect();
    assert!(runs.len() > 1, "{runs:?}");
    assert!(
        runs.iter().all(|run| *run <= HOLD_TICKS as usize),
        "{runs:?}"
    );
}
