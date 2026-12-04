use bevy::asset::AssetPlugin;
use bevy::camera::RenderTarget;
use bevy::ecs::system::RunSystemOnce;
use bevy::window::PrimaryWindow;

use crate::view::{ViewPlugin, view_height};

use super::*;

#[test]
fn given_a_full_hd_window_when_fitting_the_canvas_then_it_is_216_rows_zoomed_five_times() {
    let screen = Screen::for_window(Vec2::new(1920.0, 1080.0));

    assert_eq!(screen.canvas, UVec2::new(384, 216));
    assert_eq!(screen.zoom, 5);
    assert!((screen.view_height() - 9.0).abs() < f32::EPSILON);
    assert_eq!(screen.on_screen(), Vec2::new(1920.0, 1080.0));
}

#[test]
fn given_an_odd_window_when_fitting_the_canvas_then_its_sides_are_even_and_cover_the_window() {
    let screen = Screen::for_window(Vec2::new(1001.0, 723.0));

    assert_eq!(screen.zoom, 3);
    assert_eq!(screen.canvas % 2, UVec2::ZERO);
    assert!(screen.on_screen().x >= 1001.0 && screen.on_screen().y >= 723.0);
}

#[test]
fn given_a_tiny_window_when_fitting_the_canvas_then_it_is_never_zoomed_less_than_once() {
    let screen = Screen::for_window(Vec2::new(100.0, 50.0));

    assert_eq!(screen.zoom, 1);
    assert_eq!(screen.canvas, UVec2::new(100, 50));
}

#[test]
fn given_a_world_position_when_snapping_then_it_lands_on_the_nearest_canvas_pixel() {
    assert!((snap(1.0) - 1.0).abs() < f32::EPSILON);
    assert!((snap(1.0 + 0.4 / PIXELS_PER_TILE) - 1.0).abs() < 1e-6);
    assert!((snap(1.0 + 0.6 / PIXELS_PER_TILE) - (1.0 + 1.0 / PIXELS_PER_TILE)).abs() < 1e-6);
    assert!((snap(-0.3) + 7.0 / PIXELS_PER_TILE).abs() < 1e-6);
}

#[test]
fn given_a_size_when_making_the_canvas_then_it_is_a_sharp_render_target() {
    let image = canvas_image(UVec2::new(40, 20));

    assert_eq!((image.width(), image.height()), (40, 20));
    assert_eq!(image.sampler, ImageSampler::nearest());
}

#[test]
fn given_a_view_height_when_making_the_projection_then_the_camera_shows_that_many_tiles() {
    assert!((view_height(&game_projection(9.5)) - 9.5).abs() < f32::EPSILON);
}

fn app(window: (u32, u32)) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ViewPlugin,
        PixelPlugin,
    ))
    .init_asset::<Image>()
    .init_resource::<crate::art::Art>();
    app.world_mut().spawn((
        Window {
            resolution: window.into(),
            ..default()
        },
        PrimaryWindow,
    ));
    app.update();
    app
}

fn canvas_size(app: &App) -> UVec2 {
    let handle = app.world().resource::<CanvasImage>().0.clone();
    let image = app
        .world()
        .resource::<Assets<Image>>()
        .get(&handle)
        .unwrap();
    UVec2::new(image.width(), image.height())
}

#[test]
fn given_the_game_starting_when_the_canvas_is_set_up_then_the_game_camera_draws_on_it_and_the_screen_shows_it()
 {
    let mut app = app((1280, 720));

    let screen = *app.world().resource::<Screen>();
    assert_eq!(screen, Screen::for_window(Vec2::new(1280.0, 720.0)));
    assert_eq!(canvas_size(&app), screen.canvas);
    let handle = app.world().resource::<CanvasImage>().0.clone();
    let (target, camera, projection) = app
        .world_mut()
        .query_filtered::<(&RenderTarget, &Camera, &Projection), With<GameCamera>>()
        .single(app.world())
        .unwrap();
    assert!(matches!(target, RenderTarget::Image(image) if image.handle == handle));
    assert_eq!(camera.order, -1);
    assert!((view_height(projection) - screen.view_height()).abs() < f32::EPSILON);
    let canvas = app
        .world_mut()
        .query_filtered::<&Sprite, With<Canvas>>()
        .single(app.world())
        .unwrap();
    assert_eq!(canvas.image, handle);
    assert_eq!(canvas.custom_size, Some(screen.on_screen()));
    let screens = app
        .world_mut()
        .query_filtered::<(), With<ScreenCamera>>()
        .iter(app.world())
        .count();
    assert_eq!(screens, 1);
}

#[test]
fn given_a_resized_window_when_a_frame_goes_by_then_the_canvas_follows_it() {
    let mut app = app((1280, 720));
    let mut window = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>()
        .single_mut(app.world_mut())
        .unwrap();
    window.resolution.set(800.0, 1000.0);

    app.update();

    let fitted = Screen::for_window(Vec2::new(800.0, 1000.0));
    assert_eq!(*app.world().resource::<Screen>(), fitted);
    assert_eq!(canvas_size(&app), fitted.canvas);
}

#[test]
fn given_the_canvas_image_gone_when_the_window_is_resized_then_nothing_breaks() {
    let mut app = app((1280, 720));
    let handle = app.world().resource::<CanvasImage>().0.clone();
    app.world_mut()
        .resource_mut::<Assets<Image>>()
        .remove(&handle);
    let mut window = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>()
        .single_mut(app.world_mut())
        .unwrap();
    window.resolution.set(640.0, 480.0);

    app.update();

    assert_eq!(
        *app.world().resource::<Screen>(),
        Screen::for_window(Vec2::new(640.0, 480.0))
    );
}

#[test]
fn given_sprites_between_pixels_when_a_frame_is_drawn_then_they_sit_on_the_canvas_grid() {
    let mut app = app((1280, 720));
    let half_pixel = 0.5 / PIXELS_PER_TILE;
    let sprite = app
        .world_mut()
        .spawn((
            Sprite::default(),
            GlobalTransform::from_xyz(1.0 + half_pixel * 0.8, 2.0 + half_pixel * 1.2, 3.0),
        ))
        .id();
    let canvas = app
        .world_mut()
        .query_filtered::<Entity, With<Canvas>>()
        .single(app.world())
        .unwrap();
    app.world_mut()
        .entity_mut(canvas)
        .insert(GlobalTransform::from_xyz(0.3, 0.3, 0.0));

    app.world_mut().run_system_once(snap_to_pixels).unwrap();

    let snapped = app
        .world()
        .get::<GlobalTransform>(sprite)
        .unwrap()
        .translation();
    assert!((snapped.x - 1.0).abs() < 1e-6);
    assert!((snapped.y - (2.0 + 1.0 / PIXELS_PER_TILE)).abs() < 1e-6);
    assert!((snapped.z - 3.0).abs() < f32::EPSILON);
    let screen = app
        .world()
        .get::<GlobalTransform>(canvas)
        .unwrap()
        .translation();
    assert!((screen.x - 0.3).abs() < f32::EPSILON);
}

#[test]
fn given_a_window_that_stays_the_same_when_frames_go_by_then_the_canvas_is_left_alone() {
    let mut app = app((1280, 720));
    let before = *app.world().resource::<Screen>();

    app.update();

    assert_eq!(*app.world().resource::<Screen>(), before);
    assert_eq!(canvas_size(&app), before.canvas);
}

#[test]
fn given_a_camera_that_is_not_orthographic_when_measuring_the_view_then_it_is_the_usual_height() {
    assert!((view_height(&Projection::default()) - crate::view::VIEW_HEIGHT).abs() < f32::EPSILON);
}
