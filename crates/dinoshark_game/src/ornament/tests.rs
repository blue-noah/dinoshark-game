use std::marker::PhantomData;
use std::path::Path;

use bevy::asset::uuid::Uuid;

use super::*;
use crate::parallax::ParallaxPlugin;
use crate::place::Place;

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

fn decorated(place: Place, daylight: Daylight) -> Vec<(Attached, Transform, Sprite)> {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ParallaxPlugin, OrnamentPlugin))
        .insert_resource(Art {
            ornaments: vec![vec![], vec![handle(1), handle(2)], vec![handle(3)]],
            ..Art::default()
        })
        .insert_resource(place)
        .insert_resource(daylight);
    app.world_mut().spawn((Camera2d, Transform::default()));
    app.update();
    app.update();
    app.world_mut()
        .query::<(&Attached, &Transform, &Sprite)>()
        .iter(app.world())
        .map(|(attached, transform, sprite)| (*attached, *transform, sprite.clone()))
        .collect()
}

const NOON: Daylight = Daylight {
    progress: 0.5,
    darkness: 0.0,
};
const NIGHT: Daylight = Daylight {
    progress: 1.0,
    darkness: 1.0,
};

#[test]
fn given_the_forest_when_it_appears_then_every_copy_has_the_mill_turning_and_the_window_off_by_day()
{
    let ornaments = decorated(Place::Forest, NOON);

    let of = |layer: usize| {
        ornaments
            .iter()
            .filter(|(attached, ..)| attached.ornament.layer == layer)
            .collect::<Vec<_>>()
    };
    let (mills, windows) = (of(3), of(4));
    assert_eq!((mills.len(), windows.len()), (3, 3));
    for (attached, transform, sprite) in mills {
        assert_eq!(sprite.image, handle(1));
        assert_eq!(sprite.color, layer_tint(attached.backdrop.spec(), 0.5, 0.0));
        assert_eq!(
            transform.translation,
            Vec3::new((1310.0 - 1024.0) / 64.0, (448.0 - 50.0) / 64.0, 0.1)
        );
        assert_ne!(transform.rotation, Quat::IDENTITY);
    }
    for (_, transform, sprite) in windows {
        assert_eq!(sprite.image, handle(2));
        assert_eq!(sprite.color, Color::WHITE.with_alpha(0.0));
        assert_eq!(transform.rotation, Quat::IDENTITY);
    }
}

#[test]
fn given_the_night_on_the_snow_when_looking_at_the_cabin_then_its_window_is_lit() {
    let ornaments = decorated(Place::Snow, NIGHT);

    assert_eq!(ornaments.len(), 3);
    assert!(ornaments.iter().all(|(_, _, sprite)| {
        sprite.image == handle(3) && sprite.color == Color::WHITE.with_alpha(1.0)
    }));
}

#[test]
fn given_the_day_going_by_when_the_sun_sets_then_the_window_lights_up_and_stays_lit() {
    let off = window_light(0.5, 0.0);
    let dusk = window_light(0.75, 0.0);
    assert!(off.abs() < f32::EPSILON);
    assert!(dusk > 0.0 && dusk < 1.0);
    for darkness in [0.0, 0.5, 1.0] {
        assert!((window_light(1.0, darkness) - 1.0).abs() < f32::EPSILON);
    }
}

#[test]
fn given_every_ornament_when_reading_its_drawing_then_the_size_matches_and_it_is_centered() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    for ornament in Place::ALL.into_iter().flat_map(Place::ornaments) {
        let svg = std::fs::read_to_string(assets.join(ornament.path)).unwrap();
        let size = ornament.size * UNITS_PER_TILE;
        let view_box = format!(
            "viewBox=\"{} {} {} {}\"",
            -size.x / 2.0,
            -size.y / 2.0,
            size.x,
            size.y
        );
        assert!(svg.contains(&view_box), "{}: {view_box}", ornament.path);
    }
}
