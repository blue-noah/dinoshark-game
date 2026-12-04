// Le posizioni e le fasi sono calcolate allo stesso modo: i confronti esatti tra float sono voluti.
#![allow(clippy::float_cmp)]

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;

#[test]
fn given_the_sparkles_of_a_bridge_when_placing_them_then_they_stay_on_the_stripes() {
    for column in 0..80 {
        for index in 0..SPARKLES_PER_TILE {
            let spot = sparkle_spot(column, index);
            assert!((-0.45..=0.45).contains(&spot.x), "{column} {index}: {spot}");
            assert!((0.02..=0.42).contains(&spot.y), "{column} {index}: {spot}");
        }
    }
}

#[test]
fn given_two_sparkles_when_placing_them_then_they_are_scattered_and_always_the_same() {
    assert_ne!(sparkle_spot(3, 0), sparkle_spot(3, 1));
    assert_ne!(sparkle_spot(3, 0), sparkle_spot(4, 0));
    assert_eq!(sparkle_spot(3, 0), sparkle_spot(3, 0));
    assert_ne!(sparkle_phase(3, 0), sparkle_phase(3, 1));
    assert_ne!(sparkle_phase(3, 0), sparkle_phase(4, 0));
    for column in 0..80 {
        assert!((0.0..1.0).contains(&sparkle_phase(column, 1)));
    }
}

#[test]
fn given_time_going_by_when_a_sparkle_shines_then_it_flashes_briefly_once_a_turn() {
    assert!(glint(0.0, 0.0).abs() < 1e-6);
    assert!((glint(0.28, 0.0) - 1.0).abs() < 1e-4);
    assert!(glint(0.14, 0.0) > 0.4 && glint(0.14, 0.0) < 0.6);
    assert!(glint(0.7, 0.0).abs() < 1e-6);
    assert!(glint(1.0, 0.0).abs() < 1e-6);
    assert!((glint(1.68, 0.0) - 1.0).abs() < 1e-4);
    assert!((glint(0.0, 0.2) - 1.0).abs() < 1e-4);
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BridgePlugin))
        .init_resource::<Art>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            70,
        )));
    app
}

fn sparkles(app: &mut App) -> Vec<(BridgeSparkle, Color, Vec3, Vec3)> {
    app.world_mut()
        .query::<(&BridgeSparkle, &Sprite, &Transform)>()
        .iter(app.world())
        .map(|(sparkle, sprite, transform)| {
            (
                *sparkle,
                sprite.color,
                transform.translation,
                transform.scale,
            )
        })
        .collect()
}

#[test]
fn given_a_bridge_tile_when_it_is_drawn_then_it_gets_its_sparkles_on_top() {
    let mut app = app();
    let tile = app.world_mut().spawn(BridgeTile { column: 5 }).id();

    app.update();

    let children = app.world().get::<Children>(tile).unwrap();
    assert_eq!(children.len(), SPARKLES_PER_TILE);
    let mut drawn = sparkles(&mut app);
    drawn.sort_by(|a, b| a.0.phase.total_cmp(&b.0.phase));
    let mut expected: Vec<(f32, Vec3)> = (0..SPARKLES_PER_TILE)
        .map(|index| (sparkle_phase(5, index), sparkle_spot(5, index).extend(0.1)))
        .collect();
    expected.sort_by(|a, b| a.0.total_cmp(&b.0));
    for ((sparkle, _, translation, _), (phase, spot)) in drawn.iter().zip(&expected) {
        assert_eq!(sparkle.phase, *phase);
        assert_eq!(*translation, *spot);
    }

    app.update();

    assert_eq!(sparkles(&mut app).len(), SPARKLES_PER_TILE);
}

#[test]
fn given_time_going_by_when_sparkles_twinkle_then_they_grow_with_their_shine() {
    let mut app = app();
    app.world_mut().spawn(BridgeTile { column: 2 });
    let mut seen_bright = false;

    for _ in 0..30 {
        app.update();
        let now = app.world().resource::<Time>().elapsed_secs();
        for (sparkle, color, _, scale) in sparkles(&mut app) {
            let shine = glint(now, sparkle.phase);
            assert!((color.alpha() - shine).abs() < 1e-5);
            assert!((scale.x - (0.3 + 0.7 * shine)).abs() < 1e-5);
            seen_bright |= shine > 0.5;
        }
    }

    assert!(seen_bright);
}
