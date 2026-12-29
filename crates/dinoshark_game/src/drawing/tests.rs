use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;

use super::*;

#[test]
fn given_a_drawing_when_asking_for_its_baked_file_then_only_the_extension_changes() {
    assert_eq!(baked_path("art/food/plum.svg"), "art/food/plum.png");
}

#[test]
fn given_pixels_when_written_and_read_back_then_nothing_changes() {
    let pixels = vec![255, 0, 10, 255, 1, 2, 3, 128, 0, 0, 0, 0, 9, 8, 7, 1];

    let read = decode_png(&encode_png((2, 2), &pixels).unwrap()).unwrap();

    assert_eq!((read.width(), read.height()), (2, 2));
    assert_eq!(read.data, Some(pixels.clone()));
    assert_eq!(
        read.texture_descriptor.format,
        TextureFormat::Rgba8UnormSrgb
    );
}

#[test]
fn given_something_else_when_reading_a_png_then_it_is_an_error() {
    let mut gray = Vec::new();
    let mut writer = png::Encoder::new(&mut gray, 1, 1).write_header().unwrap();
    writer.write_image_data(&[7]).unwrap();
    writer.finish().unwrap();

    let cut = &encode_png((2, 2), &[7; 16]).unwrap()[..50];

    assert!(matches!(decode_png(b"no"), Err(PngError::Png(_))));
    assert!(matches!(decode_png(cut), Err(PngError::Png(_))));
    assert!(matches!(decode_png(&gray), Err(PngError::Format)));
}

#[test]
fn given_the_wrong_number_of_pixels_when_writing_a_png_then_it_is_an_error() {
    assert!(encode_png((2, 2), &[0; 3]).is_err());
    assert!(encode_png((0, 2), &[]).is_err());
}

#[test]
fn given_each_error_when_displaying_it_then_the_message_explains_the_problem() {
    let unreadable = PngError::Io(io::Error::other("disco rotto"));
    let invalid = decode_png(b"no").unwrap_err();

    assert_eq!(unreadable.to_string(), "disegno non leggibile: disco rotto");
    assert!(invalid.to_string().starts_with("PNG non valido: "));
    assert_eq!(PngError::Format.to_string(), "il PNG non è RGBA a 8 bit");
}

#[test]
fn given_a_baked_drawing_when_the_asset_server_loads_it_then_it_becomes_an_image() {
    let folder = std::env::temp_dir().join(format!("dinoshark-png-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let png = encode_png((1, 2), &[1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
    std::fs::write(folder.join("dot.png"), png).unwrap();
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: folder.to_string_lossy().into_owned(),
            ..default()
        },
    ))
    .init_asset::<Image>()
    .init_asset_loader::<PngLoader>();
    let handle: Handle<Image> = app.world().resource::<AssetServer>().load("dot.png");

    let deadline = Instant::now() + Duration::from_mins(1);
    while !app.world().resource::<AssetServer>().is_loaded(&handle) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    std::fs::remove_dir_all(&folder).unwrap();
    let images = app.world().resource::<Assets<Image>>();
    let image = images.get(&handle).unwrap();
    assert_eq!((image.width(), image.height()), (1, 2));
}
