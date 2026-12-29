use std::time::{Duration, Instant};

use bevy::asset::{AssetPlugin, LoadState};

use super::*;
use crate::drawing::DrawingPlugin;

const RED_BAR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 2">
  <rect x="0" y="0" width="2" height="2" fill="#ff0000"/>
</svg>"##;

fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let start = usize::try_from((y * image.width() + x) * 4).unwrap();
    let data = image.data.as_ref().unwrap();
    [
        data[start],
        data[start + 1],
        data[start + 2],
        data[start + 3],
    ]
}

#[test]
fn given_a_drawing_when_rasterizing_then_the_image_is_scaled_and_keeps_its_colors() {
    let image = rasterize(RED_BAR, 2.0).unwrap();

    assert_eq!((image.width(), image.height()), (8, 4));
    assert_eq!(pixel(&image, 1, 1), [255, 0, 0, 255]);
}

#[test]
fn given_an_empty_area_of_a_drawing_when_rasterizing_then_it_is_transparent() {
    let image = rasterize(RED_BAR, 2.0).unwrap();

    assert_eq!(pixel(&image, 7, 3)[3], 0);
}

#[test]
fn given_text_that_is_not_svg_when_rasterizing_then_an_svg_error_explains_it() {
    let error = rasterize(b"non sono un disegno", 2.0).unwrap_err();

    assert!(matches!(error, SvgError::Svg(_)));
    assert!(error.to_string().starts_with("disegno SVG non valido"));
}

#[test]
fn given_a_read_failure_when_describing_it_then_the_message_says_the_drawing_is_unreadable() {
    let error = SvgError::Io(io::Error::other("disco rotto"));

    assert_eq!(error.to_string(), "disegno non leggibile: disco rotto");
}

#[test]
fn given_an_svg_file_when_the_asset_server_loads_it_then_it_becomes_an_image() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), DrawingPlugin))
        .init_asset::<Image>();
    let handle: Handle<Image> = app.world().resource::<AssetServer>().load("art/plate.svg");

    let deadline = Instant::now() + Duration::from_mins(1);
    while !app.world().resource::<AssetServer>().is_loaded(&handle) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&handle)
        .unwrap();
    assert_eq!((image.width(), image.height()), (48, 64));
    let state = app.world().resource::<AssetServer>().load_state(&handle);
    assert!(matches!(state, LoadState::Loaded));
}

#[test]
fn given_a_blurred_drawing_when_rasterizing_then_it_has_half_the_pixels_and_soft_edges() {
    let wide: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 8">
      <rect x="8" y="0" width="16" height="8" fill="#ff0000"/>
    </svg>"##;

    let image = rasterize_blurred(wide, 2).unwrap();

    assert_eq!((image.width(), image.height()), (32, 8));
    assert_eq!(pixel(&image, 16, 4), [255, 0, 0, 255]);
    let edge = pixel(&image, 8, 4);
    assert!(edge[3] > 0 && edge[3] < 255, "{edge:?}");
    assert_eq!(edge[0], 255, "i bordi trasparenti non scuriscono il colore");
    assert_eq!(pixel(&image, 0, 4)[3], 0);
}

#[test]
fn given_a_line_of_pixels_when_blurring_then_it_wraps_sideways_and_stretches_at_top_and_bottom() {
    // Tre per tre, opaco solo il pixel in alto a sinistra.
    let mut data = vec![0u8; 3 * 3 * 4];
    data[..4].copy_from_slice(&[90, 90, 90, 90]);

    box_blur::<4>(&mut data, (3, 3), 1, true);

    let alpha = |x: usize, y: usize| data[(y * 3 + x) * 4 + 3];
    // In orizzontale la finestra copre tutta la riga, che si ripete: la riga è uniforme.
    assert_eq!(alpha(0, 0), alpha(2, 0));
    // In verticale il bordo si allunga: in alto resta più colore che in basso.
    assert!(alpha(0, 0) > alpha(0, 2));
    assert!(alpha(0, 2) > 0);
}

#[test]
fn given_settings_with_a_blur_when_the_asset_server_loads_a_drawing_then_it_comes_blurred() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), DrawingPlugin))
        .init_asset::<Image>();
    let handle: Handle<Image> = app
        .world()
        .resource::<AssetServer>()
        .load_builder()
        .with_settings(|settings: &mut SvgSettings| settings.blur = 1)
        .load("art/plate.svg");

    let deadline = Instant::now() + Duration::from_mins(1);
    while !app.world().resource::<AssetServer>().is_loaded(&handle) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&handle)
        .unwrap();
    assert_eq!((image.width(), image.height()), (24, 32));
}

const BALL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40">
  <circle cx="20" cy="20" r="16" fill="#808080"/>
</svg>"##;

#[test]
fn given_a_drawing_with_volume_when_rasterizing_then_edges_facing_the_light_brighten_and_the_others_darken()
 {
    let image = rasterize_with_volume(BALL).unwrap();

    assert_eq!((image.width(), image.height()), (80, 80));
    let middle = pixel(&image, 40, 40);
    let lit = pixel(&image, 22, 22);
    let shaded = pixel(&image, 58, 58);
    assert_eq!(middle[3], 255);
    assert!(lit[0] > middle[0], "{lit:?} {middle:?}");
    assert!(shaded[0] < middle[0], "{shaded:?} {middle:?}");
    assert_eq!(pixel(&image, 1, 1)[3], 0);
}

#[test]
fn given_settings_with_volume_when_the_asset_server_loads_a_drawing_then_it_comes_full_size() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), DrawingPlugin))
        .init_asset::<Image>();
    let handle: Handle<Image> = app
        .world()
        .resource::<AssetServer>()
        .load_builder()
        .with_settings(|settings: &mut SvgSettings| settings.volume = true)
        .load("art/plate.svg");

    let deadline = Instant::now() + Duration::from_mins(1);
    while !app.world().resource::<AssetServer>().is_loaded(&handle) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&handle)
        .unwrap();
    assert_eq!((image.width(), image.height()), (48, 64));
}
