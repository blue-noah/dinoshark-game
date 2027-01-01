use std::path::Path;

use crate::daylight::{Daylight, sun_position};
use crate::place::Place;

use super::*;

#[test]
fn given_a_layer_narrower_than_the_widest_view_when_counting_copies_then_one_more_covers_the_scroll()
 {
    assert_eq!(copies(32.0), 3);
    assert_eq!(copies(40.0), 2);
    assert_eq!(copies(100.0), 2);
}

#[test]
fn given_any_camera_position_when_placing_the_copies_then_the_widest_view_is_always_covered() {
    for layer in every_layer() {
        let width = layer.size.x;
        for step in -200..200 {
            #[allow(clippy::cast_precision_loss)]
            let camera_x = step as f32 * 0.37;
            let count = copies(width);
            let left = copy_x(camera_x, layer.factor.x, width, 0, 0.0) - width / 2.0;
            let right = copy_x(camera_x, layer.factor.x, width, count - 1, 0.0) + width / 2.0;
            assert!(
                left <= camera_x - MAX_VIEW_WIDTH / 2.0 + 1e-3,
                "{layer:?} {camera_x}"
            );
            assert!(
                right >= camera_x + MAX_VIEW_WIDTH / 2.0 - 1e-3,
                "{layer:?} {camera_x}"
            );
            for copy in 1..count {
                let gap = copy_x(camera_x, layer.factor.x, width, copy, 0.0)
                    - copy_x(camera_x, layer.factor.x, width, copy - 1, 0.0);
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
fn given_the_sunset_when_drawing_the_beach_then_the_sea_glows_and_the_clouds_leave_the_sun_free() {
    let find = |path: &str| {
        BEACH
            .iter()
            .find(|layer| layer.path.ends_with(path))
            .unwrap()
    };
    let glow = find("sea_sunset.svg");
    assert_eq!(layer_tint(glow, 0.3, 0.0), Color::WHITE.with_alpha(0.0));
    assert_eq!(layer_tint(glow, 0.9, 0.0), Color::WHITE);
    assert_eq!(layer_tint(glow, 1.0, 1.0), Color::WHITE.with_alpha(0.0));

    // Il disco del sole, senza l'alone.
    let sun_radius = 0.55;
    let clouds = find("clouds_near.svg");
    for progress in [0.88, 0.94, 1.0] {
        let base = clouds.bottom + clouds.climb * sunset(progress, 0.0);
        assert!(sun_position(progress).y + sun_radius < base, "{progress}");
    }
}

#[test]
fn given_each_place_when_stacking_its_layers_then_far_ones_are_slower_and_behind() {
    for place in Place::ALL {
        for pair in place.layers().windows(2) {
            assert!(pair[0].factor.x <= pair[1].factor.x, "{pair:?}");
            assert!(pair[0].factor.y <= pair[1].factor.y, "{pair:?}");
            assert!(pair[0].z < pair[1].z, "{pair:?}");
        }
    }
    assert!(every_layer().all(|layer| layer.z < 0.0 || layer.factor.x > 1.0));
}

fn every_layer() -> impl Iterator<Item = &'static Layer> {
    Place::ALL.into_iter().flat_map(Place::layers)
}

#[test]
fn given_the_drawings_of_every_place_when_reading_their_size_then_it_matches_the_layer_size() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    for layer in every_layer() {
        let svg = std::fs::read_to_string(assets.join(layer.path)).unwrap();
        let view_box = format!(
            "viewBox=\"0 0 {} {}\"",
            layer.size.x * UNITS_PER_TILE,
            layer.size.y * UNITS_PER_TILE
        );
        assert!(svg.contains(&view_box), "{}: {view_box}", layer.path);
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
        .spawn((Camera2d, Transform::from_xyz(17.0, 7.0, 0.0)));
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
            (0..copies(spec.size.x)).map(move |copy| Backdrop {
                place: Place::Beach,
                layer,
                copy,
            })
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
        let layer = *backdrop.spec();
        let drifted = layer.drift * elapsed;
        let x = copy_x(17.0, layer.factor.x, layer.size.x, backdrop.copy, drifted);
        assert!((transform.translation.x - x).abs() < 1e-4);
        let y = layer_y(layer.bottom, 7.0, layer.factor.y)
            + layer.swell * swell(elapsed, backdrop.layer)
            + layer.climb * sunset(0.9, 0.25);
        assert!((transform.translation.y - y).abs() < 1e-5);
        assert!((transform.translation.z - layer.z).abs() < f32::EPSILON);
        assert_eq!(color, layer_tint(&layer, 0.9, 0.25));
    }
}

#[test]
fn given_a_drawing_height_when_making_a_layer_then_its_size_is_in_tiles_and_as_wide_as_the_beach() {
    let made = layer(
        "art/beach/x.svg",
        Vec2::new(0.5, 0.4),
        128.0,
        1.0,
        -3.0,
        0.2,
        0.1,
    );

    assert_eq!(made.size, Vec2::new(BEACH_WIDTH, 2.0));
    assert_eq!(made.path, "art/beach/x.svg");
    assert_eq!(made.factor, Vec2::new(0.5, 0.4));
    assert!((made.bottom - 1.0).abs() < f32::EPSILON);
    assert!((made.z + 3.0).abs() < f32::EPSILON);
    assert!((made.haze - 0.2).abs() < f32::EPSILON);
    assert!((made.drift - 0.1).abs() < f32::EPSILON);
    assert_eq!(made.blur, 0);
}

#[test]
fn given_the_beach_when_blurring_its_layers_then_the_far_ones_are_softer_than_the_near_ones() {
    let blur = |path: &str| {
        BEACH
            .iter()
            .find(|layer| layer.path.ends_with(path))
            .unwrap()
            .blur
    };

    assert!(blur("clouds_far.svg") > blur("islands.svg"));
    assert!(blur("islands.svg") > blur("dunes_back.svg"));
    assert!(blur("sea.svg") > blur("dunes.svg"));
    assert!(blur("front.svg") > blur("dunes.svg"));
    for place in [Place::Forest, Place::Snow] {
        let layers = place.layers();
        assert!(layers[1].blur > layers[3].blur && layers[3].blur > layers[5].blur);
    }
}

#[test]
fn given_the_wind_when_a_layer_drifts_then_it_moves_on_its_own_to_the_right() {
    let still = copy_x(10.0, 0.25, 32.0, 1, 0.0);
    let drifted = copy_x(10.0, 0.25, 32.0, 1, 1.0);

    assert!((drifted - still - 1.0).abs() < 1e-4);
}

#[test]
fn given_the_camera_at_rest_when_placing_a_layer_in_height_then_it_is_where_it_was_drawn() {
    assert!((layer_y(2.0, REST_CAMERA_Y, 0.3) - 2.0).abs() < f32::EPSILON);
}

#[test]
fn given_the_camera_rising_when_placing_a_layer_in_height_then_on_screen_it_moves_by_its_factor() {
    let factor = 0.3;
    let before = layer_y(2.0, 5.0, factor) - 5.0;
    let after = layer_y(2.0, 8.0, factor) - 8.0;

    assert!((after - before + factor * 3.0).abs() < 1e-5);
    assert!((layer_y(2.0, 8.0, 1.0) - 2.0).abs() < f32::EPSILON);
}

#[test]
fn given_the_horizon_when_the_camera_rises_then_islands_clouds_and_sea_move_together() {
    for layer in &BEACH[1..6] {
        assert!(
            (layer.factor.y - HORIZON_RISE).abs() < f32::EPSILON,
            "{layer:?}"
        );
    }
}

#[test]
fn given_the_camera_high_up_when_drawing_the_beach_then_the_sea_still_ends_behind_the_dunes() {
    let sea = BEACH[3];
    let dunes = BEACH[7];
    // Il punto più basso della riva, sopra il bordo inferiore del suo disegno.
    let lowest_dune = (576.0 - 320.0) / UNITS_PER_TILE;
    for step in 0..=40 {
        #[allow(clippy::cast_precision_loss)]
        let camera_y = REST_CAMERA_Y + step as f32 * 0.25;
        let sea_bottom = layer_y(sea.bottom, camera_y, sea.factor.y);
        let dune_top = layer_y(dunes.bottom + lowest_dune, camera_y, dunes.factor.y);
        assert!(sea_bottom < dune_top, "{camera_y}: {sea_bottom} {dune_top}");
    }
}

#[test]
fn given_the_sea_when_time_goes_by_then_its_layers_swell_up_and_down_each_at_its_own_pace() {
    let waves: Vec<f32> = (0..200)
        .map(|step| {
            #[allow(clippy::cast_precision_loss)]
            let seconds = step as f32 * 0.05;
            swell(seconds, 3)
        })
        .collect();

    assert!(waves.iter().all(|wave| wave.abs() <= 1.0));
    assert!(waves.iter().any(|wave| *wave > 0.9) && waves.iter().any(|wave| *wave < -0.9));
    assert!((swell(1.0, 3) - swell(1.0, 4)).abs() > 1e-3);
    let sea = |path: &str| {
        BEACH
            .iter()
            .find(|layer| layer.path.ends_with(path))
            .unwrap()
            .swell
    };
    assert!(sea("sea_waves.svg") > sea("sea_glints.svg") && sea("sea_glints.svg") > sea("sea.svg"));
    assert!(sea("dunes.svg").abs() < f32::EPSILON);
}

#[test]
fn given_the_camera_rising_in_the_mountains_when_drawing_them_then_hills_and_woods_end_behind_the_meadow()
 {
    // Il punto più basso del profilo del piano con gli alberi, sopra il suo bordo inferiore.
    let lowest_back = 236.0 / UNITS_PER_TILE;
    for place in [Place::Forest, Place::Snow] {
        let layers = place.layers();
        let back = layers[5];
        assert!(back.path.contains("_back.svg"));
        for far in &layers[3..5] {
            for step in 0..=32 {
                #[allow(clippy::cast_precision_loss)]
                let camera_y = REST_CAMERA_Y + step as f32 * 0.25;
                let far_bottom = layer_y(far.bottom, camera_y, far.factor.y);
                let back_top = layer_y(back.bottom + lowest_back, camera_y, back.factor.y);
                assert!(far_bottom < back_top, "{place:?} {camera_y}: {far:?}");
            }
        }
    }
}

#[test]
fn given_a_new_place_when_the_day_moves_there_then_the_backdrop_is_drawn_again_with_its_layers() {
    let mut app = app();

    *app.world_mut().resource_mut::<Place>() = Place::Snow;
    app.update();

    let backdrops: Vec<Backdrop> = app
        .world_mut()
        .query::<&Backdrop>()
        .iter(app.world())
        .copied()
        .collect();
    let expected: usize = SNOW.iter().map(|layer| copies(layer.size.x)).sum();
    assert_eq!(backdrops.len(), expected);
    assert!(
        backdrops
            .iter()
            .all(|backdrop| backdrop.place == Place::Snow)
    );
}

#[test]
fn given_the_sunset_in_the_mountains_when_tinting_the_layers_then_the_light_is_their_own_evening() {
    for place in [Place::Forest, Place::Snow] {
        let meadow = place.layers()[6];
        let evening = meadow.evening.unwrap().to_srgba();
        let at = |progress, darkness| layer_tint(&meadow, progress, darkness).to_srgba();
        let near = |a: Srgba, b: Srgba| (a.to_vec4() - b.to_vec4()).abs().max_element() < 1e-3;
        let plain = Layer {
            evening: None,
            ..meadow
        };

        assert!(near(at(0.9, 0.0), evening));
        assert!(near(at(0.4, 0.0), layer_tint(&plain, 0.4, 0.0).into()));
        assert!(near(at(1.0, 1.0), layer_tint(&plain, 1.0, 1.0).into()));
        // Meno arancione della luce di tutti: il blu non si perde.
        assert!(evening.blue > light(0.9, 0.0).to_srgba().blue);
    }
}

#[test]
fn given_six_drawings_when_making_a_highland_then_they_are_stacked_with_the_clouds_of_every_place()
{
    let evening = Color::srgb(0.9, 0.8, 0.7);
    let layers = highland(
        ["monti", "lontano", "vicino", "dietro", "prato", "davanti"],
        evening,
    );

    let paths = layers.map(|layer| layer.path);
    assert_eq!(
        paths,
        [
            BEACH[0].path,
            "monti",
            BEACH[2].path,
            "lontano",
            "vicino",
            "dietro",
            "prato",
            "davanti"
        ]
    );
    for (index, layer) in layers.iter().enumerate() {
        let cloud = index == 0 || index == 2;
        assert_eq!(layer.evening, (!cloud).then_some(evening), "{index}");
    }
}
