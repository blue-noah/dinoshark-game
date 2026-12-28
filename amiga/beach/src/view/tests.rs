use super::*;

#[test]
fn given_points_of_the_level_when_placing_them_on_the_screen_then_the_level_sits_at_the_bottom() {
    let point = FixedVec2::new(Fixed::ratio(3, 2), Fixed::from_int(2));

    assert_eq!(screen_point(point), (36, 256 - 48));
    assert_eq!(screen_point(FixedVec2::ZERO), (0, 256));
    let just_left = FixedVec2::new(-Fixed::EPSILON, Fixed::ZERO);
    assert_eq!(screen_point(just_left).0, -1);
}

#[test]
fn given_the_dinoshark_when_placing_the_camera_then_it_stays_in_the_middle_inside_the_level() {
    assert_eq!(camera(100, 72), 0);
    assert_eq!(camera(500, 72), 340);
    assert_eq!(camera(1800, 72), 72 * 24 - 320);
    assert_eq!(camera(500, 10), 0);
}

#[test]
fn given_scrolls_when_reading_the_planes_then_the_left_edge_shows_the_wanted_point() {
    for scroll in [0, 1, 7, 15, 16, 17, 31, 32, 340, 1408] {
        let fetch = Fetch::new(scroll);
        let delay = i32::from(fetch.delay & 0xF);
        let word = i32::try_from(fetch.offset / 2).unwrap();

        assert_eq!(16 * word + 16 - delay, scroll + 16, "scorrimento {scroll}");
        assert!((0..16).contains(&delay));
        assert_eq!(fetch.delay >> 4, fetch.delay & 0xF);
    }
    assert_eq!(
        Fetch::new(0),
        Fetch {
            offset: 0,
            delay: 0
        }
    );
    assert_eq!(
        Fetch::new(17),
        Fetch {
            offset: 4,
            delay: 0xFF
        }
    );
    assert_eq!(Fetch::new(-5), Fetch::new(0));
}

#[test]
fn given_fifty_frames_when_pacing_the_game_then_it_makes_sixty_steps_one_or_two_at_a_time() {
    let mut pacer = Pacer::default();

    let ticks: Vec<u32> = (0..50).map(|_| pacer.ticks()).collect();

    assert_eq!(ticks.iter().sum::<u32>(), 60);
    assert_eq!(ticks[..5], [1, 1, 1, 1, 2]);
    assert!(ticks.iter().all(|tick| (1..=2).contains(tick)));
}
