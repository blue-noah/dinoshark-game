use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::touch::{TouchInput, TouchPhase};

use super::*;

fn app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, SoundSwitchPlugin))
        .init_resource::<Art>()
        .add_systems(Startup, spawn_camera);
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: (800, 400).into(),
                ..default()
            },
            PrimaryWindow,
        ))
        .id();
    app.world_mut().resource_mut::<Art>().sound_off = Handle::Uuid(
        bevy::asset::uuid::Uuid::from_u128(1),
        std::marker::PhantomData,
    );
    app.update();
    (app, window)
}

fn press(app: &mut App, window: Entity, key_code: KeyCode) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Character("x".into()),
            state,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }
}

fn touch(app: &mut App, window: Entity, position: Vec2) {
    for phase in [TouchPhase::Started, TouchPhase::Ended] {
        app.world_mut().write_message(TouchInput {
            phase,
            position,
            window,
            force: None,
            id: 1,
        });
        app.update();
    }
}

fn muted(app: &App) -> bool {
    app.world().resource::<Preferences>().0.muted
}

fn icon(app: &mut App) -> (Sprite, Vec3) {
    app.world_mut()
        .query_filtered::<(&Sprite, &Transform), With<SoundIcon>>()
        .single(app.world())
        .map(|(sprite, transform)| (sprite.clone(), transform.translation))
        .unwrap()
}

#[test]
fn given_the_game_when_v_or_the_icon_is_pressed_then_the_sound_goes_off_and_on() {
    let (mut app, window) = app();
    let screen = Screen::new(Vec2::new(800.0, 400.0), SafeArea::default());
    assert!(!muted(&app));

    press(&mut app, window, KeyCode::KeyV);
    assert!(muted(&app));
    touch(&mut app, window, screen.sound_button());
    assert!(!muted(&app));
    touch(&mut app, window, Vec2::new(400.0, 200.0));
    assert!(!muted(&app));
}

#[test]
fn given_m_when_pressed_then_it_switches_the_sound_only_in_the_title() {
    let (mut app, window) = app();

    press(&mut app, window, KeyCode::KeyM);
    assert!(!muted(&app), "nel gioco apre la mappa");
    app.insert_resource(TitleScreen::opening());
    press(&mut app, window, KeyCode::KeyM);

    assert!(muted(&app));
}

#[test]
fn given_the_icon_when_drawing_it_then_it_sits_top_right_faint_in_the_game_and_says_if_it_is_off() {
    let (mut app, window) = app();
    let (on, at) = icon(&mut app);
    assert!(at.x > 8.0 && at.y > 3.0, "{at}");
    assert!((on.color.alpha() - IDLE_ALPHA).abs() < 1e-6);

    press(&mut app, window, KeyCode::KeyV);
    app.insert_resource(TitleScreen::opening());
    app.update();

    let (off, _) = icon(&mut app);
    assert_ne!(on.image, off.image);
    assert!((off.color.alpha() - 1.0).abs() < 1e-6);
}
