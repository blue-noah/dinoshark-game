use dinoshark_core::{Difficulty, Horizontal, Intent, Level};

use super::*;
use crate::LEVEL;
use crate::view::{FINE, Pacer, fine_point};

fn day() -> Simulation {
    let difficulty = Difficulty::Normal;
    let level = difficulty.level(Level::from_ascii(LEVEL).unwrap());
    Simulation::new(level, difficulty.tuning())
}

#[test]
fn given_a_run_when_showing_it_at_fifty_frames_then_every_frame_moves_almost_the_same() {
    let mut simulation = day();
    let mut motion = Motion::new(simulation.critters().len());
    let mut pacer = Pacer::default();
    motion.remember(&simulation);
    let mut places = Vec::new();
    for _ in 0..70 {
        let shown = motion.dinoshark(&simulation, pacer.part());
        places.push((
            fine_point(shown).0,
            fine_point(simulation.dinoshark().position).0,
        ));
        for _ in 0..pacer.ticks() {
            motion.remember(&simulation);
            simulation.step(Intent::new(Horizontal::Right, false));
        }
    }

    // A velocità piena: dopo la partenza e prima della prima buca.
    let steps = |of: fn(&(i32, i32)) -> i32| -> Vec<i32> {
        let places: Vec<i32> = places[25..50].iter().map(of).collect();
        places.windows(2).map(|pair| pair[1] - pair[0]).collect()
    };
    let spread = |steps: &[i32]| steps.iter().max().unwrap() - steps.iter().min().unwrap();
    let (smooth, raw) = (steps(|place| place.0), steps(|place| place.1));
    assert!(smooth.iter().all(|step| *step > 2 * FINE), "{smooth:?}");
    assert!(spread(&smooth) <= 1, "{smooth:?}");
    assert!(spread(&raw) >= 2 * FINE, "{raw:?}");
}

#[test]
fn given_two_places_when_going_from_one_to_the_other_then_the_parts_are_even() {
    let from = FixedVec2::new(Fixed::ONE, Fixed::ONE);
    let to = FixedVec2::new(
        Fixed::ONE + Fixed::from_raw(500),
        Fixed::ONE - Fixed::from_raw(50),
    );
    assert_eq!(between(from, to, 0), from);
    let part = between(from, to, 2);
    assert_eq!((part - from).x.raw(), 200);
    assert_eq!((part - from).y.raw(), -20);
    assert_eq!(between(from, to, PARTS), to);
}

#[test]
fn given_someone_put_elsewhere_when_showing_them_then_they_are_not_seen_on_the_way() {
    let from = FixedVec2::new(Fixed::from_int(9), Fixed::ZERO);
    let to = FixedVec2::new(Fixed::from_int(5), Fixed::ONE);
    assert_eq!(between(from, to, 1), to);
}

#[test]
fn given_a_critter_never_seen_before_when_showing_it_then_it_is_where_it_is() {
    let now = FixedVec2::new(Fixed::ONE, Fixed::ONE);
    assert_eq!(Motion::default().critter(3, now, 2), now);
}
