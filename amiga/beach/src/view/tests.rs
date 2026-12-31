use dinoshark_core::{Horizontal, Intent, Level, Simulation, Tile, Tuning};

use super::*;
use crate::planes::Geometry;

#[test]
fn given_points_of_the_level_when_placing_them_on_the_screen_then_the_level_sits_at_the_bottom() {
    let point = FixedVec2::new(Fixed::ratio(3, 2), Fixed::from_int(2));

    assert_eq!(screen_point(point), (48, 256 - 64));
    assert_eq!(screen_point(FixedVec2::ZERO), (0, 256));
    let just_left = FixedVec2::new(-Fixed::EPSILON, Fixed::ZERO);
    assert_eq!(screen_point(just_left).0, -1);
    // In quarti si distinguono anche i punti in mezzo.
    let between = FixedVec2::new(Fixed::ratio(3, 128), Fixed::ONE);
    assert_eq!(screen_point(between).0, 0);
    assert_eq!(fine_point(between), (3, 224));
    assert_eq!(fine_point(just_left).0, -1);
}

#[test]
fn given_the_dinoshark_when_placing_the_camera_then_it_stays_in_the_middle_inside_the_level() {
    assert_eq!(camera(100 * FINE, 72), 0);
    assert_eq!(camera(500 * FINE + 3, 72), 340 * FINE + 3);
    assert_eq!(camera(3000 * FINE, 72), (72 * 32 - 320) * FINE);
    assert_eq!(camera(500 * FINE, 10), 0);
}

#[test]
fn given_the_dinoshark_high_up_when_lifting_the_screen_then_its_head_stays_below_the_top() {
    // In basso lo schermo non sale.
    assert_eq!(lift(160, 32), 0);
    assert_eq!(lift(FOLLOW, 32), 0);
    // Più in alto segue la testa con dolcezza, ma non oltre la cima del livello.
    assert_eq!(lift(FOLLOW - 40, 32), 10);
    for head in -16..FOLLOW {
        let step = lift(head - 1, 32) - lift(head, 32);
        assert!((0..=1).contains(&step), "{head}");
        assert!(head + lift(head, 32) >= HEADROOM, "{head}");
    }
    assert_eq!(lift(-40, 32), 32);
    assert_eq!(lift(-40, 0), 0);
    assert_eq!(lift(-40, -8), 0);
}

#[test]
fn given_scrolls_when_reading_the_planes_then_the_left_edge_shows_the_wanted_point() {
    for scroll in 0..1408 {
        let fetch = Fetch::new(scroll);
        let shift = i32::from(fetch.shift);
        let block = i32::try_from(fetch.offset / 8).unwrap();

        assert_eq!(
            256 * block + 256 - shift,
            scroll + 256,
            "scorrimento {scroll}"
        );
        assert!((0..256).contains(&shift));
        assert_eq!(fetch.offset % 8, 0);
    }
    assert_eq!(
        Fetch::new(0),
        Fetch {
            offset: 0,
            shift: 0
        }
    );
}

#[test]
fn given_a_delay_when_splitting_it_for_bplcon1_then_each_playfield_gets_its_bits() {
    let fetch = Fetch {
        offset: 0,
        shift: 255,
    };
    assert_eq!(fetch.front(), 0x0F0F);
    assert_eq!(fetch.back(), 0xF0F0);
    let fetch = Fetch {
        offset: 0,
        shift: 21 * 4 + 2,
    };
    assert_eq!(fetch.front(), 0x0605);
    assert_eq!(fetch.back(), 0x6050);
}

#[test]
fn given_fifty_frames_when_pacing_the_game_then_it_makes_sixty_steps_one_or_two_at_a_time() {
    let mut pacer = Pacer::default();

    let ticks: Vec<u32> = (0..50).map(|_| pacer.ticks()).collect();

    assert_eq!(ticks.iter().sum::<u32>(), 60);
    assert_eq!(ticks[..5], [1, 1, 1, 1, 2]);
    assert!(ticks.iter().all(|tick| (1..=2).contains(tick)));
}

/// Quanto sale sopra il terreno, in punti, il salto più alto del dinoshark.
fn highest_jump() -> i32 {
    let level = Level::from_ascii("...\n...\n...\n...\n...\nS..\n###").unwrap();
    let mut simulation = Simulation::new(level, Tuning::default());
    let feet = |simulation: &Simulation| screen_point(simulation.dinoshark().position).1;
    let mut top = SCREEN_HEIGHT;
    let mut ground = 0;
    for tick in 0..240 {
        // Prima si posa a terra, poi salta con il tasto sempre premuto.
        if tick == 60 {
            ground = feet(&simulation);
        }
        simulation.step(Intent::new(Horizontal::Still, tick >= 60));
        top = top.min(feet(&simulation));
    }
    ground - top
}

#[test]
fn given_the_highest_platform_of_every_level_when_jumping_from_it_then_the_head_stays_below_the_top()
 {
    let jump = highest_jump();
    assert!(jump > 2 * TILE, "{jump}");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    let mut levels = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let level = Level::from_ascii(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let highest = (0..level.height())
            .rev()
            .find(|y| {
                (0..level.width()).any(|x| matches!(level.tile(x, *y), Tile::Solid | Tile::Bridge))
            })
            .unwrap();
        let head = SCREEN_HEIGHT - (highest + 1) * TILE - jump - 32;
        let on_screen = head + lift(head, Geometry::of(&level).room());
        assert!(on_screen >= HEADROOM, "{}: {on_screen}", path.display());
        levels += 1;
    }
    assert_eq!(levels, 15);
}

#[test]
fn given_a_fetch_when_asking_its_edge_then_it_is_the_nearest_point_of_the_scroll() {
    for scroll in 0..2000 {
        assert_eq!(
            Fetch::new(scroll).edge(),
            (scroll + 2) / 4 + BLOCK,
            "{scroll}"
        );
    }
}
