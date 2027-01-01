use super::*;
use crate::fixed::testing::{assert_close, at, fx};

fn level(text: &str) -> Level {
    Level::from_ascii(text).unwrap()
}

fn walk(critter: Critter, level: &Level, ticks: usize) -> Critter {
    (0..ticks).fold(critter, |critter, _| critter.step(level))
}

#[test]
fn given_every_species_when_reading_its_symbol_back_then_the_same_species_comes_out() {
    for species in Species::ALL {
        assert_eq!(Species::from_symbol(species.symbol()), Some(species));
        assert!(species.symbol().is_ascii_uppercase());
        assert!(species.speed() > fx(0.0));
    }
    assert_eq!(Species::from_symbol('S'), None);
    assert_eq!(Species::Crab.name(), "crab");
    assert_eq!(Species::Snail.name(), "snail");
    assert_eq!(Species::Imp.name(), "imp");
    assert!(Species::Crab.speed() > Species::Snail.speed());
    let names: Vec<&str> = Species::ALL.into_iter().map(Species::name).collect();
    assert_eq!(names, ["crab", "snail", "imp", "hedgehog", "penguin"]);
    let speeds: Vec<Fixed> = Species::ALL.into_iter().map(Species::speed).collect();
    assert_eq!(speeds, [fx(1.6), fx(0.7), fx(1.2), fx(1.1), fx(0.9)]);
    let flyers: Vec<Species> = Species::ALL.into_iter().filter(|s| s.flies()).collect();
    assert_eq!(flyers, [Species::Imp]);
}

#[test]
fn given_a_critter_in_a_tile_when_it_appears_then_it_stands_demonic_on_its_floor_looking_left() {
    let critter = Critter::new(Species::Crab, IVec2::new(3, 1));

    assert_eq!(critter.position, at(3.5, 1.0));
    assert_eq!(critter.direction, -1);
    assert!(critter.demonic);
    assert_eq!(critter.standing_on(), IVec2::new(3, 0));
    assert_eq!(
        critter.bounds(),
        (
            at(3.1, 1.0),
            FixedVec2::new(fx(3.9), fx(1.0) + CRITTER_SIZE.y)
        )
    );
}

#[test]
fn given_open_ground_when_a_critter_walks_then_it_moves_at_its_speed() {
    let level = level("S.........\n##########");
    let critter = Critter::new(Species::Crab, IVec2::new(8, 1));

    let walked = walk(critter, &level, 30);

    // Un passo alla volta la strada perde meno di un sessantacinquemillesimo: in mezzo secondo,
    // meno di un millesimo di casella.
    let expected = fx(8.5) - Species::Crab.speed() * fx(0.5);
    let short_by = walked.position.x - expected;
    assert!(
        short_by >= Fixed::ZERO && short_by < fx(0.001),
        "{walked:?}"
    );
    assert_close(walked.position.y, fx(1.0));
}

#[test]
fn given_the_edge_of_its_platform_when_a_critter_reaches_it_then_it_turns_back_and_never_falls() {
    let level = level("S.....\n..###.\n######");
    let critter = Critter::new(Species::Crab, IVec2::new(3, 2));

    for ticks in [30, 60, 200, 400] {
        let walked = walk(critter, &level, ticks);
        let (left, right) = walked.bounds();
        assert!(
            left.x >= fx(2.0) - Fixed::from_raw(8) && right.x <= fx(5.0) + Fixed::from_raw(8),
            "{walked:?}"
        );
        assert_close(walked.position.y, fx(2.0));
    }
}

#[test]
fn given_a_wall_when_a_critter_walks_into_it_then_it_turns_back() {
    let level = level("S....\n..#..\n#####");
    let critter = Critter {
        direction: 1,
        ..Critter::new(Species::Crab, IVec2::new(0, 1))
    };

    let walked = walk(critter, &level, 60);

    assert!(
        walked.bounds().1.x <= fx(2.0) + Fixed::from_raw(8),
        "{walked:?}"
    );
    assert_eq!(walked.direction, -1, "{walked:?}");
}

#[test]
fn given_a_rainbow_bridge_when_a_critter_walks_on_it_then_the_bridge_holds_it_like_ground() {
    let level = level("S....\n#===#");
    let critter = Critter::new(Species::Crab, IVec2::new(3, 1));

    let walked = walk(critter, &level, 30);

    assert!(walked.position.x < fx(3.5));
    assert_eq!(walked.direction, -1);
}

#[test]
fn given_a_demonic_critter_when_it_is_purified_then_it_stays_normal_and_walks_calmer() {
    let mut critter = Critter::new(Species::Snail, IVec2::new(1, 1));

    critter.purify();

    assert!(!critter.demonic);
    assert_close(critter.speed(), Species::Snail.speed() * CALM_SPEED_FACTOR);
}

#[test]
fn given_walls_on_both_sides_when_a_critter_walks_then_it_turns_only_when_its_side_touches_them() {
    let level = level("S.G.\n####");
    let mut critter = Critter::new(Species::Crab, IVec2::new(2, 1));
    let (mut left, mut right) = (Fixed::from_raw(i32::MAX), Fixed::from_raw(i32::MIN));
    for _ in 0..600 {
        critter = critter.step(&level);
        left = left.min(critter.position.x);
        right = right.max(critter.position.x);
    }

    let half = CRITTER_SIZE.x.half();
    assert!(left >= half && left < half + fx(0.05), "{left}");
    assert!(
        right <= fx(4.0) - half && right > fx(4.0) - half - fx(0.05),
        "{right}"
    );
}

#[test]
fn given_an_imp_in_a_tile_when_it_appears_then_it_hovers_a_little_above_the_bottom_looking_left() {
    let imp = Critter::new(Species::Imp, IVec2::new(3, 2));

    assert!(Species::Imp.flies() && !Species::Crab.flies() && !Species::Snail.flies());
    assert_eq!(imp.position, FixedVec2::new(fx(3.5), fx(2.0) + HOVER));
    assert_eq!(imp.home, imp.position);
    assert_eq!(imp.standing_on(), IVec2::new(3, 1));
    assert!(imp.demonic);
}

#[test]
fn given_an_imp_over_the_void_when_it_flies_then_it_never_goes_farther_than_its_patrol_from_home() {
    let level = level("S..............\n...............\n...............\n#.............#");
    let mut imp = Critter::new(Species::Imp, IVec2::new(10, 2));
    let (mut left, mut right) = (Fixed::from_raw(i32::MAX), Fixed::from_raw(i32::MIN));
    for _ in 0..900 {
        imp = imp.step(&level);
        left = left.min(imp.position.x);
        right = right.max(imp.position.x);
        assert_close(imp.position.y, fx(2.0) + HOVER);
    }

    assert!(
        (fx(10.5) - PATROL..fx(10.5) - PATROL + fx(0.05)).contains(&left),
        "{left}"
    );
    assert!(
        right <= fx(10.5) + PATROL && right > fx(10.5) + PATROL - fx(0.05),
        "{right}"
    );
}

#[test]
fn given_a_wall_near_an_imp_when_it_flies_into_it_then_it_turns_back_before_its_patrol_ends() {
    let level = level("S.....\n.#....\n######");
    let imp = Critter::new(Species::Imp, IVec2::new(3, 1));

    let flown = walk(imp, &level, 120);

    assert!(
        flown.bounds().0.x >= fx(2.0) - Fixed::from_raw(8),
        "{flown:?}"
    );
    let (mut far_left, mut imp) = (Fixed::from_raw(i32::MAX), imp);
    for _ in 0..300 {
        imp = imp.step(&level);
        far_left = far_left.min(imp.bounds().0.x);
    }
    assert!((fx(2.0)..fx(2.05)).contains(&far_left), "{far_left}");
}

#[test]
fn given_a_purified_imp_when_time_goes_by_then_it_rises_to_the_sky_without_moving_sideways() {
    let level = level("S..\n...\n###");
    let mut imp = Critter::new(Species::Imp, IVec2::new(1, 1));
    imp.purify();

    let risen = walk(imp, &level, 60);

    // Un passo alla volta la salita perde meno di un sessantacinquemillesimo: in un secondo,
    // meno di un millesimo di casella.
    let risen_by = risen.position.y - imp.position.y;
    assert!(
        risen_by <= RISE_SPEED && risen_by > RISE_SPEED - fx(0.001),
        "{risen_by}"
    );
    assert_close(risen.position.x, imp.position.x);
}

#[test]
fn given_every_species_when_asking_its_place_then_it_is_the_one_in_the_list() {
    for (index, species) in Species::ALL.into_iter().enumerate() {
        assert_eq!(species.index(), index, "{species:?}");
    }
}

#[test]
fn given_a_faster_pace_when_asking_its_speed_then_only_a_demonic_critter_runs_more() {
    let mut critter = Critter {
        pace: Fixed::from_int(2),
        ..Critter::new(Species::Crab, IVec2::new(2, 1))
    };

    assert_eq!(critter.speed(), Species::Crab.speed() * Fixed::from_int(2));
    critter.purify();
    assert_eq!(critter.speed(), Species::Crab.speed() * CALM_SPEED_FACTOR);
}

#[test]
fn given_an_edge_in_a_tile_when_counting_its_free_steps_then_the_next_one_would_leave_the_tile() {
    let stride = Fixed::from_raw(1000);

    // Verso destra restano 65 535 - 5 535 = 60 000 unità, verso sinistra 5 535.
    assert_eq!(steps_in_column(5_535, 1, stride), 60);
    assert_eq!(steps_in_column(5_535, -1, stride), 5);
    assert_eq!(steps_in_column(999, -1, stride), 0);
    assert_eq!(steps_in_column(1_000, -1, stride), 1);
}

#[test]
fn given_a_room_when_counting_the_steps_in_it_then_they_stop_at_a_tile_and_need_a_stride() {
    let stride = Fixed::from_raw(1000);

    assert_eq!(steps_within(Fixed::from_raw(2_999), stride), 2);
    assert_eq!(steps_within(Fixed::from_int(3), stride), 65);
    assert_eq!(steps_within(Fixed::ONE, Fixed::ZERO), 0);
    assert_eq!(steps_within(Fixed::ONE, Fixed::from_int(2)), 0);
}

#[test]
fn given_a_walking_critter_when_it_enters_a_column_then_it_knows_how_long_it_is_free() {
    let level = level("S.....\n######");
    let first = Critter::new(Species::Crab, IVec2::new(4, 1)).step(&level);

    // Il bordo davanti parte da 4,1: a 1,6 caselle al secondo ci mette meno di quattro passi a uscire.
    assert_eq!(first.free_steps, 2);
    assert_eq!(walk(first, &level, 2).free_steps, 0);

    let mut turned = first;
    turned.turn(1);
    assert_eq!((turned.direction, turned.free_steps), (1, 0));
    let mut calm = first;
    calm.purify();
    assert_eq!(calm.free_steps, 0);
}

/// Il bordo sinistro più lontano a cui arriva l'animaletto in `ticks` passi.
fn westmost(mut critter: Critter, level: &Level, ticks: usize) -> f32 {
    let mut west = critter.bounds().0.x;
    for _ in 0..ticks {
        critter.advance(level);
        west = west.min(critter.bounds().0.x);
    }
    west.to_f32()
}

#[test]
fn given_a_demonic_critter_coming_from_afar_when_it_nears_the_start_then_it_turns_before_the_quiet_zone()
 {
    let level = level("..S.............\n################");

    for species in [Species::Crab, Species::Snail] {
        let critter = Critter::new(species, IVec2::new(12, 1));
        let west = westmost(critter, &level, 3000);

        // La partenza è nella colonna 2: la prima che non è tranquilla è la 6.
        assert!((6.0..6.1).contains(&west), "{species:?}: {west}");
    }
    let imp = Critter::new(Species::Imp, IVec2::new(7, 1));
    assert!(westmost(imp, &level, 3000) >= 6.0);
}

#[test]
fn given_a_start_on_the_right_when_a_critter_comes_from_the_left_then_it_turns_too() {
    let level = level(".............S..\n################");
    let mut critter = Critter::new(Species::Crab, IVec2::new(2, 1));
    let mut east = critter.bounds().1.x;

    for _ in 0..3000 {
        critter.advance(&level);
        east = east.max(critter.bounds().1.x);
    }

    assert!(
        (9.9..=10.0).contains(&east.to_f32()),
        "la colonna 10 è tranquilla"
    );
}

#[test]
fn given_a_critter_born_near_the_start_when_it_walks_then_it_goes_where_it_wants() {
    let level = level("..S.............\n################");
    let critter = Critter::new(Species::Crab, IVec2::new(4, 1));

    assert!(westmost(critter, &level, 1000) < 0.1);
}

#[test]
fn given_a_critter_that_is_good_again_when_it_nears_the_start_then_it_may_come_close() {
    let level = level("..S.............\n################");
    let mut critter = Critter::new(Species::Crab, IVec2::new(8, 1));
    critter.purify();

    assert!(westmost(critter, &level, 1000) < 0.1);
}

#[test]
fn given_a_critter_inside_the_quiet_zone_when_it_walks_away_then_nothing_stops_it() {
    let level = level("..S.............\n################");
    let mut critter = Critter::new(Species::Crab, IVec2::new(12, 1));
    critter.position = at(4.5, 1.0);
    critter.turn(1);

    assert!(walk(critter, &level, 200).position.x > fx(7.0));
}
