use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use bevy::window::WindowResolution;

use super::*;
use crate::view::spawn_camera;

fn corner() -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(7), PhantomData)
}

const WIDE: Vec2 = Vec2::new(800.0, 400.0);

#[test]
fn given_windows_of_any_size_when_measuring_the_frame_then_it_is_a_thin_share_of_the_short_side() {
    assert!((margin(WIDE) - 10.0).abs() < f32::EPSILON);
    assert!((margin(Vec2::new(100.0, 100.0)) - MIN_MARGIN).abs() < f32::EPSILON);
    assert!((margin(Vec2::new(4000.0, 3000.0)) - MAX_MARGIN).abs() < f32::EPSILON);
}

#[test]
fn given_the_frame_when_placing_its_sides_then_they_cover_the_edges_of_the_window() {
    let thickness = margin(WIDE);
    assert_eq!(
        placement(Piece::Top, WIDE),
        (
            Vec2::new(0.0, 200.0 - thickness / 2.0),
            Vec2::new(800.0, thickness)
        )
    );
    assert_eq!(
        placement(Piece::Bottom, WIDE),
        (
            Vec2::new(0.0, thickness / 2.0 - 200.0),
            Vec2::new(800.0, thickness)
        )
    );
    assert_eq!(
        placement(Piece::Left, WIDE),
        (
            Vec2::new(thickness / 2.0 - 400.0, 0.0),
            Vec2::new(thickness, 400.0)
        )
    );
    assert_eq!(
        placement(Piece::Right, WIDE),
        (
            Vec2::new(400.0 - thickness / 2.0, 0.0),
            Vec2::new(thickness, 400.0)
        )
    );
}

#[test]
fn given_the_frame_when_placing_its_corners_then_they_round_the_inside_of_each_corner() {
    let thickness = margin(WIDE);
    let radius = thickness * RADIUS_SHARE;
    let inner = Vec2::new(400.0, 200.0) - Vec2::splat(thickness);
    for (piece, sign) in [
        (Piece::TopLeft, Vec2::new(-1.0, 1.0)),
        (Piece::TopRight, Vec2::new(1.0, 1.0)),
        (Piece::BottomLeft, Vec2::new(-1.0, -1.0)),
        (Piece::BottomRight, Vec2::new(1.0, -1.0)),
    ] {
        let (center, size) = placement(piece, WIDE);
        assert_eq!(size, Vec2::splat(radius));
        assert!((center - sign * (inner - Vec2::splat(radius / 2.0))).length() < 1e-4);
        assert!(piece.is_corner());
        assert_eq!(piece.flips(), (sign.x > 0.0, sign.y < 0.0));
    }
    assert!(!Piece::Top.is_corner() && !Piece::Right.is_corner());
}

#[test]
fn given_the_game_starting_when_frames_go_by_then_the_frame_hugs_the_window_in_front_of_the_camera()
{
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, FramePlugin))
        .insert_resource(Art {
            frame_corner: corner(),
            ..Art::default()
        })
        .add_systems(Startup, spawn_camera);
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(800, 400),
            ..default()
        },
        PrimaryWindow,
    ));

    app.update();

    let tiles_per_point = VIEW_HEIGHT / 400.0;
    let pieces: Vec<(Piece, Sprite, Transform)> = app
        .world_mut()
        .query::<(&Piece, &Sprite, &Transform, &ChildOf)>()
        .iter(app.world())
        .map(|(piece, sprite, transform, _)| (*piece, sprite.clone(), *transform))
        .collect();
    assert_eq!(pieces.len(), Piece::ALL.len());
    for (piece, sprite, transform) in pieces {
        let (center, size) = placement(piece, WIDE);
        assert_eq!(
            transform.translation,
            (center * tiles_per_point).extend(FRAME_Z)
        );
        assert_eq!(sprite.custom_size, Some(size * tiles_per_point));
        assert_eq!(sprite.color, FRAME);
        assert_eq!(sprite.image == corner(), piece.is_corner());
    }
}
