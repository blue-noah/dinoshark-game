use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadSettings, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::touch::{TouchInput, TouchPhase};
use dinoshark_core::DAYS_PER_WORLD;

use super::*;
use crate::day::DayPlugin;
use crate::input::InputPlugin;
use crate::touch::{SafeArea, TouchControlsPlugin};

/// Uno schermo senza margini, come una finestra sul computer.
const PLAIN: Screen = Screen {
    size: Vec2::new(800.0, 400.0),
    safe: SafeArea {
        left: 0.0,
        right: 0.0,
        top: 0.0,
        bottom: 0.0,
    },
};

/// Un iPhone in orizzontale: la tacca a sinistra e la barra della Home in basso.
const PHONE: Screen = Screen {
    size: Vec2::new(844.0, 390.0),
    safe: SafeArea {
        left: 47.0,
        right: 47.0,
        top: 0.0,
        bottom: 21.0,
    },
};

const STILL: Intent = Intent {
    horizontal: Horizontal::Still,
    jump: false,
};
const RIGHT: Intent = Intent {
    horizontal: Horizontal::Right,
    jump: false,
};
const LEFT: Intent = Intent {
    horizontal: Horizontal::Left,
    jump: false,
};
const JUMP: Intent = Intent {
    horizontal: Horizontal::Still,
    jump: true,
};

fn open_on(world: u32) -> WorldMap {
    let mut map = WorldMap::default();
    map.open_on(world, STILL);
    map
}

fn tap(point: Vec2) -> Presses {
    Presses {
        taps: vec![point],
        ..Presses::default()
    }
}

#[test]
fn given_any_screen_when_placing_the_islands_then_they_go_left_to_right_inside_the_safe_screen_up_and_down()
 {
    for screen in [PLAIN, PHONE] {
        let size = island_size(&screen);
        let islands: Vec<Vec2> = (0..WORLDS).map(|world| island(&screen, world)).collect();

        assert!(size <= screen.size.y * 0.3);
        for pair in islands.windows(2) {
            assert!(pair[0].x < pair[1].x);
            assert!((pair[0].y - pair[1].y).abs() > size * 0.5, "{pair:?}");
        }
        for center in islands {
            assert!(center.x - size / 2.0 >= screen.safe.left);
            assert!(center.x + size / 2.0 <= screen.size.x - screen.safe.right);
            assert!(center.y - size / 2.0 >= screen.safe.top);
            assert!(center.y + size / 2.0 <= screen.size.y - screen.safe.bottom);
        }
    }
}

#[test]
fn given_a_narrow_or_a_wide_screen_when_sizing_the_islands_then_the_shorter_side_decides() {
    let wide = Screen {
        size: Vec2::new(1600.0, 400.0),
        ..PLAIN
    };

    assert!((island_size(&PLAIN) - 800.0 / 7.1 * 0.98).abs() < 1e-3);
    assert!((island_size(&wide) - 120.0).abs() < 1e-3);
}

#[test]
fn given_a_tap_when_looking_for_an_island_then_only_a_tap_on_one_finds_its_world() {
    for world in 0..WORLDS {
        let center = island(&PHONE, world);
        let edge = center + Vec2::new(island_size(&PHONE) / 2.0 - 0.5, 0.0);

        assert_eq!(island_at(&PHONE, center), Some(world));
        assert_eq!(island_at(&PHONE, edge), Some(world));
    }
    assert_eq!(island_at(&PHONE, Vec2::new(5.0, 5.0)), None);
    assert_eq!(island_at(&PHONE, Vec2::new(800.0, 380.0)), None);
}

#[test]
fn given_the_path_when_placing_its_dots_then_they_sit_evenly_between_one_island_and_the_next() {
    let first = island(&PLAIN, 0);
    let second = island(&PLAIN, 1);

    let earth = Vec2::new(0.0, island_size(&PLAIN) * 0.25);
    let near = |dot: Vec2, wanted: Vec2| assert!(dot.distance(wanted) < 1e-2, "{dot} {wanted}");

    near(dot(&PLAIN, 0), first.lerp(second, 0.4) + earth);
    near(dot(&PLAIN, 1), first.lerp(second, 0.5) + earth);
    near(dot(&PLAIN, 2), first.lerp(second, 0.6) + earth);
    near(
        dot(&PLAIN, DOTS - 1),
        island(&PLAIN, WORLDS - 2).lerp(island(&PLAIN, WORLDS - 1), 0.6) + earth,
    );
}

#[test]
fn given_the_map_open_when_pressing_right_and_left_then_the_dinoshark_moves_one_island_per_press() {
    let mut map = open_on(2);

    assert_eq!(map.steer(RIGHT), None);
    assert_eq!(map.selected, 3);
    assert_eq!(map.steer(RIGHT), None);
    assert_eq!(map.selected, 3, "tenere premuto non conta");
    map.steer(STILL);
    map.steer(RIGHT);
    assert_eq!(map.selected, 4);
    map.steer(LEFT);
    assert_eq!(map.selected, 3);
}

#[test]
fn given_the_first_or_last_island_when_pressing_past_it_then_the_dinoshark_stays() {
    let mut first = open_on(0);
    first.steer(LEFT);
    assert_eq!(first.selected, 0);

    let mut last = open_on(RAINBOW_WORLD + 3);
    assert_eq!(last.selected, RAINBOW_WORLD);
    last.steer(RIGHT);
    assert_eq!(last.selected, RAINBOW_WORLD);
}

#[test]
fn given_the_map_open_when_pressing_jump_then_the_island_under_the_dinoshark_is_chosen() {
    let mut map = open_on(4);

    assert_eq!(map.steer(JUMP), Some(4));
    assert_eq!(map.steer(JUMP), None, "tenere premuto non sceglie di nuovo");
}

#[test]
fn given_jump_held_while_opening_when_steering_then_nothing_is_chosen_until_it_is_pressed_again() {
    let mut map = WorldMap::default();
    map.open_on(1, JUMP);

    assert_eq!(map.steer(JUMP), None);
    assert_eq!(map.steer(STILL), None);
    assert_eq!(map.steer(JUMP), Some(1));
}

#[test]
fn given_the_map_closed_when_the_toggle_or_the_button_is_pressed_then_it_opens_on_the_world_in_progress()
 {
    for presses in [
        Presses {
            toggle: true,
            ..Presses::default()
        },
        tap(PLAIN.map_button()),
    ] {
        let mut map = WorldMap::default();

        assert_eq!(map.update(&presses, &PLAIN, 3, STILL), None);

        assert!(map.open);
        assert_eq!(map.selected, 3);
    }
}

#[test]
fn given_the_map_closed_when_tapping_elsewhere_or_closing_then_it_stays_closed() {
    for presses in [
        tap(island(&PLAIN, 2)),
        Presses {
            close: true,
            ..Presses::default()
        },
        Presses::default(),
    ] {
        let mut map = WorldMap::default();

        assert_eq!(map.update(&presses, &PLAIN, 0, JUMP), None);

        assert_eq!(map, WorldMap::default());
    }
}

#[test]
fn given_the_map_open_when_the_toggle_the_button_or_escape_is_pressed_then_it_closes_without_choosing()
 {
    for presses in [
        Presses {
            toggle: true,
            ..Presses::default()
        },
        Presses {
            close: true,
            ..Presses::default()
        },
        tap(PLAIN.map_button()),
    ] {
        let mut map = open_on(2);

        assert_eq!(map.update(&presses, &PLAIN, 2, JUMP), None);

        assert!(!map.open);
    }
}

#[test]
fn given_the_map_open_when_tapping_an_island_then_its_world_is_chosen_and_the_map_closes() {
    let mut map = open_on(0);

    let chosen = map.update(&tap(island(&PLAIN, 5)), &PLAIN, 0, STILL);

    assert_eq!(chosen, Some(5));
    assert!(!map.open);
}

#[test]
fn given_the_map_open_when_steering_and_jumping_then_the_world_is_chosen_and_the_map_closes() {
    let mut map = open_on(0);
    let nothing = Presses::default();

    assert_eq!(map.update(&nothing, &PLAIN, 0, RIGHT), None);
    assert!(map.open);
    assert_eq!(
        map.update(&tap(Vec2::new(5.0, 380.0)), &PLAIN, 0, JUMP),
        Some(1)
    );
    assert!(!map.open);
}

#[test]
fn given_some_plates_lit_when_drawing_the_stars_then_finished_worlds_have_one_and_the_rainbow_needs_all()
 {
    let some = Progress::from_days_completed(2 * DAYS_PER_WORLD);
    let all = Progress::from_days_completed(6 * DAYS_PER_WORLD);

    let stars: Vec<bool> = (0..WORLDS).map(|world| has_star(some, world)).collect();

    assert_eq!(stars, [true, true, false, false, false, false, false]);
    assert!(has_star(all, RAINBOW_WORLD));
}

#[test]
fn given_the_map_open_when_drawing_it_then_the_chosen_island_is_bigger_with_the_dinoshark_by_its_door()
 {
    let map = open_on(2);
    let progress = Progress::from_days_completed(DAYS_PER_WORLD);
    let size = island_size(&PLAIN);
    let look = |part| look(part, &map, progress, &PLAIN);

    assert_eq!(look(MapPart::Island(2)).size, size * SELECTED_SCALE);
    assert_eq!(look(MapPart::Island(3)).size, size);
    assert_eq!(look(MapPart::Island(3)).center, island(&PLAIN, 3));
    let dinoshark = look(MapPart::Dinoshark);
    let nose = dinoshark.center.x + dinoshark.size * MapPart::Dinoshark.shape().x / 2.0;
    assert!(nose < island(&PLAIN, 2).x);
    assert!(nose > island(&PLAIN, 2).x - size / 2.0);
    assert!(look(MapPart::Star(0)).shown);
    assert!(!look(MapPart::Star(1)).shown);
    assert!(look(MapPart::Star(1)).center.y < island(&PLAIN, 1).y);
    assert_eq!(look(MapPart::Dot(0)).center, dot(&PLAIN, 0));
    assert!(look(MapPart::Dot(0)).size < size);
    assert_eq!(look(MapPart::Veil).center, PLAIN.size / 2.0);
    assert!(look(MapPart::Veil).size >= PLAIN.size.max_element() * 2.0);
    assert_eq!(look(MapPart::Button).center, PLAIN.map_button());
    assert_eq!(look(MapPart::Button).size, MAP_BUTTON_SIZE);
}

fn app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::input::InputPlugin,
        DayPlugin,
        InputPlugin,
        TouchControlsPlugin,
        WorldMapPlugin,
    ))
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
    app.update();
    (app, window)
}

fn key(app: &mut App, window: Entity, key_code: KeyCode, logical_key: Key, state: ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key,
        state,
        text: None,
        repeat: false,
        window,
    });
    app.update();
}

fn press_key(app: &mut App, window: Entity, key_code: KeyCode, logical_key: Key) {
    key(
        app,
        window,
        key_code,
        logical_key.clone(),
        ButtonState::Pressed,
    );
    key(app, window, key_code, logical_key, ButtonState::Released);
}

fn press_m(app: &mut App, window: Entity) {
    press_key(app, window, KeyCode::KeyM, Key::Character("m".into()));
}

fn map(app: &App) -> WorldMap {
    *app.world().resource::<WorldMap>()
}

fn chosen(app: &App) -> Vec<WorldChosen> {
    let messages = app.world().resource::<Messages<WorldChosen>>();
    messages.get_cursor().read(messages).copied().collect()
}

fn drawn(app: &mut App, part: MapPart) -> (Vec3, Vec2, Visibility) {
    let (_, sprite, transform, visibility) = app
        .world_mut()
        .query::<(&MapPart, &Sprite, &Transform, &Visibility)>()
        .iter(app.world())
        .find(|(candidate, ..)| **candidate == part)
        .unwrap();
    (
        transform.translation,
        sprite.custom_size.unwrap_or_default(),
        *visibility,
    )
}

fn root_visibility(app: &mut App) -> Visibility {
    *app.world_mut()
        .query_filtered::<&Visibility, With<MapRoot>>()
        .single(app.world())
        .unwrap()
}

#[test]
fn given_the_game_when_it_starts_then_only_the_map_button_shows_in_the_top_left_corner() {
    let (mut app, _) = app();
    let screen = Screen::new(PLAIN.size, PLAIN.safe);

    let (translation, size, _) = drawn(&mut app, MapPart::Button);

    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
    assert_eq!(translation.truncate(), screen.to_view(screen.map_button()));
    assert_eq!(
        size,
        Vec2::splat(MAP_BUTTON_SIZE * screen.tiles_per_point())
    );
    assert!(!app.world().resource::<Paused>().0);
}

#[test]
fn given_the_m_key_when_pressed_twice_then_the_map_opens_pausing_the_day_and_closes_again() {
    let (mut app, window) = app();
    app.world_mut().resource_mut::<Journey>().0 = Progress::from_days_completed(DAYS_PER_WORLD + 2);

    press_m(&mut app, window);

    assert!(map(&app).open);
    assert_eq!(map(&app).selected, 1);
    assert!(app.world().resource::<Paused>().0);
    assert!(app.world().resource::<TouchControls>().held_off);
    assert_eq!(root_visibility(&mut app), Visibility::Inherited);
    let screen = Screen::new(PLAIN.size, PLAIN.safe);
    let (island_at, ..) = drawn(&mut app, MapPart::Island(3));
    assert_eq!(island_at.truncate(), screen.to_view(island(&screen, 3)));
    let (_, _, star) = drawn(&mut app, MapPart::Star(0));
    assert_eq!(star, Visibility::Inherited);
    let (_, _, star) = drawn(&mut app, MapPart::Star(1));
    assert_eq!(star, Visibility::Hidden);

    press_m(&mut app, window);

    assert!(!map(&app).open);
    assert!(!app.world().resource::<Paused>().0);
    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
}

#[test]
fn given_the_map_open_when_walking_right_and_jumping_with_the_keys_then_the_next_world_is_chosen() {
    let (mut app, window) = app();
    press_m(&mut app, window);

    press_key(&mut app, window, KeyCode::ArrowRight, Key::ArrowRight);
    key(
        &mut app,
        window,
        KeyCode::Space,
        Key::Space,
        ButtonState::Pressed,
    );

    assert_eq!(chosen(&app), [WorldChosen(1)]);
    assert!(!map(&app).open);
    assert_eq!(app.world().resource::<Journey>().0.world(), 1);
}

#[test]
fn given_the_map_open_when_escape_is_pressed_then_it_closes() {
    let (mut app, window) = app();
    press_m(&mut app, window);

    press_key(&mut app, window, KeyCode::Escape, Key::Escape);

    assert!(!map(&app).open);
    assert_eq!(chosen(&app), []);
}

#[test]
fn given_a_finger_when_it_taps_the_button_and_then_an_island_then_that_world_is_chosen() {
    let (mut app, window) = app();
    let screen = Screen::new(PLAIN.size, PLAIN.safe);
    let touch = |app: &mut App, id: u64, at: Vec2, phase: TouchPhase| {
        app.world_mut().write_message(TouchInput {
            phase,
            position: at,
            window,
            force: None,
            id,
        });
        app.update();
    };

    touch(&mut app, 1, screen.map_button(), TouchPhase::Started);
    touch(&mut app, 1, screen.map_button(), TouchPhase::Ended);
    assert!(map(&app).open);
    touch(&mut app, 2, island(&screen, 4), TouchPhase::Started);

    assert_eq!(chosen(&app), [WorldChosen(4)]);
    assert!(!map(&app).open);
    // Il dito che ha scelto è ancora giù: i comandi aspettano che si alzi.
    assert!(app.world().resource::<TouchControls>().held_off);
    assert_eq!(app.world().resource::<TouchControls>().intent(), STILL);
}

#[test]
fn given_a_mouse_when_it_clicks_the_button_then_the_map_opens() {
    let (mut app, window) = app();
    let screen = Screen::new(PLAIN.size, PLAIN.safe);
    app.world_mut()
        .get_mut::<Window>(window)
        .unwrap()
        .set_cursor_position(Some(screen.map_button()));

    app.world_mut().write_message(MouseButtonInput {
        button: MouseButton::Left,
        state: ButtonState::Pressed,
        window,
    });
    app.update();

    assert!(map(&app).open);
}

#[test]
fn given_a_gamepad_when_start_is_pressed_then_the_map_opens() {
    let (mut app, _) = app();
    let gamepad = app
        .world_mut()
        .spawn((Gamepad::default(), GamepadSettings::default()))
        .id();
    app.update();

    app.world_mut()
        .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            gamepad,
            GamepadButton::Start,
            1.0,
        )));
    app.update();

    assert!(map(&app).open);
}

#[test]
fn given_the_first_world_when_the_dinoshark_stands_by_its_door_then_it_is_inside_the_safe_screen() {
    for screen in [PLAIN, PHONE] {
        let look = look(
            MapPart::Dinoshark,
            &open_on(0),
            Progress::default(),
            &screen,
        );
        let half = look.size * MapPart::Dinoshark.shape().x / 2.0;

        assert!(look.center.x - half >= screen.safe.left, "{screen:?}");
    }
}

#[test]
fn given_a_phone_when_the_first_world_is_finished_then_its_star_is_clear_of_the_map_button() {
    let small = Screen {
        size: Vec2::new(667.0, 375.0),
        ..PLAIN
    };
    for screen in [small, PHONE] {
        let star = look(MapPart::Star(0), &open_on(2), Progress::default(), &screen);
        let between =
            (star.center.y - star.size / 2.0) - (screen.map_button().y + MAP_BUTTON_SIZE / 2.0);

        assert!(between >= -1.0, "{screen:?}: {between}");
    }
}

#[test]
fn given_the_map_open_when_drawing_it_then_only_the_dinoshark_is_wider_than_tall() {
    let (mut app, window) = app();

    press_m(&mut app, window);

    let (_, island, _) = drawn(&mut app, MapPart::Island(1));
    let (_, dinoshark, _) = drawn(&mut app, MapPart::Dinoshark);
    assert_eq!(island.x, island.y);
    assert!((dinoshark.x / dinoshark.y - 1.5).abs() < 1e-3);
}

#[test]
fn given_any_screen_when_placing_the_totals_then_they_sit_at_the_bottom_clear_of_the_islands() {
    let tall = Screen {
        size: Vec2::new(390.0, 844.0),
        ..PLAIN
    };
    let totals = Tally::from_text("foods kiwi:99999\ncritters crab:99999");

    for screen in [PLAIN, PHONE, tall] {
        let line = totals_line(&screen, &totals);
        let lowest = island(&screen, 1).y + island_size(&screen) / 2.0;

        assert!(line.basket.y - line.icon / 2.0 > lowest, "{screen:?}");
        assert!(line.basket.y + line.icon / 2.0 <= screen.size.y - screen.safe.bottom);
        assert!(line.width <= safe_width(&screen));
    }
}

#[test]
fn given_some_totals_when_the_map_opens_then_they_are_written_under_the_islands() {
    let (mut app, window) = app();
    app.insert_resource(Totals(Tally::from_text("foods kiwi:12\ncritters crab:3")));

    press_m(&mut app, window);

    let mut numbers = app.world_mut().query::<(&MapTotal, &Number)>();
    let read = |total: MapTotal| {
        let mut numbers = numbers.iter(app.world());
        numbers.find(|(one, _)| **one == total).unwrap().1.value
    };
    assert_eq!([MapTotal::Foods, MapTotal::Critters].map(read), [12, 3]);
}
