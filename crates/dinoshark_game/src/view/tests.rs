use bevy::window::PrimaryWindow;
use dinoshark_core::Intent;

use super::*;
use crate::day::DayPlugin;

const LEVEL: &str = ".....B\nS.....\n######";

fn level(text: &str) -> Level {
    Level::from_ascii(text).unwrap()
}

#[test]
fn given_a_level_when_listing_its_tiles_then_only_ground_and_bed_are_drawn_at_their_centers() {
    let tiles = tiles(&level("S.B\n#.#"));

    assert_eq!(
        tiles,
        vec![
            (Vec2::new(0.5, 0.5), GROUND),
            (Vec2::new(2.5, 0.5), GROUND),
            (Vec2::new(2.5, 1.5), BED),
        ]
    );
}

#[test]
fn given_a_dinoshark_in_the_middle_of_a_wide_level_when_aiming_the_camera_then_it_is_centered_on_it()
 {
    let target = camera_target(
        Vec2::new(30.0, 6.0),
        Vec2::new(72.0, 20.0),
        Vec2::new(16.0, 10.0),
    );

    assert_eq!(target, Vec2::new(30.0, 6.0));
}

#[test]
fn given_a_dinoshark_near_the_edges_when_aiming_the_camera_then_it_never_shows_beyond_the_level() {
    let level_size = Vec2::new(72.0, 20.0);
    let view = Vec2::new(16.0, 10.0);

    assert_eq!(
        camera_target(Vec2::new(1.0, 1.0), level_size, view),
        Vec2::new(8.0, 5.0)
    );
    assert_eq!(
        camera_target(Vec2::new(71.0, 19.0), level_size, view),
        Vec2::new(64.0, 15.0)
    );
}

#[test]
fn given_a_level_smaller_than_the_view_when_aiming_the_camera_then_it_stays_on_the_center_of_the_level()
 {
    let target = camera_target(
        Vec2::new(1.0, 1.0),
        Vec2::new(6.0, 3.0),
        Vec2::new(16.0, 10.0),
    );

    assert_eq!(target, Vec2::new(3.0, 1.5));
}

#[test]
fn given_the_night_when_painting_the_sky_then_it_darkens_in_the_first_half_and_then_stays_dark() {
    assert_eq!(sky_color(0), DAY_SKY);
    assert_eq!(sky_color(NIGHT_TICKS / 2), NIGHT_SKY);
    assert_eq!(sky_color(NIGHT_TICKS), NIGHT_SKY);
    assert_ne!(sky_color(NIGHT_TICKS / 4), DAY_SKY);
}

fn app_without_day() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, ViewPlugin));
    app.world_mut().spawn((
        Window {
            resolution: (1600, 1000).into(),
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

fn app() -> App {
    let mut app = app_without_day();
    app.insert_resource(Day::new(level(LEVEL)));
    app.world_mut().write_message(DayStarted);
    app.update();
    app
}

fn scenery(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<(), With<DayScenery>>()
        .iter(app.world())
        .count()
}

fn dinoshark_translation(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&Transform, With<DinosharkSprite>>()
        .single(app.world())
        .unwrap()
        .translation
}

fn camera_translation(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(app.world())
        .unwrap()
        .translation
}

#[test]
fn given_a_new_day_when_the_scenery_is_built_then_every_tile_and_the_dinoshark_are_drawn() {
    let mut app = app();

    assert_eq!(scenery(&mut app), 7 + 1);
    assert_eq!(dinoshark_translation(&mut app), Vec3::new(0.5, 1.0, 1.0));
}

#[test]
fn given_another_day_when_the_scenery_is_rebuilt_then_the_old_one_is_gone() {
    let mut app = app();

    app.world_mut().write_message(DayStarted);
    app.update();

    assert_eq!(scenery(&mut app), 7 + 1);
}

#[test]
fn given_a_dinoshark_that_moved_when_a_frame_is_drawn_then_the_sprite_and_the_camera_follow_it() {
    let mut app = app();
    let mut day = app.world_mut().resource_mut::<Day>();
    for _ in 0..30 {
        day.previous_position = day.simulation.dinoshark().position;
        day.simulation
            .step(Intent::new(dinoshark_core::Horizontal::Right, false));
    }
    let moved_to = day.simulation.dinoshark().position;

    app.update();

    let drawn = dinoshark_translation(&mut app).truncate();
    assert!(
        (drawn - moved_to).length() < 0.2,
        "{drawn} invece di {moved_to}"
    );
    // Il livello è più piccolo della vista: la telecamera resta al centro del livello.
    assert_eq!(camera_translation(&mut app).truncate(), Vec2::new(3.0, 1.5));
}

#[test]
fn given_a_dinoshark_asleep_when_a_frame_is_drawn_then_the_sky_gets_darker() {
    let mut app = app();
    app.world_mut().resource_mut::<Day>().night_ticks = NIGHT_TICKS / 2;

    app.update();

    assert_eq!(app.world().resource::<ClearColor>().0, NIGHT_SKY);
}

#[test]
fn given_a_day_announced_before_it_exists_when_frames_go_by_then_the_scenery_is_built_once_it_does()
{
    let mut app = app_without_day();
    app.world_mut().write_message(DayStarted);

    app.update();
    assert_eq!(scenery(&mut app), 0);
    app.insert_resource(Day::new(level(LEVEL)));
    app.update();

    assert_eq!(scenery(&mut app), 7 + 1);
}
