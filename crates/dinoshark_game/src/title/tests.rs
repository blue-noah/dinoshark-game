use std::time::{Duration, Instant};

use bevy::asset::{AssetPlugin, LoadState};
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;

use super::*;
use crate::day::{DayPlugin, Paused};
use crate::drawing::DrawingPlugin;
use crate::input::InputPlugin;
use crate::living::{Living, drawn};
use crate::map::{WorldMap, WorldMapPlugin};
use crate::sound::{Music, SoundPlugin};
use crate::sound_switch::{Preferences, SoundIcon, SoundSwitchPlugin};
use crate::touch::{SafeArea, TouchControlsPlugin};
use scene::{Piece, Side, TitleRoot};
use shine::Shine;

const SCREEN: Screen = Screen {
    size: Vec2::new(800.0, 400.0),
    safe: SafeArea {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    },
};
const STILL: Intent = Intent {
    horizontal: Horizontal::Still,
    jump: false,
};
const LEFT: Intent = Intent {
    horizontal: Horizontal::Left,
    jump: false,
};
const RIGHT: Intent = Intent {
    horizontal: Horizontal::Right,
    jump: false,
};
const JUMP: Intent = Intent {
    horizontal: Horizontal::Still,
    jump: true,
};

fn open() -> TitleScreen {
    TitleScreen {
        phase: Phase::Open(1.0),
        ..TitleScreen::default()
    }
}

fn tap(point: Vec2) -> Presses {
    Presses {
        taps: vec![point],
        ..Presses::default()
    }
}

/// Il punto dello schermo sulla freccia `side`.
fn arrow_point(side: Side) -> Vec2 {
    let stage = scene::Stage::new(&SCREEN);
    let at = scene::look(Piece::Arrow(side), &open(), 0.0, stage).at;
    Vec2::new(at.x, -at.y) / SCREEN.tiles_per_point() + SCREEN.size / 2.0
}

#[test]
fn given_the_title_when_pressing_right_and_left_then_the_difficulty_changes_once_per_press() {
    let mut title = open();
    let none = Presses::default();
    assert_eq!(title.difficulty, Difficulty::Easy);

    assert!(!title.steer(&none, &SCREEN, RIGHT));
    assert!(!title.steer(&none, &SCREEN, RIGHT));
    assert_eq!(
        title.difficulty,
        Difficulty::Normal,
        "tenere premuto non conta"
    );
    title.steer(&none, &SCREEN, LEFT);
    assert_eq!(title.difficulty, Difficulty::Easy);
    assert!(title.is_up());
}

#[test]
fn given_the_title_when_tapping_the_arrows_then_the_difficulty_changes_and_the_game_does_not_start()
{
    let mut title = open();

    assert!(!title.steer(&tap(arrow_point(Side::Right)), &SCREEN, STILL));
    assert_eq!(title.difficulty, Difficulty::Normal);
    assert!(!title.steer(&tap(arrow_point(Side::Left)), &SCREEN, STILL));
    assert_eq!(title.difficulty, Difficulty::Easy);
}

#[test]
fn given_the_title_when_jumping_or_tapping_anywhere_else_then_the_game_starts_with_that_difficulty()
{
    let mut title = open();
    title.difficulty = Difficulty::Hard;
    assert!(title.steer(&Presses::default(), &SCREEN, JUMP));
    assert_eq!(title.phase, Phase::Waiting(0.0));
    assert_eq!(title.difficulty, Difficulty::Hard);

    for point in [Vec2::new(5.0, 5.0), SCREEN.size / 2.0, SCREEN.map_button()] {
        assert!(open().steer(&tap(point), &SCREEN, STILL), "{point}");
    }
}

#[test]
fn given_the_title_when_tapping_the_sound_icon_then_the_game_does_not_start() {
    let mut title = open();

    assert!(!title.steer(&tap(SCREEN.sound_button()), &SCREEN, STILL));

    assert_eq!(title, open());
}

#[test]
fn given_the_jump_held_since_before_when_the_title_opens_then_it_starts_only_when_pressed_again() {
    let mut title = TitleScreen::opening();
    let none = Presses::default();
    assert!(!title.steer(&none, &SCREEN, JUMP), "si sta caricando");
    title.advance(0.1, true);

    assert!(!title.steer(&none, &SCREEN, JUMP));
    assert!(!title.steer(&none, &SCREEN, STILL));
    assert!(title.steer(&none, &SCREEN, JUMP));
    title.steer(&none, &SCREEN, STILL);
    assert!(!title.steer(&none, &SCREEN, JUMP), "si comincia una volta");
}

#[test]
fn given_the_title_when_time_passes_then_the_veil_uncovers_it_and_then_covers_it_to_uncover_the_game()
 {
    let mut title = TitleScreen::opening();
    title.advance(5.0, false);
    assert_eq!(title.phase, Phase::Loading, "aspetta i disegni");
    assert!((title.veil() - 1.0).abs() < 1e-6);
    assert!(title.shows_scene() && title.has_music());

    title.advance(0.1, true);
    assert_eq!(title.phase, Phase::Open(0.0));
    title.advance(VEIL_SECONDS / 2.0, true);
    assert!((title.veil() - 0.5).abs() < 1e-5);
    title.advance(VEIL_SECONDS, true);
    assert!(title.veil().abs() < 1e-6);
    assert!(title.has_music());

    title.phase = Phase::Waiting(0.0);
    title.advance(5.0, false);
    assert_eq!(title.phase, Phase::Waiting(5.0), "aspetta la giornata");
    assert!(title.veil().abs() < 1e-6);
    assert!(title.shows_scene() && title.has_music());
    title.advance(0.1, true);
    assert_eq!(title.phase, Phase::Leaving(0.0));
    assert!(title.veil().abs() < 1e-6);
    assert!(title.shows_scene() && !title.has_music());
    title.advance(VEIL_SECONDS, true);
    assert!((title.veil() - 1.0).abs() < 1e-5);
    assert!(!title.shows_scene() && title.is_up());
    title.advance(VEIL_SECONDS / 2.0, true);
    assert!((title.veil() - 0.5).abs() < 1e-5);
    title.advance(VEIL_SECONDS, true);

    assert_eq!(title.phase, Phase::Gone);
    assert!(!title.is_up() && !title.shows_scene());
    assert!(title.veil().abs() < 1e-6);
    title.advance(1.0, true);
    assert_eq!(title.phase, Phase::Gone);
}

/// Un'App con il gioco che serve al titolo; ogni fotogramma dura un decimo di secondo.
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
        SoundPlugin,
        SoundSwitchPlugin,
        TitlePlugin,
    ))
    .init_asset::<Image>()
    .init_resource::<crate::art::Art>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .insert_resource(title)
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
    app.update();
    (app, window)
}

/// Come [`app`], con i disegni arrivati e il velo già andato.
fn open_app() -> (App, Entity) {
    let (mut app, window) = app(TitleScreen::opening());
    wait_for_scene(&mut app);
    (app, window)
}

/// Aspetta che arrivino i disegni e che il velo se ne vada.
fn wait_for_scene(app: &mut App) {
    let deadline = Instant::now() + Duration::from_mins(1);
    while !matches!(title(app).phase, Phase::Open(_)) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }
    for _ in 0..6 {
        app.update();
    }
    assert!(matches!(title(app).phase, Phase::Open(_)));
}

fn title(app: &App) -> TitleScreen {
    *app.world().resource::<TitleScreen>()
}

fn count<T: Component>(app: &mut App) -> usize {
    app.world_mut().query::<&T>().iter(app.world()).count()
}

fn key(app: &mut App, window: Entity, key_code: KeyCode, state: ButtonState) {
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

fn press(app: &mut App, window: Entity, key_code: KeyCode) {
    key(app, window, key_code, ButtonState::Pressed);
    key(app, window, key_code, ButtonState::Released);
}

#[test]
fn given_no_title_asked_when_the_game_starts_then_there_is_no_scene_and_the_day_goes_on() {
    let (mut app, _) = app(TitleScreen::default());

    assert_eq!(count::<TitleRoot>(&mut app), 0);
    assert_eq!(count::<Music>(&mut app), 0);
    assert!(!app.world().resource::<Paused>().0);
    assert_eq!(
        app.world().resource::<TitleArt>().letters,
        [] as [[Handle<Image>; 3]; 0]
    );
}

#[test]
fn given_the_title_when_the_drawings_arrive_then_the_scene_shows_with_its_music_and_the_day_waits()
{
    let (mut app, _) = open_app();

    let art = app.world().resource::<TitleArt>().clone();
    let server = app.world().resource::<AssetServer>();
    for image in art
        .letters
        .iter()
        .flatten()
        .chain(&art.words)
        .chain([&art.start, &art.fern])
    {
        assert!(
            matches!(server.load_state(image), LoadState::Loaded),
            "{:?}",
            image.path()
        );
    }
    assert_eq!(count::<Piece>(&mut app), Piece::all().len());
    assert_eq!(count::<Shine>(&mut app), art::LETTERS + 1);
    assert_eq!(plants(&mut app), [Visibility::Inherited; 4]);
    let pieces = 2 * (drawn::TITLE_PALM.len() + drawn::TITLE_FERN.len());
    assert_eq!(count::<Living>(&mut app), pieces);
    assert_eq!(count::<Music>(&mut app), 1);
    assert!(app.world().resource::<Paused>().0);
}

#[test]
fn given_the_title_when_choosing_the_difficulty_and_jumping_then_the_scene_goes_and_the_day_starts()
{
    let (mut app, window) = open_app();
    let word = |app: &mut App| {
        app.world_mut()
            .query::<(&Piece, &Sprite)>()
            .iter(app.world())
            .find(|(piece, _)| **piece == Piece::Word)
            .map(|(_, sprite)| sprite.image.clone())
            .unwrap()
    };
    let easy = word(&mut app);

    press(&mut app, window, KeyCode::ArrowRight);
    assert_ne!(word(&mut app), easy);
    assert_eq!(app.world().resource::<Challenge>().0, Difficulty::Easy);
    press(&mut app, window, KeyCode::Space);

    assert_eq!(app.world().resource::<Challenge>().0, Difficulty::Normal);
    assert_eq!(count::<Music>(&mut app), 0);
    for _ in 0..4 {
        app.update();
    }
    assert_eq!(count::<Piece>(&mut app), 1, "resta solo il velo");
    assert!(app.world().resource::<Paused>().0);
    for _ in 0..6 {
        app.update();
    }
    assert_eq!(count::<TitleRoot>(&mut app), 0);
    assert_eq!(count::<Piece>(&mut app), 0);
    assert!(!app.world().resource::<Paused>().0);
    assert_eq!(
        app.world().resource::<TitleArt>().letters,
        [] as [[Handle<Image>; 3]; 0]
    );
}

#[test]
fn given_the_game_when_asking_for_the_title_then_the_veil_covers_it_before_the_scene_shows() {
    let mut title = TitleScreen {
        phase: Phase::Returning(0.0),
        ..TitleScreen::default()
    };
    assert!(title.is_up() && title.has_music() && !title.shows_scene());
    assert!(title.veil() < 0.01);

    title.advance(VEIL_SECONDS / 2.0, true);
    assert!((title.veil() - 0.5).abs() < 0.01);
    title.advance(VEIL_SECONDS, true);

    assert_eq!(title.phase, Phase::Loading);
    assert!(title.shows_scene());
}

/// Se si vedono le due palme e le due felci, che non hanno uno sprite solo.
fn plants(app: &mut App) -> Vec<Visibility> {
    app.world_mut()
        .query_filtered::<&Visibility, (With<Piece>, Without<Sprite>)>()
        .iter(app.world())
        .copied()
        .collect()
}

/// Si comincia dal titolo, e si aspetta che se ne vada.
fn start_playing(app: &mut App, window: Entity) {
    press(app, window, KeyCode::Space);
    for _ in 0..10 {
        app.update();
    }
    assert_eq!(title(app).phase, Phase::Gone);
}

#[test]
fn given_the_game_when_escape_is_pressed_then_the_title_comes_back_and_starts_again() {
    let (mut app, window) = open_app();
    press(&mut app, window, KeyCode::ArrowRight);
    start_playing(&mut app, window);

    key(&mut app, window, KeyCode::Escape, ButtonState::Pressed);
    assert!(matches!(title(&app).phase, Phase::Returning(_)));
    assert!(app.world().resource::<Paused>().0);
    assert_eq!(count::<Piece>(&mut app), Piece::all().len());
    let seen = app
        .world_mut()
        .query::<(&Piece, &Sprite)>()
        .iter(app.world())
        .filter(|(piece, sprite)| **piece != Piece::Veil && sprite.color.alpha() > 0.0)
        .count();
    assert_eq!(seen, 0, "sotto il velo si vede ancora il gioco");
    assert_eq!(plants(&mut app), [Visibility::Hidden; 4]);
    key(&mut app, window, KeyCode::Escape, ButtonState::Released);
    wait_for_scene(&mut app);

    assert_eq!(count::<TitleRoot>(&mut app), 1);
    assert_eq!(count::<Music>(&mut app), 1);
    assert_eq!(title(&app).difficulty, Difficulty::Normal);
    start_playing(&mut app, window);
    assert_eq!(count::<TitleRoot>(&mut app), 0);
    assert!(!app.world().resource::<Paused>().0);
}

#[test]
fn given_the_map_open_when_escape_is_pressed_then_only_the_map_closes() {
    let (mut app, window) = open_app();
    start_playing(&mut app, window);
    press(&mut app, window, KeyCode::KeyM);
    assert!(app.world().resource::<WorldMap>().open);

    press(&mut app, window, KeyCode::Escape);

    assert!(!app.world().resource::<WorldMap>().open);
    assert_eq!(title(&app).phase, Phase::Gone);
}

#[test]
fn given_the_title_when_escape_is_pressed_then_it_stays() {
    let (mut app, window) = open_app();

    press(&mut app, window, KeyCode::Escape);

    assert!(matches!(title(&app).phase, Phase::Open(_)));
    assert_eq!(count::<TitleRoot>(&mut app), 1);
}

#[test]
fn given_the_title_when_tapping_where_the_map_button_is_then_the_game_starts_and_the_map_stays_closed()
 {
    let (mut app, window) = open_app();

    app.world_mut().write_message(TouchInput {
        phase: TouchPhase::Started,
        position: SCREEN.map_button(),
        window,
        force: None,
        id: 1,
    });
    app.update();
    app.update();

    assert!(matches!(title(&app).phase, Phase::Leaving(_)));
    assert!(!app.world().resource::<WorldMap>().open);
}

#[test]
fn given_the_title_when_m_is_pressed_then_the_music_stops_and_starts_again_and_the_map_stays_closed()
 {
    let (mut app, window) = open_app();

    press(&mut app, window, KeyCode::KeyM);
    assert!(app.world().resource::<Preferences>().0.muted);
    assert_eq!(count::<Music>(&mut app), 0);
    assert!(!app.world().resource::<WorldMap>().open);
    press(&mut app, window, KeyCode::KeyM);

    assert_eq!(count::<Music>(&mut app), 1);
    assert_eq!(count::<SoundIcon>(&mut app), 1);
    assert!(matches!(title(&app).phase, Phase::Open(_)));
}

#[test]
fn given_the_title_when_seconds_pass_then_the_shine_crosses_it_and_hides_between_one_pass_and_the_next()
 {
    let (mut app, _) = open_app();
    let (mut lit, mut dark) = (0, 0);

    for _ in 0..50 {
        app.update();
        let shining = app
            .world_mut()
            .query_filtered::<&Visibility, With<Shine>>()
            .iter(app.world())
            .filter(|visibility| **visibility == Visibility::Inherited)
            .count();
        assert!(shining <= 5, "la striscia è stretta: {shining}");
        if shining > 0 {
            lit += 1;
        } else {
            dark += 1;
        }
    }

    assert!(lit >= 8, "{lit}");
    assert!(dark >= 25, "{dark}");
}

#[test]
fn given_shapes_and_colors_already_there_when_adding_the_title_then_they_are_kept() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<ColorMaterial>();
    let shape = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(shine::band());

    app.add_plugins(TitlePlugin);

    assert!(app.world().resource::<Assets<Mesh>>().contains(&shape));
}
