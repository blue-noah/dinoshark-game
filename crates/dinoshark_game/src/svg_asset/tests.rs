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

const BIG_RED_BAR: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="4" viewBox="0 0 4 2">
  <rect x="0" y="0" width="2" height="2" fill="#ff0000"/>
</svg>"##;

#[test]
fn given_a_drawing_without_a_pixel_size_when_rasterizing_then_one_unit_is_one_pixel() {
    let image = rasterize(RED_BAR).unwrap();

    assert_eq!((image.width(), image.height()), (4, 2));
    assert_eq!(pixel(&image, 1, 1), [255, 0, 0, 255]);
}

#[test]
fn given_a_drawing_with_its_pixel_size_when_rasterizing_then_it_is_that_big_with_sharp_pixels() {
    let image = rasterize(BIG_RED_BAR).unwrap();

    assert_eq!((image.width(), image.height()), (8, 4));
    assert_eq!(pixel(&image, 3, 3), [255, 0, 0, 255]);
    assert_eq!(pixel(&image, 4, 0), [0, 0, 0, 0]);
    assert_eq!(image.sampler, ImageSampler::nearest());
}

#[test]
fn given_an_empty_area_of_a_drawing_when_rasterizing_then_it_is_transparent() {
    let image = rasterize(RED_BAR).unwrap();

    assert_eq!(pixel(&image, 3, 1)[3], 0);
}

#[test]
fn given_a_channel_when_reducing_it_then_it_falls_on_the_nearest_of_sixteen_levels() {
    assert_eq!(level(0), 0);
    assert_eq!(level(8), 0);
    assert_eq!(level(9), 17);
    assert_eq!(level(128), 136);
    assert_eq!(level(250), 255);
    assert_eq!(level(255), 255);
}

#[test]
fn given_a_pixel_when_pixelating_then_its_color_is_reduced_and_it_becomes_fully_opaque() {
    assert_eq!(pixelate([200, 100, 9, 255], 0, 0), [204, 102, 17, 255]);
    assert_eq!(pixelate([200, 100, 9, 0], 3, 2), [0, 0, 0, 0]);
}

#[test]
fn given_a_half_transparent_area_when_pixelating_then_half_of_its_pixels_show_in_a_checker() {
    let shown: Vec<bool> = (0..4)
        .flat_map(|y| (0..4).map(move |x| pixelate([255, 255, 255, 128], x, y)[3] == 255))
        .collect();

    assert_eq!(shown.iter().filter(|visible| **visible).count(), 8);
    assert_ne!(shown[0], shown[1]);
    assert_ne!(shown[0], shown[4]);
}

#[test]
fn given_text_that_is_not_svg_when_rasterizing_then_an_svg_error_explains_it() {
    let error = rasterize(b"non sono un disegno").unwrap_err();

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
    assert_eq!((image.width(), image.height()), (4, 6));
    let state = app.world().resource::<AssetServer>().load_state(&handle);
    assert!(matches!(state, LoadState::Loaded));
}
