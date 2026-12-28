use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

use dinoshark_core::{Horizontal, Intent, Level};

use super::*;
use crate::day::{DayPlugin, DayStarted};

fn close(a: Color, b: Color) -> bool {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    (a.red - b.red).abs() < 1e-4
        && (a.green - b.green).abs() < 1e-4
        && (a.blue - b.blue).abs() < 1e-4
        && (a.alpha - b.alpha).abs() < 1e-4
}

#[test]
fn given_the_keyframes_when_reading_a_point_then_it_is_the_mix_of_the_two_around_it() {
    let keys = [(0.0, 0.0), (0.5, 10.0), (1.0, 30.0)];
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;

    assert!((keyframe(&keys, 0.0, mix) - 0.0).abs() < 1e-6);
    assert!((keyframe(&keys, 0.25, mix) - 5.0).abs() < 1e-6);
    assert!((keyframe(&keys, 0.5, mix) - 10.0).abs() < 1e-6);
    assert!((keyframe(&keys, 0.75, mix) - 20.0).abs() < 1e-6);
    assert!((keyframe(&keys, 1.0, mix) - 30.0).abs() < 1e-6);
}

#[test]
fn given_a_point_outside_the_day_when_reading_the_keyframes_then_it_stays_at_the_ends() {
    let keys = [(0.0, 0.0), (1.0, 30.0)];
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;

    assert!((keyframe(&keys, -1.0, mix) - 0.0).abs() < 1e-6);
    assert!((keyframe(&keys, 2.0, mix) - 30.0).abs() < 1e-6);
}

#[test]
fn given_two_colors_when_blending_them_then_the_ends_are_the_colors_themselves() {
    let red = Color::srgb(1.0, 0.0, 0.0);
    let blue = Color::srgb(0.0, 0.0, 1.0);

    assert!(close(blend(red, blue, 0.0), red));
    assert!(close(blend(red, blue, 1.0), blue));
    assert!(!close(blend(red, blue, 0.5), red));
}

#[test]
fn given_the_day_when_painting_the_sky_then_it_starts_pink_and_ends_in_a_warm_dusk() {
    let morning = sky(0.0, 0.0);
    let noon = sky(0.3, 0.0);
    let evening = sky(1.0, 0.0);

    let same = |a: SkyColors, b: SkyColors| {
        close(a.zenith, b.zenith) && close(a.middle, b.middle) && close(a.horizon, b.horizon)
    };
    assert!(same(morning, SKY[0].1));
    assert!(same(noon, SKY[1].1));
    assert!(same(evening, SKY[4].1));
    let horizon = evening.horizon.to_srgba();
    assert!(horizon.red > horizon.blue, "{horizon:?}");
}

#[test]
fn given_the_night_when_painting_the_sky_then_it_becomes_the_night_sky() {
    let night = sky(1.0, 1.0);

    assert!(close(night.zenith, NIGHT_SKY.zenith));
    assert!(close(night.middle, NIGHT_SKY.middle));
    assert!(close(night.horizon, NIGHT_SKY.horizon));
}

#[test]
fn given_the_sky_colors_when_reading_its_height_then_it_goes_from_zenith_to_horizon_and_stays_below()
 {
    let colors = sky(0.0, 0.0);

    assert!(close(sky_at(colors, 0.0, 0.5), colors.zenith));
    assert!(close(sky_at(colors, 0.3, 0.5), colors.middle));
    assert!(close(sky_at(colors, 0.5, 0.5), colors.horizon));
    assert!(close(sky_at(colors, 0.9, 0.5), colors.horizon));
}

#[test]
fn given_the_light_when_the_night_falls_then_it_becomes_the_night_light() {
    assert!(close(light(0.3, 0.0), LIGHT[1].1));
    assert!(close(light(1.0, 1.0), NIGHT_LIGHT));
}

#[test]
fn given_the_sun_when_the_day_goes_by_then_it_turns_red_on_the_horizon() {
    assert!(close(sun_color(0.0), SUN[0].1));
    assert!(close(sun_color(1.0), SUN[3].1));
}

#[test]
fn given_the_sun_when_the_day_goes_by_then_it_rises_and_sets_on_the_horizon_ahead() {
    let morning = sun_position(0.0);
    let high = sun_position(2.0 / 7.0);
    let evening = sun_position(1.0);

    assert!((morning.x + 4.0).abs() < 1e-5);
    assert!((evening.x - 5.0).abs() < 1e-5);
    assert!(morning.y > HORIZON_Y);
    assert!((high.y - (HORIZON_Y + SUN_ARC)).abs() < 1e-4);
    assert!((evening.y - HORIZON_Y).abs() < 1e-4);
}

#[test]
fn given_the_sun_on_the_sea_when_the_day_goes_by_then_the_glitter_grows_after_noon_and_the_night_hides_it()
 {
    assert!(sun_glitter(0.4, 0.0).abs() < f32::EPSILON);
    assert!((sun_glitter(0.75, 0.0) - 0.5).abs() < 1e-6);
    assert!((sun_glitter(1.0, 0.0) - 1.0).abs() < 1e-6);
    assert!((sun_glitter(1.0, 0.5) - 0.5).abs() < 1e-6);
}

#[test]
fn given_the_night_when_measuring_the_darkness_then_it_grows_to_half_night_and_then_stays() {
    assert!(darkness(0).abs() < f32::EPSILON);
    assert!((darkness(NIGHT_TICKS / 4) - 0.5).abs() < 1e-6);
    assert!((darkness(NIGHT_TICKS / 2) - 1.0).abs() < 1e-6);
    assert!((darkness(NIGHT_TICKS) - 1.0).abs() < 1e-6);
}

#[test]
fn given_the_light_behind_the_day_when_time_goes_by_then_it_catches_up_smoothly() {
    let daylight = Daylight::default();

    let still = daylight.follow(0.5, 0.2, 0.0);
    let later = daylight.follow(0.5, 0.2, 0.5);
    let much_later = daylight.follow(0.5, 0.2, 100.0);

    assert!(still.progress.abs() < f32::EPSILON);
    assert!((still.darkness - 0.2).abs() < f32::EPSILON);
    let expected = 0.5 * (1.0 - (-1.0_f32).exp());
    assert!((later.progress - expected).abs() < 1e-6);
    assert!((much_later.progress - 0.5).abs() < 1e-6);
}

#[test]
fn given_a_new_morning_when_the_light_follows_then_it_jumps_back_at_once() {
    let evening = Daylight {
        progress: 1.0,
        darkness: 1.0,
    };

    let morning = evening.follow(0.0, 0.0, 0.016);

    assert_eq!(morning, Daylight::default());
}

#[test]
fn given_a_day_under_way_when_frames_go_by_then_the_light_follows_it() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, DaylightPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    app.update();
    assert_eq!(*app.world().resource::<Daylight>(), Daylight::default());

    let level = Level::from_ascii("S...B\n#####").unwrap();
    let mut day = Day::new(level);
    for _ in 0..30 {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    let progress = day.simulation.day_progress().to_f32();
    app.insert_resource(day);
    app.world_mut().write_message(DayStarted);
    for _ in 0..3 {
        app.update();
    }

    let daylight = *app.world().resource::<Daylight>();
    assert!(
        daylight.progress > 0.0 && daylight.progress < progress,
        "{daylight:?}"
    );
    assert!(daylight.darkness.abs() < f32::EPSILON);
}

#[test]
fn given_three_colors_when_making_a_sky_then_they_go_from_the_top_to_the_horizon() {
    let colors = sky_colors(Color::BLACK, Color::WHITE, Color::NONE);

    assert_eq!(colors.zenith, Color::BLACK);
    assert_eq!(colors.middle, Color::WHITE);
    assert_eq!(colors.horizon, Color::NONE);
}
