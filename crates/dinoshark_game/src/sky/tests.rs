use bevy::asset::AssetPlugin;

use crate::daylight::sun_glitter;
use crate::parallax::REST_CAMERA_Y;
use crate::view::ViewPlugin;

use super::*;

#[test]
fn given_a_new_sky_when_making_its_image_then_it_is_one_pixel_wide_and_tall_enough_to_blend() {
    let image = sky_image();

    assert_eq!(image.width(), 1);
    assert_eq!(image.height(), SKY_ROWS);
}

#[test]
fn given_the_sky_colors_when_painting_its_pixels_then_they_go_from_zenith_to_horizon() {
    let pixels = sky_pixels(0.9, 0.0, 0.5);
    let colors = sky(0.9, 0.0);
    let rows = usize::try_from(SKY_ROWS).unwrap();

    assert_eq!(pixels.len(), rows * 4);
    let top = colors.zenith.to_srgba().to_u8_array();
    let bottom = colors.horizon.to_srgba().to_u8_array();
    let near = |a: &[u8], b: [u8; 4]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 8);
    assert!(near(&pixels[..4], top), "{:?} {top:?}", &pixels[..4]);
    assert!(near(&pixels[pixels.len() - 4..], bottom));
}

#[test]
fn given_the_stars_when_placing_them_then_they_stay_in_the_upper_part_of_the_view() {
    for index in 0..STARS {
        let position = star_position(index);
        assert!(position.x.abs() <= SKY_WIDTH / 4.0, "{position}");
        assert!(
            position.y >= 0.0 && position.y <= VIEW_HEIGHT / 2.0,
            "{position}"
        );
    }
    assert_ne!(star_position(1), star_position(2));
}

#[test]
fn given_a_star_when_time_goes_by_then_it_twinkles_without_going_out() {
    let shines: Vec<f32> = (0..100)
        .map(|step| {
            #[allow(clippy::cast_precision_loss)]
            let seconds = step as f32 * 0.1;
            twinkle(1.0, seconds)
        })
        .collect();

    assert!(shines.iter().all(|shine| (0.4..=1.0).contains(shine)));
    assert!(shines.iter().any(|shine| *shine > 0.95));
    assert!(shines.iter().any(|shine| *shine < 0.45));
}

fn app(daylight: Daylight) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ViewPlugin,
        SkyPlugin,
    ))
    .init_asset::<Image>()
    .init_resource::<Art>()
    .insert_resource(daylight);
    app.update();
    app
}

fn sprite_of<T: Component>(app: &mut App) -> (Transform, Color) {
    app.world_mut()
        .query_filtered::<(&Transform, &Sprite), With<T>>()
        .single(app.world())
        .map(|(transform, sprite)| (*transform, sprite.color))
        .unwrap()
}

fn camera(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(app.world())
        .unwrap()
        .translation
}

#[test]
fn given_a_sunset_when_a_frame_is_drawn_then_the_sky_the_sun_and_its_glitter_follow_the_hour() {
    let daylight = Daylight {
        progress: 0.9,
        darkness: 0.0,
    };
    let mut app = app(daylight);
    let camera = camera(&mut app);

    let sky_image = app.world().resource::<SkyImage>().0.clone();
    let horizon = (camera.y + VIEW_HEIGHT / 2.0 - horizon_y(camera.y)) / VIEW_HEIGHT;
    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&sky_image)
        .unwrap();
    assert_eq!(image.data, Some(sky_pixels(0.9, 0.0, horizon)));

    let (sun, sun_tint) = sprite_of::<Sun>(&mut app);
    let expected = sun_position(0.9);
    assert!((sun.translation.x - camera.x - expected.x).abs() < 1e-4);
    assert!((sun.translation.y - layer_y(expected.y, camera.y, HORIZON_RISE)).abs() < 1e-4);
    assert_eq!(sun_tint, sun_color(0.9));

    let (glitter, glitter_tint) = sprite_of::<Glitter>(&mut app);
    assert!((glitter.translation.x - camera.x - expected.x).abs() < 1e-4);
    assert!((glitter.translation.y - horizon_y(camera.y)).abs() < 1e-4);
    assert_eq!(
        glitter_tint,
        sun_color(0.9).with_alpha(sun_glitter(0.9, 0.0))
    );
    // Senza mare non c'è riflesso.
    app.insert_resource(Place::Snow);
    app.update();
    let (_, glitter_tint) = sprite_of::<Glitter>(&mut app);
    assert!(glitter_tint.alpha().abs() < f32::EPSILON);

    let (_, moon_tint) = sprite_of::<Moon>(&mut app);
    assert!(moon_tint.alpha().abs() < f32::EPSILON);
}

#[test]
fn given_the_night_when_a_frame_is_drawn_then_the_sun_is_gone_and_moon_and_stars_shine() {
    let mut app = app(Daylight {
        progress: 1.0,
        darkness: 1.0,
    });

    let (_, sun_tint) = sprite_of::<Sun>(&mut app);
    assert!(sun_tint.alpha().abs() < f32::EPSILON);
    let camera = camera(&mut app);
    let (moon, moon_tint) = sprite_of::<Moon>(&mut app);
    assert!((moon_tint.alpha() - 1.0).abs() < f32::EPSILON);
    let expected = layer_y(HORIZON_Y + 3.6, camera.y, HORIZON_RISE);
    assert!((moon.translation.y - expected).abs() < 1e-4);

    let stars: Vec<f32> = app
        .world_mut()
        .query_filtered::<&Sprite, With<Star>>()
        .iter(app.world())
        .map(|sprite| sprite.color.alpha())
        .collect();
    assert_eq!(stars.len(), STARS);
    assert!(stars.iter().all(|alpha| *alpha >= 0.4));
    let backgrounds = app
        .world_mut()
        .query_filtered::<(), With<SkyBackground>>()
        .iter(app.world())
        .count();
    assert_eq!(backgrounds, 1);
}

#[test]
fn given_the_sky_image_gone_when_a_frame_is_drawn_then_nothing_breaks() {
    let mut app = app(Daylight::default());
    let sky_image = app.world().resource::<SkyImage>().0.clone();
    app.world_mut()
        .resource_mut::<Assets<Image>>()
        .remove(&sky_image);

    app.update();

    assert!(
        app.world()
            .resource::<Assets<Image>>()
            .get(&sky_image)
            .is_none()
    );
}

#[test]
fn given_the_camera_when_finding_the_horizon_then_it_scrolls_with_the_sea() {
    assert!((horizon_y(REST_CAMERA_Y) - HORIZON_Y).abs() < f32::EPSILON);
    assert!((horizon_y(9.0) - layer_y(HORIZON_Y, 9.0, HORIZON_RISE)).abs() < f32::EPSILON);
}

#[test]
fn given_the_seconds_when_they_pass_then_the_sun_winks_briefly_and_the_moon_breathes() {
    let seconds = || (0..1400_u16).map(|tenth| f32::from(tenth) / 100.0);
    let winks = seconds().filter(|now| winking(*now)).count();
    assert!((100..140).contains(&winks), "{winks}");
    assert!(!winking(0.0));
    let open = seconds().filter(|now| moon_breath(*now) > 0.0).count();
    assert!((600..800).contains(&open), "{open}");
}

#[test]
fn given_the_last_moments_before_a_wink_when_time_passes_then_sun_and_moon_change_their_faces() {
    let mut app = app(Daylight::default());
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(100),
    ));
    let mut seen = [
        std::collections::HashSet::new(),
        std::collections::HashSet::new(),
    ];
    let [sun, wink, moon, breath] = [(); 4].map(|()| {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        images.add(Image::default())
    });
    let mut art = app.world_mut().resource_mut::<Art>();
    (art.sun, art.sun_wink) = (sun, wink);
    (art.moon, art.moon_breath) = (moon, breath);
    for _ in 0..80 {
        app.update();
        let world = app.world_mut();
        let sun = world.query_filtered::<&Sprite, With<Sun>>().single(world);
        seen[0].insert(sun.unwrap().image.id());
        let moon = world.query_filtered::<&Sprite, With<Moon>>().single(world);
        seen[1].insert(moon.unwrap().image.id());
    }

    let art = app.world().resource::<Art>();
    assert_eq!(seen[0], [art.sun.id(), art.sun_wink.id()].into());
    assert_eq!(seen[1], [art.moon.id(), art.moon_breath.id()].into());
}
