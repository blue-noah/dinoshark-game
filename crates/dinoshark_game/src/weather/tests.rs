use bevy::asset::uuid::Uuid;
use std::marker::PhantomData;

use super::*;
use crate::svg_asset::rasterize;

#[test]
fn given_any_seed_when_scattering_it_then_the_number_is_between_zero_and_one_and_always_the_same() {
    for step in 0..500 {
        #[allow(clippy::cast_precision_loss)]
        let seed = step as f32 * 0.37;
        let value = scatter(seed);
        assert!((0.0..1.0).contains(&value), "{seed}: {value}");
        assert!((scatter(seed) - value).abs() < f32::EPSILON);
    }
    assert!((scatter(1.0) - scatter(2.0)).abs() > 1e-3);
}

#[test]
fn given_time_going_by_when_a_flake_falls_then_it_goes_down_sways_and_stays_in_the_view() {
    for weather in [Weather::Leaves, Weather::Snow] {
        for index in 0..weather.count() {
            let mut previous = flake_at(weather, index, 0.0).0;
            for step in 1..200 {
                #[allow(clippy::cast_precision_loss)]
                let seconds = step as f32 * 0.1;
                let (at, _) = flake_at(weather, index, seconds);
                assert!(
                    at.x.abs() <= MAX_VIEW_WIDTH / 2.0,
                    "{weather:?} {index}: {at}"
                );
                assert!(at.y.abs() <= FALL_HEIGHT / 2.0, "{weather:?} {index}: {at}");
                // Scende, a meno che non sia appena rientrato dall'alto.
                assert!(at.y < previous.y || at.y > FALL_HEIGHT / 2.0 - 1.0);
                previous = at;
            }
        }
    }
}

#[test]
fn given_the_two_weathers_when_comparing_them_then_snow_is_thick_and_small_and_leaves_spin_more() {
    let (_, leaf_sway, leaf_spin) = Weather::Leaves.motion();
    let (_, snow_sway, snow_spin) = Weather::Snow.motion();

    assert!(Weather::Snow.count() > Weather::Leaves.count());
    assert!(Weather::Snow.size() < Weather::Leaves.size());
    assert!(leaf_sway > snow_sway && leaf_spin > snow_spin);
    let (_, turned) = flake_at(Weather::Leaves, 3, 1.0);
    let (_, later) = flake_at(Weather::Leaves, 3, 2.0);
    assert!((later - turned).abs() > 0.1);
}

#[test]
fn given_the_snowflake_when_it_is_drawn_then_it_is_all_white() {
    let svg = include_bytes!("../../../../assets/art/snowflake.svg");
    let image = rasterize(svg, 2.0).unwrap();

    let data = image.data.unwrap();
    let mut seen = data.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] > 40);
    assert!(seen.clone().count() > 100);
    assert!(seen.all(|pixel| pixel[..3].iter().all(|&channel| channel > 240)));
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

fn sky(place: Place) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, WeatherPlugin))
        .insert_resource(Art {
            leaf: handle(1),
            snowflake: handle(2),
            ..Art::default()
        })
        .insert_resource(place)
        .insert_resource(Daylight {
            progress: 0.7,
            darkness: 0.4,
        });
    let camera = app.world_mut().spawn((Camera2d, Transform::default())).id();
    app.update();
    (app, camera)
}

fn flakes(app: &mut App) -> Vec<(Flake, Sprite, Transform, Entity)> {
    app.world_mut()
        .query::<(&Flake, &Sprite, &Transform, &ChildOf)>()
        .iter(app.world())
        .map(|(flake, sprite, transform, parent)| {
            (*flake, sprite.clone(), *transform, parent.parent())
        })
        .collect()
}

#[test]
fn given_the_snowy_mountain_when_the_day_starts_then_snowflakes_fall_in_front_of_the_camera() {
    let (mut app, camera) = sky(Place::Snow);

    let seconds = app.world().resource::<Time>().elapsed_secs();
    let flakes = flakes(&mut app);
    assert_eq!(flakes.len(), Weather::Snow.count());
    for (flake, sprite, transform, parent) in flakes {
        assert_eq!(flake.weather, Weather::Snow);
        assert_eq!(parent, camera);
        assert_eq!(sprite.image, handle(2));
        assert_eq!(sprite.color, light(0.7, 0.4));
        let size = sprite.custom_size.unwrap().x;
        assert!(size >= Weather::Snow.size() * 0.6 && size <= Weather::Snow.size() * 1.2);
        let (at, turn) = flake_at(Weather::Snow, flake.index, seconds);
        assert_eq!(transform.translation, at.extend(WEATHER_Z));
        assert!(
            transform
                .rotation
                .abs_diff_eq(Quat::from_rotation_z(turn), 1e-6)
        );
    }
}

#[test]
fn given_a_new_place_when_the_day_moves_there_then_the_weather_changes_with_it() {
    let (mut app, _) = sky(Place::Forest);
    assert!(flakes(&mut app).iter().all(|(flake, sprite, ..)| {
        flake.weather == Weather::Leaves && sprite.image == handle(1)
    }));

    *app.world_mut().resource_mut::<Place>() = Place::Beach;
    app.update();

    assert_eq!(
        flakes(&mut app),
        [] as [(Flake, Sprite, Transform, Entity); 0]
    );
}

#[test]
fn given_no_daylight_yet_when_a_frame_is_drawn_then_the_flakes_keep_their_color() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, WeatherPlugin))
        .init_resource::<Art>()
        .insert_resource(Place::Snow);
    app.world_mut().spawn((Camera2d, Transform::default()));

    app.update();

    assert!(
        flakes(&mut app)
            .iter()
            .all(|(_, sprite, ..)| sprite.color == Color::WHITE)
    );
}
