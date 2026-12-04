use std::path::Path;

use crate::daylight::Daylight;
use crate::pixel::PIXELS_PER_TILE;

use super::*;
use crate::view::GameCamera;

#[test]
fn given_a_layer_narrower_than_the_widest_view_when_counting_copies_then_one_more_covers_the_scroll()
 {
    assert_eq!(copies(32.0), 3);
    assert_eq!(copies(40.0), 2);
    assert_eq!(copies(100.0), 2);
}

#[test]
fn given_any_camera_position_when_placing_the_copies_then_the_widest_view_is_always_covered() {
    for layer in BEACH {
        let width = layer.size.x;
        for step in -200..200 {
            #[allow(clippy::cast_precision_loss)]
            let camera_x = step as f32 * 0.37;
            let count = copies(width);
            let left = copy_x(camera_x, layer.factor, width, 0, 0.0) - width / 2.0;
            let right = copy_x(camera_x, layer.factor, width, count - 1, 0.0) + width / 2.0;
            assert!(
                left <= camera_x - MAX_VIEW_WIDTH / 2.0 + 1e-3,
                "{layer:?} {camera_x}"
            );
            assert!(
                right >= camera_x + MAX_VIEW_WIDTH / 2.0 - 1e-3,
                "{layer:?} {camera_x}"
            );
            for copy in 1..count {
                let gap = copy_x(camera_x, layer.factor, width, copy, 0.0)
                    - copy_x(camera_x, layer.factor, width, copy - 1, 0.0);
                assert!((gap - width).abs() < 1e-3);
            }
        }
    }
}

#[test]
fn given_the_camera_moving_when_placing_a_layer_then_on_screen_it_moves_by_its_factor() {
    let width = 32.0;
    let factor = 0.25;
    let before = copy_x(10.0, factor, width, 1, 0.0) - 10.0;
    let after = copy_x(12.0, factor, width, 1, 0.0) - 12.0;

    assert!((after - before + factor * 2.0).abs() < 1e-4);
}

#[test]
fn given_a_layer_moving_like_the_ground_when_the_camera_moves_then_it_stays_still_in_the_world() {
    let before = copy_x(3.0, 1.0, 32.0, 1, 0.0);
    let after = copy_x(5.0, 1.0, 32.0, 1, 0.0);

    assert!((after - before).abs() < 1e-4);
}

#[test]
fn given_the_haze_of_a_layer_when_tinting_it_then_far_layers_take_the_color_of_the_horizon() {
    let clear = Layer {
        haze: 0.0,
        ..BEACH[0]
    };
    let foggy = Layer {
        haze: 1.0,
        ..BEACH[0]
    };
    let close = |a: Color, b: Color| {
        let (a, b) = (a.to_srgba(), b.to_srgba());
        (a.red - b.red).abs() < 1e-4
            && (a.green - b.green).abs() < 1e-4
            && (a.blue - b.blue).abs() < 1e-4
    };

    assert!(close(layer_tint(&clear, 0.9, 0.0), light(0.9, 0.0)));
    assert!(close(layer_tint(&foggy, 0.9, 0.0), sky(0.9, 0.0).horizon));
}

#[test]
fn given_the_beach_when_stacking_its_layers_then_far_ones_are_slower_and_behind() {
    for pair in BEACH.windows(2) {
        assert!(pair[0].factor <= pair[1].factor, "{pair:?}");
        assert!(pair[0].z < pair[1].z, "{pair:?}");
    }
    assert!(
        BEACH
            .iter()
            .all(|layer| layer.z < 0.0 || layer.factor > 1.0)
    );
}

#[test]
fn given_the_beach_drawings_when_reading_their_size_then_it_matches_the_layer_size() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    for layer in BEACH {
        let svg = std::fs::read_to_string(assets.join(layer.path)).unwrap();
        let view_box = format!(
            "viewBox=\"0 0 {} {}\"",
            layer.size.x * UNITS_PER_TILE,
            layer.size.y * UNITS_PER_TILE
        );
        assert!(svg.contains(&view_box), "{}: {view_box}", layer.path);
        let pixels = format!(
            "width=\"{}\" height=\"{}\"",
            layer.size.x * PIXELS_PER_TILE,
            layer.size.y * PIXELS_PER_TILE
        );
        assert!(svg.contains(&pixels), "{}: {pixels}", layer.path);
    }
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ParallaxPlugin))
        .init_resource::<Art>()
        .insert_resource(Daylight {
            progress: 0.9,
            darkness: 0.25,
        });
    app.world_mut()
        .spawn((Camera2d, GameCamera, Transform::from_xyz(17.0, 4.5, 0.0)));
    app.update();
    app
}

#[test]
fn given_the_game_starting_when_the_backdrop_is_drawn_then_every_layer_has_its_copies() {
    let mut app = app();

    let mut backdrops: Vec<Backdrop> = app
        .world_mut()
        .query::<&Backdrop>()
        .iter(app.world())
        .copied()
        .collect();
    backdrops.sort_by_key(|backdrop| (backdrop.layer, backdrop.copy));

    let expected: Vec<Backdrop> = BEACH
        .iter()
        .enumerate()
        .flat_map(|(layer, spec)| {
            (0..copies(spec.size.x)).map(move |copy| Backdrop { layer, copy })
        })
        .collect();
    assert_eq!(backdrops, expected);
}

#[test]
fn given_a_frame_when_the_backdrop_is_drawn_then_each_copy_scrolls_and_takes_the_light() {
    let mut app = app();

    let elapsed = app.world().resource::<Time>().elapsed_secs();
    let copies: Vec<(Backdrop, Transform, Color)> = app
        .world_mut()
        .query::<(&Backdrop, &Transform, &Sprite)>()
        .iter(app.world())
        .map(|(backdrop, transform, sprite)| (*backdrop, *transform, sprite.color))
        .collect();
    for (backdrop, transform, color) in copies {
        let layer = BEACH[backdrop.layer];
        let drifted = layer.drift * elapsed;
        let x = copy_x(17.0, layer.factor, layer.size.x, backdrop.copy, drifted);
        assert!((transform.translation.x - x).abs() < 1e-4);
        assert!((transform.translation.y - layer.bottom).abs() < f32::EPSILON);
        assert!((transform.translation.z - layer.z).abs() < f32::EPSILON);
        assert_eq!(color, layer_tint(&layer, 0.9, 0.25));
    }
}

#[test]
fn given_a_drawing_height_when_making_a_layer_then_its_size_is_in_tiles_and_as_wide_as_the_beach() {
    let made = layer("art/beach/x.svg", 0.5, 128.0, 1.0, -3.0, 0.2, 0.1);

    assert_eq!(made.size, Vec2::new(BEACH_WIDTH, 2.0));
    assert_eq!(made.path, "art/beach/x.svg");
    assert!((made.factor - 0.5).abs() < f32::EPSILON);
    assert!((made.bottom - 1.0).abs() < f32::EPSILON);
    assert!((made.z + 3.0).abs() < f32::EPSILON);
    assert!((made.haze - 0.2).abs() < f32::EPSILON);
    assert!((made.drift - 0.1).abs() < f32::EPSILON);
}

#[test]
fn given_the_wind_when_a_layer_drifts_then_it_moves_on_its_own_to_the_right() {
    let still = copy_x(10.0, 0.25, 32.0, 1, 0.0);
    let drifted = copy_x(10.0, 0.25, 32.0, 1, 1.0);

    assert!((drifted - still - 1.0).abs() < 1e-4);
}
