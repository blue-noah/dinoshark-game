#![allow(clippy::float_cmp)]

use dinoshark_core::{Horizontal, Intent, Level};

use super::*;
use crate::day::DayStarted;
use crate::view::ViewPlugin;

/// Due buche: una di una casella, e una di due con la sponda destra più bassa.
const LEVEL: &str = "\
..........
S.........
###.##....
###.##..##
";

fn level() -> Level {
    Level::from_ascii(LEVEL).unwrap()
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ViewPlugin, WaterPlugin))
        .init_resource::<Art>()
        .init_resource::<crate::day::Journey>()
        .add_message::<DayStarted>()
        .insert_resource(Day::new(level()));
    app.world_mut()
        .spawn((Window::default(), bevy::window::PrimaryWindow));
    app.world_mut().write_message(DayStarted);
    app.update();
    app
}

fn count<T: Component>(app: &mut App) -> usize {
    app.world_mut().query::<&T>().iter(app.world()).count()
}

#[test]
fn given_a_pit_when_looking_for_the_surface_then_it_is_just_below_the_lower_shore() {
    let pits = level().pits();

    assert_eq!(pits.len(), 2);
    assert_eq!(surface(pits[0]), 2.0 - BELOW_SHORE);
    assert_eq!(surface(pits[1]), 1.0 - BELOW_SHORE);
}

#[test]
fn given_someone_over_a_pit_when_their_feet_go_under_the_surface_then_they_are_in_that_pit() {
    let pits = level().pits();

    assert_eq!(under(pits.clone(), Vec2::new(3.5, 1.8)), None);
    assert_eq!(under(pits.clone(), Vec2::new(3.5, 1.5)), Some(pits[0]));
    assert_eq!(under(pits.clone(), Vec2::new(3.5, -3.0)), Some(pits[0]));
    assert_eq!(under(pits.clone(), Vec2::new(2.5, 0.5)), None);
    assert_eq!(under(pits.clone(), Vec2::new(7.9, 0.5)), Some(pits[1]));
}

#[test]
fn given_time_going_by_when_a_wave_rolls_then_it_never_leaves_its_tile() {
    for speed in [-0.22, 0.35] {
        let wave = Wave { from: 4.0, speed };
        for step in 0..200_u8 {
            let at = roll(wave, f32::from(step) * 0.13);
            assert!((4.0..=5.0).contains(&at), "{at}");
        }
    }
}

#[test]
fn given_time_going_by_when_a_ray_sways_then_it_is_always_seen_and_stays_near_its_place() {
    let ray = Ray {
        at: 2.0,
        phase: 0.3,
    };
    for step in 0..200_u8 {
        let (strong, at) = beam(ray, f32::from(step) * 0.1);
        assert!((0.19..=1.0).contains(&strong), "{strong}");
        assert!((1.87..=2.13).contains(&at), "{at}");
    }
}

#[test]
fn given_the_places_when_tinting_the_water_then_each_has_its_own_colour() {
    let [beach, forest, snow] = Place::ALL.map(tint);

    assert_eq!(beach, LinearRgba::WHITE);
    assert!(forest.green > forest.blue && forest != snow && snow != beach);
}

#[test]
fn given_a_day_starting_when_its_scenery_is_drawn_then_every_pit_is_full_of_water() {
    let mut app = app();

    assert_eq!(count::<Veil>(&mut app), 2);
    // Ogni buca ha due file di onde, con un tratto in più.
    assert_eq!(count::<Wave>(&mut app), 2 * (2 + 3));
    assert_eq!(count::<Ray>(&mut app), 3);
    assert_eq!(count::<Glint>(&mut app), 3 * GLINTS);
}

#[test]
fn given_another_day_when_its_scenery_is_drawn_then_the_old_water_is_gone() {
    let mut app = app();

    app.insert_resource(Day::new(Level::from_ascii("S..\n#.#").unwrap()));
    app.world_mut().write_message(DayStarted);
    app.update();

    assert_eq!(count::<Veil>(&mut app), 1);
}

#[test]
fn given_the_water_when_the_place_changes_then_it_takes_its_colour() {
    let mut app = app();
    let colour = |app: &mut App| {
        app.world_mut()
            .query_filtered::<&Sprite, With<Veil>>()
            .iter(app.world())
            .next()
            .unwrap()
            .color
    };
    let beach = colour(&mut app);

    app.insert_resource(Place::Forest);
    app.update();

    assert_ne!(colour(&mut app), beach);
}

fn dive(app: &mut App, until: impl Fn(Vec2) -> bool) {
    for _ in 0..240 {
        let mut day = app.world_mut().resource_mut::<Day>();
        day.simulation.step(Intent {
            horizontal: Horizontal::Right,
            jump: false,
        });
        let feet = day.simulation.dinoshark().position.to_vec2();
        app.world_mut().run_schedule(FixedPostUpdate);
        if until(feet) {
            return;
        }
    }
    panic!("non è arrivato dove doveva");
}

fn depth(app: &mut App) -> f32 {
    app.world_mut()
        .query_filtered::<&Transform, With<DinosharkSprite>>()
        .single(app.world())
        .unwrap()
        .translation
        .z
}

fn seen<T: Component>(app: &mut App) -> Vec<Visibility> {
    app.world_mut()
        .query_filtered::<&Visibility, With<T>>()
        .iter(app.world())
        .copied()
        .collect()
}

#[test]
fn given_a_fall_when_the_dinoshark_enters_the_water_then_it_splashes_once_and_goes_under_the_veil()
{
    let mut app = app();
    assert_eq!(seen::<Veil>(&mut app), [Visibility::Hidden; 2]);

    dive(&mut app, |feet| feet.y < 1.5);
    app.update();

    assert_eq!(count::<Drop>(&mut app), SPLASH.len());
    assert!(app.world().resource::<Wet>().0);
    assert!(seen::<Veil>(&mut app).contains(&Visibility::Inherited));
    assert_eq!(seen::<DinosharkBody>(&mut app), [Visibility::Inherited]);

    dive(&mut app, |feet| feet.y < 0.5);
    app.update();

    assert!(count::<Drop>(&mut app) <= SPLASH.len());
    assert_eq!(seen::<DinosharkBody>(&mut app), [Visibility::Hidden]);
    assert_eq!(depth(&mut app), DIVING_Z);
}

#[test]
fn given_the_dinoshark_under_water_when_it_is_back_on_shore_then_it_is_seen_again() {
    let mut app = app();
    dive(&mut app, |feet| feet.y < 0.0);

    dive(&mut app, |feet| feet.y >= 2.0);
    app.update();

    assert!(!app.world().resource::<Wet>().0);
    assert_eq!(seen::<DinosharkBody>(&mut app), [Visibility::Inherited]);
    assert_eq!(depth(&mut app), DINOSHARK_Z);
}

#[test]
fn given_two_drops_when_time_goes_by_then_one_stops_on_the_water_and_the_other_dries_up() {
    let mut app = app();
    let drop = (Vec2::ZERO, Vec2::new(1.0, 1.0));
    let mut commands = app.world_mut().commands();
    spawn_drops(&mut commands, -0.1, [drop].into_iter());
    spawn_drops(&mut commands, -100.0, [drop].into_iter());
    app.update();
    assert_eq!(count::<Drop>(&mut app), 2);

    for _ in 0..DROP_TICKS - 1 {
        app.world_mut().run_schedule(FixedPostUpdate);
    }
    let (_, place) = app
        .world_mut()
        .query::<(&Drop, &Transform)>()
        .single(app.world())
        .unwrap();
    assert!(place.translation.x > 0.5 && place.translation.y < -0.1);
    app.world_mut().run_schedule(FixedPostUpdate);

    assert_eq!(count::<Drop>(&mut app), 0);
}

#[test]
fn given_no_day_when_the_game_goes_on_then_nothing_gets_wet() {
    let mut app = app();
    app.world_mut().remove_resource::<Day>();

    app.world_mut().run_schedule(FixedPostUpdate);
    app.update();

    assert!(!app.world().resource::<Wet>().0);
}
