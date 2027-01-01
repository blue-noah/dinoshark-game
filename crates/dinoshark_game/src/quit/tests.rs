use std::path::Path;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::window::PrimaryWindow;

use super::*;
use crate::day::{DayPlugin, Paused};
use crate::drawing::DrawingPlugin;
use crate::input::InputPlugin;
use crate::map::{WorldMap, WorldMapPlugin};
use crate::title::{Phase, TitlePlugin, TitleScreen};
use crate::touch::{SafeArea, TouchControlsPlugin};

const SCREEN: Vec2 = Vec2::new(800.0, 400.0);

fn screen() -> Screen {
    Screen::new(SCREEN, SafeArea::default())
}

/// Il punto dello schermo al centro di `words`.
fn point(words: Words) -> Vec2 {
    let at = words.area().center();
    Vec2::new(at.x, -at.y) / screen().tiles_per_point() + SCREEN / 2.0
}

fn keys(key: KeyCode) -> ButtonInput<KeyCode> {
    let mut keys = ButtonInput::default();
    keys.press(key);
    keys
}

#[test]
fn given_the_question_when_answering_then_only_yes_leaves() {
    let screen = screen();
    for (key, expected) in [
        (KeyCode::KeyY, Some(Answer::Leave)),
        (KeyCode::KeyN, Some(Answer::Stay)),
        (KeyCode::Escape, Some(Answer::Stay)),
        (KeyCode::KeyQ, None),
        (KeyCode::Space, None),
        (KeyCode::Enter, None),
    ] {
        assert_eq!(answer(&keys(key), &[], &screen), expected, "{key:?}");
    }
    let none = ButtonInput::default();
    let tapped = |words| answer(&none, &[point(words)], &screen);
    assert_eq!(tapped(Words::Yes), Some(Answer::Leave));
    assert_eq!(tapped(Words::No), Some(Answer::Stay));
    assert_eq!(answer(&none, &[Vec2::ZERO], &screen), Some(Answer::Stay));
}

#[test]
fn given_the_drawings_when_measuring_them_then_they_are_as_big_as_the_question_thinks() {
    for words in Words::ALL {
        let (name, size) = words.drawing();
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(title_path(name));
        let text = std::fs::read_to_string(file).unwrap();
        let expected = format!("viewBox=\"0 0 {} {}\"", size.x, size.y);
        assert!(text.contains(&expected), "{name}: {expected}");
    }
    let [quit, yes, no] = Words::ALL.map(Words::area);
    assert!(yes.max.x < no.min.x && quit.min.y > yes.max.y);
}

fn app(title: TitleScreen) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::input::InputPlugin,
        DrawingPlugin,
        DayPlugin,
        InputPlugin,
        TouchControlsPlugin,
        WorldMapPlugin,
        TitlePlugin,
        QuitPlugin,
    ))
    .init_asset::<Image>()
    .init_resource::<crate::art::Art>()
    .insert_resource(title)
    .add_message::<crate::sound::Chime>()
    .add_systems(Startup, spawn_camera);
    let window = Window {
        resolution: (800, 400).into(),
        ..default()
    };
    let window = app.world_mut().spawn((window, PrimaryWindow)).id();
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

fn exits(app: &mut App) -> Vec<AppExit> {
    app.world_mut()
        .resource_mut::<Messages<AppExit>>()
        .drain()
        .collect()
}

fn shown(app: &mut App) -> bool {
    let mut roots = app
        .world_mut()
        .query_filtered::<&Visibility, With<QuestionRoot>>();
    *roots.single(app.world()).unwrap() == Visibility::Inherited
}

#[test]
fn given_the_game_when_q_is_pressed_then_it_waits_and_asks_and_leaves_only_with_y() {
    let (mut app, window) = app(TitleScreen::default());
    assert!(!shown(&mut app));

    press(&mut app, window, KeyCode::KeyQ);
    assert!(shown(&mut app));
    assert!(app.world().resource::<Paused>().0);
    press(&mut app, window, KeyCode::Space);
    assert!(shown(&mut app), "la barra non risponde");
    assert_eq!(exits(&mut app), []);
    press(&mut app, window, KeyCode::KeyY);

    assert_eq!(exits(&mut app), [AppExit::Success]);
}

#[test]
fn given_the_question_when_saying_no_then_the_game_goes_on_from_where_it_was() {
    let (mut app, window) = app(TitleScreen::default());

    for no in [KeyCode::KeyN, KeyCode::Escape] {
        press(&mut app, window, KeyCode::KeyQ);
        press(&mut app, window, KeyCode::KeyM);
        assert!(!app.world().resource::<WorldMap>().open, "la mappa aspetta");
        press(&mut app, window, no);

        assert!(!shown(&mut app));
        assert!(!app.world().resource::<Paused>().0);
        assert_eq!(
            app.world().resource::<TitleScreen>().phase,
            Phase::Gone,
            "{no:?} chiude solo la domanda"
        );
    }
    assert_eq!(exits(&mut app), []);
}

#[test]
fn given_the_map_open_when_asking_and_saying_no_then_the_map_is_still_open() {
    let (mut app, window) = app(TitleScreen::default());
    press(&mut app, window, KeyCode::KeyM);

    press(&mut app, window, KeyCode::KeyQ);
    press(&mut app, window, KeyCode::Escape);

    assert!(app.world().resource::<WorldMap>().open);
}

#[test]
fn given_the_title_when_asking_then_the_space_bar_does_not_start_the_game() {
    let mut title = TitleScreen::default();
    title.phase = Phase::Open(1.0);
    let (mut app, window) = app(title);

    press(&mut app, window, KeyCode::KeyQ);
    press(&mut app, window, KeyCode::Space);

    assert!(shown(&mut app));
    let phase = app.world().resource::<TitleScreen>().phase;
    assert!(matches!(phase, Phase::Open(_)), "{phase:?}");
}
