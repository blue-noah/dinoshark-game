use super::*;
use crate::fixed::testing::{assert_close, at, fx};
use crate::intent::Horizontal;

const FLAT: &str = "\
........................................
S.......................................
########################################
";

/// Un bordo alto con il vuoto a destra: per il coyote time.
const LEDGE: &str = "\
S.......
####....
#.......
#.......
#.......
#.......
";

/// Un ponte arcobaleno sopra la partenza, a portata di salto.
const BRIDGE_ABOVE: &str = "\
.....
.==..
.S...
#####
";

fn level(text: &str) -> Level {
    Level::from_ascii(text).unwrap()
}

fn still() -> Intent {
    Intent::default()
}

fn right() -> Intent {
    Intent::new(Horizontal::Right, false)
}

fn jump() -> Intent {
    Intent::new(Horizontal::Still, true)
}

/// Un dinoshark appoggiato sulla partenza.
fn settled(level: &Level) -> Dinoshark {
    let (dinoshark, _) = step(
        &Dinoshark::new(level.start()),
        still(),
        level,
        &Tuning::default(),
    );
    dinoshark
}

/// Un dinoshark sospeso in aria, già in movimento.
fn airborne(position: FixedVec2, velocity: FixedVec2) -> Dinoshark {
    Dinoshark {
        velocity,
        ..Dinoshark::new(position)
    }
}

/// Applica gli intent in ordine; restituisce lo stato finale e gli eventi di ogni passo.
fn run(
    mut dinoshark: Dinoshark,
    intents: impl IntoIterator<Item = Intent>,
    level: &Level,
) -> (Dinoshark, Vec<Vec<Event>>) {
    let tuning = Tuning::default();
    let mut all = Vec::new();
    for intent in intents {
        let (next, events) = step(&dinoshark, intent, level, &tuning);
        dinoshark = next;
        all.push(events);
    }
    (dinoshark, all)
}

/// Ripete l'intent finché `done` è vero; si arrende dopo un numero di passi limitato, perché
/// un test non resti mai bloccato (ADR 0006).
fn step_until(
    mut dinoshark: Dinoshark,
    intent: Intent,
    level: &Level,
    done: impl Fn(&Dinoshark, &[Event]) -> bool,
) -> (Dinoshark, usize) {
    for tick in 1..=600 {
        let (next, events) = step(&dinoshark, intent, level, &Tuning::default());
        dinoshark = next;
        if done(&dinoshark, &events) {
            return (dinoshark, tick);
        }
    }
    panic!("la condizione attesa non si è verificata in 600 passi");
}

fn repeat(intent: Intent, ticks: usize) -> impl Iterator<Item = Intent> {
    core::iter::repeat_n(intent, ticks)
}

fn count(events: &[Vec<Event>], wanted: Event) -> usize {
    events
        .iter()
        .flatten()
        .filter(|event| **event == wanted)
        .count()
}

#[test]
fn given_a_new_dinoshark_on_the_start_when_the_first_step_runs_then_it_lands_on_the_ground() {
    let level = level(FLAT);

    let (dinoshark, events) = step(
        &Dinoshark::new(level.start()),
        still(),
        &level,
        &Tuning::default(),
    );

    assert!(dinoshark.grounded);
    assert_eq!(dinoshark.position, level.start());
    assert_eq!(dinoshark.velocity, FixedVec2::ZERO);
    assert_eq!(events, vec![Event::Landed]);
}

#[test]
fn given_a_dinoshark_on_the_ground_when_no_button_is_pressed_then_it_does_not_move() {
    let level = level(FLAT);

    let (dinoshark, events) = run(settled(&level), repeat(still(), 60), &level);

    assert_eq!(dinoshark.position, level.start());
    assert!(dinoshark.grounded);
    assert!(events.iter().all(Vec::is_empty));
}

#[test]
fn given_a_dinoshark_on_the_ground_when_moving_right_then_it_accelerates_up_to_the_run_speed() {
    let level = level(FLAT);
    let tuning = Tuning::default();

    let (after_one, _) = run(settled(&level), repeat(right(), 1), &level);
    let (after_many, _) = run(settled(&level), repeat(right(), 20), &level);

    assert_close(after_one.velocity.x, tuning.ground_acceleration.per_tick());
    assert_close(
        after_one.position.x,
        level.start().x + after_one.velocity.x.per_tick(),
    );
    assert_close(after_many.velocity.x, tuning.run_speed);
}

#[test]
fn given_a_dinoshark_on_the_ground_when_moving_left_then_it_accelerates_to_the_left() {
    let level = level(FLAT);
    let start = airborne(at(20.5, 1.0), FixedVec2::ZERO);
    let (standing, _) = run(start, repeat(still(), 1), &level);

    let (dinoshark, _) = run(
        standing,
        repeat(Intent::new(Horizontal::Left, false), 1),
        &level,
    );

    assert_close(
        dinoshark.velocity.x,
        -Tuning::default().ground_acceleration.per_tick(),
    );
}

#[test]
fn given_a_running_dinoshark_when_the_direction_is_released_then_it_slows_down_to_a_stop() {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let (running, _) = run(settled(&level), repeat(right(), 20), &level);

    let (after_one, _) = run(running, repeat(still(), 1), &level);
    let (after_many, _) = run(running, repeat(still(), 20), &level);

    assert_close(
        after_one.velocity.x,
        tuning.run_speed - tuning.ground_acceleration.per_tick(),
    );
    assert_eq!(after_many.velocity.x, fx(0.0));
}

#[test]
fn given_a_dinoshark_in_the_air_when_moving_right_then_it_uses_the_air_acceleration() {
    let level = level(FLAT);

    let (dinoshark, _) = run(
        airborne(at(5.5, 10.0), FixedVec2::ZERO),
        repeat(right(), 1),
        &level,
    );

    assert_close(
        dinoshark.velocity.x,
        Tuning::default().air_acceleration.per_tick(),
    );
}

#[test]
fn given_a_dinoshark_on_the_ground_when_jump_is_pressed_then_it_jumps_with_the_jump_speed() {
    let level = level(FLAT);
    let tuning = Tuning::default();

    let (dinoshark, events) = run(settled(&level), repeat(jump(), 1), &level);

    assert_eq!(events, vec![vec![Event::Jumped]]);
    assert!(!dinoshark.grounded);
    let expected_speed = tuning.jump_speed - tuning.gravity.per_tick();
    assert_close(dinoshark.velocity.y, expected_speed);
    assert_close(
        dinoshark.position.y,
        level.start().y + expected_speed.per_tick(),
    );
}

#[test]
fn given_jump_held_down_when_the_dinoshark_lands_then_it_does_not_jump_again() {
    let level = level(FLAT);

    let (dinoshark, events) = run(settled(&level), repeat(jump(), 180), &level);

    assert_eq!(count(&events, Event::Jumped), 1);
    assert_eq!(count(&events, Event::Landed), 1);
    assert!(dinoshark.grounded);
}

#[test]
fn given_jump_released_after_landing_when_pressed_again_then_it_jumps_again() {
    let level = level(FLAT);
    let intents = repeat(jump(), 1)
        .chain(repeat(still(), 120))
        .chain(repeat(jump(), 1));

    let (_, events) = run(settled(&level), intents, &level);

    assert_eq!(count(&events, Event::Jumped), 2);
}

#[test]
fn given_a_jump_when_the_button_is_held_then_it_goes_higher_than_with_a_tap() {
    let level = level(FLAT);
    let peak = |intents: Vec<Intent>| {
        let mut dinoshark = settled(&level);
        let mut highest = dinoshark.position.y;
        for intent in intents {
            dinoshark = step(&dinoshark, intent, &level, &Tuning::default()).0;
            highest = highest.max(dinoshark.position.y);
        }
        highest - level.start().y
    };

    let held = peak(repeat(jump(), 90).collect());
    let tapped = peak(repeat(jump(), 1).chain(repeat(still(), 89)).collect());

    assert!(held > fx(2.0), "salto tenuto alto {held}");
    assert!(tapped < held.half(), "salto breve alto {tapped}");
    assert!(tapped > fx(0.5), "salto breve alto {tapped}");
}

#[test]
fn given_a_jump_released_while_rising_when_the_next_step_runs_then_the_rising_speed_is_cut() {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let (jumping, _) = run(settled(&level), repeat(jump(), 1), &level);

    let (dinoshark, _) = run(jumping, repeat(still(), 1), &level);

    let expected = jumping.velocity.y * tuning.jump_cut_multiplier - tuning.gravity.per_tick();
    assert_close(dinoshark.velocity.y, expected);
}

#[test]
fn given_a_jump_released_after_the_peak_when_falling_then_the_falling_speed_is_not_cut() {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let (falling, _) = run(settled(&level), repeat(jump(), 40), &level);
    assert!(falling.velocity.y < -tuning.apex_speed_threshold);

    let (dinoshark, _) = run(falling, repeat(still(), 1), &level);

    assert_close(
        dinoshark.velocity.y,
        falling.velocity.y - tuning.gravity.per_tick(),
    );
}

/// Cammina oltre il bordo, aspetta `ticks_in_the_air` passi in aria contando quello in cui lo
/// lascia, poi preme il salto.
fn jumps_after_leaving_the_ledge(ticks_in_the_air: u32) -> bool {
    let level = level(LEDGE);
    let (dinoshark, _) = step_until(settled(&level), right(), &level, |dinoshark, _| {
        !dinoshark.grounded
    });
    let waiting = usize::try_from(ticks_in_the_air - 1).unwrap();
    let (in_the_air, _) = run(dinoshark, repeat(right(), waiting), &level);

    let (_, events) = run(
        in_the_air,
        repeat(Intent::new(Horizontal::Right, true), 1),
        &level,
    );

    events[0].contains(&Event::Jumped)
}

#[test]
fn given_a_dinoshark_that_just_left_a_ledge_when_jumping_within_the_coyote_time_then_it_jumps() {
    let coyote = Tuning::default().coyote_ticks;

    assert!(jumps_after_leaving_the_ledge(1));
    assert!(jumps_after_leaving_the_ledge(coyote));
}

#[test]
fn given_a_dinoshark_that_left_a_ledge_when_jumping_after_the_coyote_time_then_it_does_not_jump() {
    let coyote = Tuning::default().coyote_ticks;

    assert!(!jumps_after_leaving_the_ledge(coyote + 1));
}

/// Un dinoshark che cade veloce verso il terreno: la gravità ridotta in cima al salto non entra
/// in gioco, così il passo di atterraggio non dipende dal tasto di salto.
fn falling_towards_the_ground() -> Dinoshark {
    airborne(at(5.5, 6.0), at(0.0, -5.0))
}

/// Il passo, contato da 1, in cui il dinoshark che cade tocca terra.
fn landing_tick(level: &Level) -> usize {
    step_until(
        falling_towards_the_ground(),
        still(),
        level,
        |dinoshark, _| dinoshark.grounded,
    )
    .1
}

/// Preme il salto al passo `press_tick` (contato da 1) e lo tiene premuto fino a dopo l'atterraggio.
fn jumps_after_landing(press_tick: usize) -> bool {
    let level = level(FLAT);
    let intents = repeat(still(), press_tick - 1).chain(repeat(jump(), 60));

    let (_, events) = run(falling_towards_the_ground(), intents, &level);

    count(&events, Event::Jumped) == 1
}

#[test]
fn given_jump_pressed_just_before_landing_when_the_dinoshark_lands_then_it_jumps() {
    let level = level(FLAT);
    let landing = landing_tick(&level);
    let buffer = usize::try_from(Tuning::default().jump_buffer_ticks).unwrap();

    assert!(jumps_after_landing(landing));
    assert!(jumps_after_landing(landing + 1 - buffer));
}

#[test]
fn given_jump_pressed_too_early_before_landing_when_the_dinoshark_lands_then_it_does_not_jump() {
    let level = level(FLAT);
    let landing = landing_tick(&level);
    let buffer = usize::try_from(Tuning::default().jump_buffer_ticks).unwrap();

    assert!(!jumps_after_landing(landing - buffer));
}

#[test]
fn given_a_dinoshark_in_the_air_after_a_jump_when_jump_is_pressed_again_then_it_does_not_jump_twice()
 {
    let level = level(FLAT);
    let intents = repeat(jump(), 1)
        .chain(repeat(still(), 5))
        .chain(repeat(jump(), 1))
        .chain(repeat(still(), 120));

    let (_, events) = run(settled(&level), intents, &level);

    assert_eq!(count(&events, Event::Jumped), 1);
}

#[test]
fn given_a_dinoshark_near_the_top_of_a_jump_when_jump_is_held_then_gravity_is_reduced() {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let near_the_top = airborne(at(5.5, 10.0), at(0.0, 1.0));

    let (held, _) = run(near_the_top, repeat(jump(), 1), &level);
    let (released, _) = run(near_the_top, repeat(still(), 1), &level);

    assert_close(
        held.velocity.y,
        fx(1.0) - tuning.gravity * tuning.apex_gravity_multiplier.per_tick(),
    );
    assert_close(released.velocity.y, fx(1.0) - tuning.gravity.per_tick());
}

#[test]
fn given_a_dinoshark_moving_fast_when_jump_is_held_then_gravity_is_not_reduced() {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let threshold = tuning.apex_speed_threshold;
    let rising = airborne(at(5.5, 10.0), FixedVec2::new(fx(0.0), threshold));
    let falling = airborne(at(5.5, 10.0), FixedVec2::new(fx(0.0), -threshold));

    let (after_rising, _) = run(rising, repeat(jump(), 1), &level);
    let (after_falling, _) = run(falling, repeat(jump(), 1), &level);

    assert_close(
        after_rising.velocity.y,
        threshold - tuning.gravity.per_tick(),
    );
    assert_close(
        after_falling.velocity.y,
        -threshold - tuning.gravity.per_tick(),
    );
}

#[test]
fn given_a_dinoshark_falling_at_full_speed_when_a_step_runs_then_it_falls_no_faster() {
    let level = level(FLAT);
    let max = Tuning::default().max_fall_speed;

    let (at_max, _) = run(
        airborne(at(5.5, 20.0), FixedVec2::new(fx(0.0), -max)),
        repeat(still(), 1),
        &level,
    );
    let (almost, _) = run(
        airborne(at(5.5, 20.0), FixedVec2::new(fx(0.0), -max + fx(0.1))),
        repeat(still(), 1),
        &level,
    );

    assert_eq!(at_max.velocity.y, -max);
    assert_eq!(almost.velocity.y, -max);
}

#[test]
fn given_a_wall_on_the_right_when_running_into_it_then_the_dinoshark_stops_against_it() {
    let level = level("S...#\n#####");

    let (dinoshark, _) = run(settled(&level), repeat(right(), 120), &level);

    assert_close(dinoshark.position.x, fx(4.0) - fx(0.375));
    assert_eq!(dinoshark.velocity.x, fx(0.0));
}

#[test]
fn given_the_left_side_of_the_level_when_running_into_it_then_the_dinoshark_stops_against_it() {
    let level = level(FLAT);

    let (dinoshark, _) = run(
        settled(&level),
        repeat(Intent::new(Horizontal::Left, false), 120),
        &level,
    );

    assert_close(dinoshark.position.x, fx(0.375));
    assert_eq!(dinoshark.velocity.x, fx(0.0));
}

#[test]
fn given_a_low_ceiling_when_jumping_then_the_dinoshark_bumps_its_head_and_falls_back() {
    let level = level("####\n....\nS...\n####");
    let mut dinoshark = settled(&level);
    let mut highest = dinoshark.position.y;

    for intent in repeat(jump(), 60) {
        dinoshark = step(&dinoshark, intent, &level, &Tuning::default()).0;
        highest = highest.max(dinoshark.position.y);
    }

    assert_close(highest, fx(3.0) - fx(0.75));
    assert!(dinoshark.grounded);
}

#[test]
fn given_a_dinoshark_that_bumped_its_head_when_releasing_jump_then_its_speed_is_not_cut() {
    let level = level("####\n....\nS...\n####");
    let tuning = Tuning::default();
    let mut dinoshark = settled(&level);
    for intent in repeat(jump(), 60) {
        dinoshark = step(&dinoshark, intent, &level, &tuning).0;
        if !dinoshark.grounded && dinoshark.velocity.y == fx(0.0) {
            break;
        }
    }
    assert!(
        !dinoshark.grounded && dinoshark.velocity.y == fx(0.0),
        "testa non battuta"
    );

    let (after, _) = run(dinoshark, repeat(still(), 1), &level);

    assert_close(after.velocity.y, -tuning.gravity.per_tick());
}

#[test]
fn given_a_dinoshark_dropping_from_high_when_it_lands_then_landing_is_reported_once() {
    let level = level(FLAT);

    let (dinoshark, events) = run(
        airborne(at(5.5, 1.5), FixedVec2::ZERO),
        repeat(still(), 120),
        &level,
    );

    assert!(dinoshark.grounded);
    assert_eq!(count(&events, Event::Landed), 1);
}

#[test]
fn given_a_pit_when_the_dinoshark_falls_in_then_the_bubble_brings_it_back_to_the_last_safe_spot() {
    let level = level("S......\n###....");
    let mut dinoshark = settled(&level);
    let mut last_grounded = dinoshark.position;
    let mut fell = false;

    for _ in 0..600 {
        let (next, events) = step(&dinoshark, right(), &level, &Tuning::default());
        if events.contains(&Event::FellInPit) {
            fell = true;
            dinoshark = next;
            break;
        }
        if next.grounded {
            last_grounded = next.position;
        }
        dinoshark = next;
    }

    assert!(fell);
    assert_eq!(dinoshark.position, last_grounded);
    assert_eq!(dinoshark.velocity, FixedVec2::ZERO);
    assert!(dinoshark.grounded);
}

#[test]
fn given_a_rescued_dinoshark_when_jump_is_pressed_then_it_can_jump_right_away() {
    let level = level("S......\n###....");
    let (dinoshark, _) = step_until(settled(&level), right(), &level, |_, events| {
        events.contains(&Event::FellInPit)
    });

    let (_, events) = run(dinoshark, repeat(jump(), 1), &level);

    assert_eq!(events, vec![vec![Event::Jumped]]);
}

#[test]
fn given_a_bed_ahead_when_the_dinoshark_reaches_it_then_the_bed_is_reported() {
    let level = level("S..B\n####");

    let (_, events) = run(settled(&level), repeat(right(), 120), &level);

    assert!(count(&events, Event::ReachedBed) > 0);
}

#[test]
fn given_a_bed_far_away_when_the_dinoshark_stands_still_then_no_bed_is_reported() {
    let level = level("S..B\n####");

    let (_, events) = run(settled(&level), repeat(still(), 60), &level);

    assert_eq!(count(&events, Event::ReachedBed), 0);
}

#[test]
fn given_a_bed_next_to_the_start_when_the_dinoshark_stands_still_then_it_is_not_in_bed_yet() {
    let level = level("SB\n##");

    let (_, events) = run(settled(&level), repeat(still(), 30), &level);

    assert_eq!(count(&events, Event::ReachedBed), 0);
}

#[test]
fn given_a_bed_next_to_the_start_when_the_center_of_the_dinoshark_is_over_it_then_it_is_in_bed() {
    let level = level("SB\n##");

    let (dinoshark, tick) = step_until(settled(&level), right(), &level, |_, events| {
        events.contains(&Event::ReachedBed)
    });

    assert!(
        dinoshark.position.x >= fx(1.0),
        "a letto troppo presto: {}",
        dinoshark.position.x
    );
    assert!(tick < 30);
}

#[test]
fn given_a_one_tile_hole_against_a_wall_on_the_right_when_running_into_the_wall_then_the_dinoshark_falls_in()
 {
    let level = level("S..#\n##.#");

    let (dinoshark, _) = step_until(settled(&level), right(), &level, |_, events| {
        events.contains(&Event::FellInPit)
    });

    assert!(dinoshark.position.x < fx(2.5));
}

#[test]
fn given_a_one_tile_hole_against_a_wall_on_the_left_when_running_into_the_wall_then_the_dinoshark_falls_in()
 {
    let level = level("#..S\n#.##");

    let (dinoshark, _) = step_until(
        settled(&level),
        Intent::new(Horizontal::Left, false),
        &level,
        |_, events| events.contains(&Event::FellInPit),
    );

    assert!(dinoshark.position.x > fx(1.5));
}

#[test]
fn given_a_dinoshark_just_below_the_bottom_of_the_level_when_it_is_still_within_the_pit_depth_then_it_keeps_falling()
 {
    let level = level(FLAT);
    let depth = Tuning::default().pit_depth;
    let just_above_the_limit = Fixed::from_int(-depth) + Fixed::HALF;

    let (dinoshark, events) = run(
        airborne(
            FixedVec2::new(fx(5.5), just_above_the_limit),
            FixedVec2::ZERO,
        ),
        repeat(still(), 1),
        &level,
    );

    assert_eq!(events[0], [] as [Event; 0]);
    assert!(dinoshark.position.y < just_above_the_limit);
}

#[test]
fn given_a_bridge_over_a_pit_when_walking_across_then_the_dinoshark_stays_on_top_of_it() {
    let level = level("S.....\n#====#");

    let (dinoshark, events) = run(settled(&level), repeat(right(), 50), &level);

    assert!(dinoshark.position.x > fx(5.0), "{}", dinoshark.position.x);
    assert_eq!(dinoshark.position.y, fx(1.0));
    assert!(dinoshark.grounded);
    assert_eq!(count(&events, Event::FellInPit), 0);
}

#[test]
fn given_a_bridge_above_when_jumping_then_the_dinoshark_goes_through_it_and_lands_on_top() {
    let level = level(BRIDGE_ABOVE);

    let (dinoshark, events) = run(settled(&level), repeat(jump(), 90), &level);

    assert_eq!(dinoshark.position.y, fx(3.0));
    assert!(dinoshark.grounded);
    assert_eq!(count(&events, Event::Landed), 1);
}

#[test]
fn given_a_dinoshark_inside_a_bridge_when_falling_then_it_goes_through_to_the_ground() {
    let level = level(BRIDGE_ABOVE);

    let (dinoshark, _) = run(
        airborne(at(1.5, 2.5), FixedVec2::ZERO),
        repeat(still(), 60),
        &level,
    );

    assert_eq!(dinoshark.position.y, fx(1.0));
    assert!(dinoshark.grounded);
}

#[test]
fn given_a_bridge_at_body_height_when_walking_into_it_then_the_dinoshark_goes_through() {
    let level = level("S.=...\n######");

    let (dinoshark, _) = run(settled(&level), repeat(right(), 60), &level);

    assert!(dinoshark.position.x > fx(4.0), "{}", dinoshark.position.x);
}

/// Una piattaforma sopra la partenza, un po' spostata a destra.
const PLATFORM_ABOVE: &str = "\
......
..###.
......
.S....
######
";

#[test]
fn given_a_platform_above_when_jumping_into_it_then_the_tile_hit_by_the_head_is_reported_once() {
    let level = level(PLATFORM_ABOVE);
    let start = Dinoshark {
        position: at(2.4, 1.0),
        ..settled(&level)
    };

    let (_, events) = run(start, repeat(jump(), 40), &level);

    let bumps: Vec<Event> = events
        .iter()
        .flatten()
        .copied()
        .filter(|event| matches!(event, Event::Bumped(_)))
        .collect();
    assert_eq!(bumps, vec![Event::Bumped(IVec2::new(2, 3))]);
}

#[test]
fn given_the_head_under_two_tiles_when_bumping_then_the_closer_one_is_reported() {
    let level = level(PLATFORM_ABOVE);
    let start = Dinoshark {
        position: at(3.1, 1.0),
        ..settled(&level)
    };

    let (_, events) = run(start, repeat(jump(), 40), &level);

    assert_eq!(count(&events, Event::Bumped(IVec2::new(3, 3))), 1);
}

#[test]
fn given_a_dinoshark_landing_when_it_touches_the_floor_then_no_bump_is_reported() {
    let level = level(FLAT);

    let (_, events) = run(Dinoshark::new(level.start()), repeat(still(), 30), &level);

    assert!(
        events
            .iter()
            .flatten()
            .all(|event| !matches!(event, Event::Bumped(_)))
    );
}

#[test]
fn given_a_pushed_dinoshark_when_the_player_steers_then_it_flies_away_first_and_obeys_again_later()
{
    let level = level(FLAT);
    let tuning = Tuning::default();
    let mut dinoshark = Dinoshark {
        position: at(10.5, 1.0),
        ..settled(&level)
    };
    dinoshark.push(-1, &tuning);
    assert_eq!(
        dinoshark.velocity,
        FixedVec2::new(-tuning.push_speed, tuning.push_hop_speed)
    );
    assert!(dinoshark.shielded(&tuning));

    let control = usize::try_from(tuning.push_control_ticks).unwrap();
    let (flying, _) = run(dinoshark, repeat(right(), control), &level);
    assert_eq!(flying.velocity.x, -tuning.push_speed);

    let (obeying, _) = run(flying, repeat(right(), 30), &level);
    assert!(obeying.velocity.x > fx(0.0));
    assert!(obeying.shielded(&tuning));

    let grace = usize::try_from(tuning.push_grace_ticks).unwrap();
    let (recovered, _) = run(flying, repeat(still(), grace), &level);
    assert!(!recovered.shielded(&tuning));
    assert!(!Dinoshark::new(level.start()).shielded(&tuning));
}

#[test]
fn given_a_pushed_dinoshark_holding_jump_when_it_flies_away_then_its_hop_is_not_cut_and_it_does_not_jump()
 {
    let level = level(FLAT);
    let tuning = Tuning::default();
    let (mut held, _) = run(settled(&level), [jump()], &level);
    let (mut landed, _) = step_until(held, jump(), &level, |dinoshark, _| dinoshark.grounded);
    held = landed;
    held.push(1, &tuning);
    landed.push(1, &tuning);

    let (released, released_events) = run(held, [still()], &level);
    let (kept, _) = run(landed, [jump()], &level);

    assert_eq!(released.velocity.y, kept.velocity.y);
    assert_eq!(count(&released_events, Event::Jumped), 0);
}

#[test]
fn given_a_falling_dinoshark_when_it_bounces_then_it_goes_up_like_a_jump() {
    let tuning = Tuning::default();
    let mut dinoshark = airborne(at(3.0, 3.0), at(1.0, -5.0));

    dinoshark.bounce(tuning.bounce_speed);

    assert_eq!(
        dinoshark.velocity,
        FixedVec2::new(fx(1.0), tuning.bounce_speed)
    );
    assert!(!dinoshark.grounded);
}

#[test]
fn given_a_bed_ahead_when_the_dinoshark_gets_close_then_it_slows_down_to_go_to_bed() {
    let level = level("S...........B\n#############");
    let tuning = Tuning::default();

    let (far, _) = run(settled(&level), repeat(right(), 40), &level);
    let slow = tuning.bed_slow_distance.squared();
    assert_close(far.velocity.x, tuning.run_speed);
    assert!(level.bed().unwrap().distance_squared(far.position) >= slow);

    let (near, _) = run(far, repeat(right(), 60), &level);
    assert!(level.bed().unwrap().distance_squared(near.position) < slow);
    assert!(
        near.velocity.x <= tuning.bed_walk_speed,
        "{}",
        near.velocity.x
    );
}

#[test]
fn given_a_dinoshark_in_bed_when_it_stays_there_then_every_step_says_so() {
    let level = level("SB\n##");
    let (dinoshark, _) = step_until(settled(&level), right(), &level, |_, events| {
        events.contains(&Event::ReachedBed)
    });

    let (_, events) = run(dinoshark, repeat(still(), 3), &level);

    assert_eq!(count(&events, Event::ReachedBed), 3);
}

#[test]
fn given_the_bed_three_columns_away_but_near_enough_when_walking_then_the_dinoshark_slows_down() {
    let level = level("S...........B\n#############");
    let tuning = Tuning {
        bed_slow_distance: fx(2.6),
        ..Tuning::default()
    };
    let bed = level.bed().unwrap();
    let mut dinoshark = Dinoshark::new(FixedVec2::new(bed.x - fx(2.55), bed.y));
    dinoshark.velocity.x = tuning.run_speed;

    let (next, _) = step(&dinoshark, right(), &level, &tuning);

    assert!(next.velocity.x < tuning.run_speed);
}

#[test]
fn given_a_push_when_counting_the_ticks_then_control_and_shield_come_back_exactly_on_time() {
    let tuning = Tuning::default();
    let mut dinoshark = Dinoshark::new(FixedVec2::ZERO);
    for (ticks, out_of_control, shielded) in [
        (tuning.push_control_ticks - 1, true, true),
        (tuning.push_control_ticks, false, true),
        (tuning.push_grace_ticks - 1, false, true),
        (tuning.push_grace_ticks, false, false),
    ] {
        dinoshark.ticks_since_pushed = Some(ticks);
        assert_eq!(dinoshark.out_of_control(&tuning), out_of_control, "{ticks}");
        assert_eq!(dinoshark.shielded(&tuning), shielded, "{ticks}");
    }
}

#[test]
fn given_the_dinoshark_exactly_at_the_slow_distance_from_the_bed_when_running_then_it_keeps_its_speed()
 {
    let level = level("S...B\n#####");
    let tuning = Tuning::default();
    let bed = level.bed().unwrap();
    let mut dinoshark = settled(&level);
    dinoshark.position = bed - FixedVec2::new(tuning.bed_slow_distance, fx(0.0));
    dinoshark.velocity.x = tuning.run_speed;

    let (next, _) = step(&dinoshark, right(), &level, &tuning);

    assert_close(next.velocity.x, tuning.run_speed);
}

#[test]
fn given_two_tiles_above_when_the_head_hits_both_then_the_one_nearest_the_middle_is_bumped() {
    let level = level("......\n..##..\n......\nS.....\n######");
    let mut dinoshark = settled(&level);
    dinoshark.position.x = fx(2.9);

    let (_, events) = run(dinoshark, repeat(jump(), 40), &level);

    assert_eq!(count(&events, Event::Bumped(IVec2::new(2, 3))), 1);
    assert_eq!(count(&events, Event::Bumped(IVec2::new(3, 3))), 0);
}

#[test]
fn given_coordinates_when_finding_their_tile_then_it_rounds_down_like_floor() {
    let cases = [
        (fx(0.0), 0),
        (fx(0.75), 0),
        (fx(1.0), 1),
        (fx(2.5), 2),
        (fx(-0.25), -1),
        (fx(-1.0), -1),
        (fx(-1.5), -2),
        (Fixed::from_raw(i32::MIN), -32_768),
        (Fixed::from_raw(i32::MAX), 32_767),
    ];

    for (coordinate, tile) in cases {
        assert_eq!(tile_of(coordinate), tile, "casella di {coordinate}");
    }
}
