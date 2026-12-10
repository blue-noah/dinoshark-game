use super::*;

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
        assert!(species.speed() > 0.0);
    }
    assert_eq!(Species::from_symbol('S'), None);
    assert_eq!(Species::Crab.name(), "crab");
    assert_eq!(Species::Snail.name(), "snail");
    assert!(Species::Crab.speed() > Species::Snail.speed());
}

#[test]
fn given_a_critter_in_a_tile_when_it_appears_then_it_stands_demonic_on_its_floor_looking_left() {
    let critter = Critter::new(Species::Crab, IVec2::new(3, 1));

    assert_eq!(critter.position, Vec2::new(3.5, 1.0));
    assert!((critter.direction + 1.0).abs() < f32::EPSILON);
    assert!(critter.demonic);
    assert_eq!(critter.standing_on(), IVec2::new(3, 0));
    assert_eq!(
        critter.bounds(),
        (Vec2::new(3.1, 1.0), Vec2::new(3.9, 1.0 + CRITTER_SIZE.y))
    );
}

#[test]
fn given_open_ground_when_a_critter_walks_then_it_moves_at_its_speed() {
    let level = level("S.....\n######");
    let critter = Critter::new(Species::Crab, IVec2::new(4, 1));

    let walked = walk(critter, &level, 30);

    let expected = 4.5 - Species::Crab.speed() * 0.5;
    assert!((walked.position.x - expected).abs() < 1e-4, "{walked:?}");
    assert!((walked.position.y - 1.0).abs() < f32::EPSILON);
}

#[test]
fn given_the_edge_of_its_platform_when_a_critter_reaches_it_then_it_turns_back_and_never_falls() {
    let level = level("S.....\n..###.\n######");
    let critter = Critter::new(Species::Crab, IVec2::new(3, 2));

    for ticks in [30, 60, 200, 400] {
        let walked = walk(critter, &level, ticks);
        let (left, right) = walked.bounds();
        assert!(left.x >= 2.0 - 1e-3 && right.x <= 5.0 + 1e-3, "{walked:?}");
        assert!((walked.position.y - 2.0).abs() < f32::EPSILON);
    }
}

#[test]
fn given_a_wall_when_a_critter_walks_into_it_then_it_turns_back() {
    let level = level("S....\n..#..\n#####");
    let critter = Critter {
        direction: 1.0,
        ..Critter::new(Species::Crab, IVec2::new(0, 1))
    };

    let walked = walk(critter, &level, 60);

    assert!(walked.bounds().1.x <= 2.0 + 1e-3, "{walked:?}");
    assert!((walked.direction + 1.0).abs() < f32::EPSILON, "{walked:?}");
}

#[test]
fn given_a_rainbow_bridge_when_a_critter_walks_on_it_then_the_bridge_holds_it_like_ground() {
    let level = level("S....\n#===#");
    let critter = Critter::new(Species::Crab, IVec2::new(3, 1));

    let walked = walk(critter, &level, 30);

    assert!(walked.position.x < 3.5);
    assert!((walked.direction + 1.0).abs() < f32::EPSILON);
}

#[test]
fn given_a_demonic_critter_when_it_is_purified_then_it_stays_normal_and_walks_calmer() {
    let mut critter = Critter::new(Species::Snail, IVec2::new(1, 1));

    critter.purify();

    assert!(!critter.demonic);
    assert!((critter.speed() - Species::Snail.speed() * CALM_SPEED_FACTOR).abs() < f32::EPSILON);
}

#[test]
fn given_walls_on_both_sides_when_a_critter_walks_then_it_turns_only_when_its_side_touches_them() {
    let level = level("S.G.\n####");
    let mut critter = Critter::new(Species::Crab, IVec2::new(2, 1));
    let (mut left, mut right) = (f32::MAX, f32::MIN);
    for _ in 0..600 {
        critter = critter.step(&level);
        left = left.min(critter.position.x);
        right = right.max(critter.position.x);
    }

    let half = CRITTER_SIZE.x / 2.0;
    assert!(left >= half && left < half + 0.05, "{left}");
    assert!(right <= 4.0 - half && right > 4.0 - half - 0.05, "{right}");
}
