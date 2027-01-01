use super::*;

const CRAB: Kind = Kind {
    species: Species::Crab,
    demonic: false,
};
const IMP: Kind = Kind {
    species: Species::Imp,
    demonic: true,
};

fn shown(kind: Kind, x: i32) -> Shown {
    Shown {
        kind,
        frame: 0,
        x,
        y: 100,
        facing_right: true,
    }
}

#[test]
fn given_no_critters_when_casting_then_every_sprite_is_free() {
    assert_eq!(cast([], 0), [None; SLOTS]);
}

#[test]
fn given_a_few_critters_when_casting_then_each_gets_the_next_sprite() {
    let slots = cast([shown(CRAB, 1), shown(IMP, 2)], 0);
    assert_eq!(slots, [Some(shown(CRAB, 1)), Some(shown(IMP, 2)), None]);
}

#[test]
fn given_more_critters_than_sprites_when_casting_then_the_extra_ones_are_not_shown() {
    let slots = cast((0..8).map(|x| shown(IMP, x)), 0);
    assert_eq!(
        slots.map(|slot| slot.map(|shown| shown.x)),
        [0, 1, 2].map(Some)
    );
}

#[test]
fn given_too_many_critters_when_casting_then_the_nearest_ones_are_shown_in_order() {
    let places = |near| {
        let all = [900, 100, 500, 420].map(|x| shown(IMP, x));
        cast(all, near).map(|slot| slot.map(|shown| shown.x))
    };
    assert_eq!(places(500), [900, 500, 420].map(Some));
    assert_eq!(places(200), [100, 500, 420].map(Some));
}

#[test]
fn given_twins_on_the_same_frame_when_casting_then_each_takes_its_own_frame() {
    let last = |x| Shown {
        frame: CRITTER_FRAMES - 1,
        ..shown(CRAB, x)
    };
    let slots = cast([last(1), last(2), last(3)], 0);
    assert_eq!(
        slots.map(|slot| slot.map(|shown| (shown.frame, shown.x))),
        [Some((CRITTER_FRAMES - 1, 1)), Some((0, 2)), Some((1, 3))]
    );
}

#[test]
fn given_different_drawings_on_the_same_frame_when_casting_then_nothing_changes() {
    let demon = Kind {
        demonic: true,
        ..CRAB
    };
    let left = Shown {
        facing_right: false,
        ..shown(CRAB, 3)
    };
    let all = [shown(CRAB, 1), shown(demon, 2), left];
    assert_eq!(cast(all, 0), all.map(Some));
}

#[test]
fn given_the_free_sprites_when_listing_them_then_they_are_the_even_halves_of_the_other_pairs() {
    assert_eq!(SPRITES.len(), SLOTS);
    assert!(SPRITES.iter().all(|sprite| sprite % 2 == 0 && *sprite > 1));
}

#[test]
fn given_the_beach_when_looking_anywhere_then_there_are_never_more_critters_than_sprites() {
    use crate::art::CRITTER_WIDTH;
    use crate::view::{FINE, fine_point};
    use dinoshark_core::{Difficulty, Intent, Level, Simulation};

    let level = Level::from_ascii(crate::LEVEL).unwrap();
    let wide = FINE * (crate::SCREEN_WIDTH + i32::try_from(CRITTER_WIDTH).unwrap());
    for difficulty in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
        let mut simulation = Simulation::new(level.clone(), difficulty.tuning());
        for tick in 0..3600 {
            let mut places: Vec<i32> = simulation
                .critters()
                .iter()
                .map(|critter| fine_point(critter.position).0)
                .collect();
            places.sort_unstable();
            // Chi è nello stesso schermo del primo, per ogni primo.
            let crowd = places
                .windows(SLOTS + 1)
                .any(|row| row[SLOTS] - row[0] < wide);
            assert!(!crowd, "passo {tick}: {places:?}");
            simulation.step(Intent::default());
        }
    }
}
