use std::time::{Duration, Instant};

use bevy::asset::{AssetPlugin, LoadState};

use super::*;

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
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), SvgAssetPlugin))
        .init_asset::<Image>();
    let handle: Handle<Image> = app.world().resource::<AssetServer>().load("art/plate.svg");

    let deadline = Instant::now() + Duration::from_secs(10);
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
