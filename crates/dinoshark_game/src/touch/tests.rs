use bevy::input::ButtonState;
use bevy::input::gamepad::{GamepadSettings, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::touch::{TouchInput, TouchPhase};

use crate::art::Art;
use crate::view::spawn_camera;

use super::*;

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

fn finger(id: u64, start: (f32, f32), now: (f32, f32)) -> Finger {
    Finger {
        id,
        start: start.into(),
        now: now.into(),
    }
}

fn followed(fingers: &[Finger]) -> TouchControls {
    let mut controls = TouchControls::default();
    controls.follow(fingers, &PLAIN);
    controls
}

#[test]
fn given_no_fingers_when_following_them_then_nothing_is_held() {
    let controls = followed(&[]);

    assert_eq!(controls.stick, None);
    assert!(!controls.jump);
    assert_eq!(controls.intent(), Intent::default());
}

#[test]
fn given_a_thumb_on_the_left_when_it_rests_where_it_landed_then_the_stick_appears_under_it_and_stays_still()
 {
    let controls = followed(&[finger(1, (200.0, 250.0), (200.0, 250.0))]);

    let stick = controls.stick.unwrap();
    assert_eq!(stick.finger, 1);
    assert_eq!(stick.center, Vec2::new(200.0, 250.0));
    assert_eq!(stick.knob(), stick.center);
    assert_eq!(controls.intent(), Intent::default());
}

#[test]
fn given_the_stick_when_the_thumb_slides_past_the_dead_zone_then_the_dinoshark_walks_that_way() {
    let walk = |x: f32, y: f32| {
        followed(&[finger(1, (200.0, 250.0), (x, y))])
            .intent()
            .horizontal
    };

    assert_eq!(walk(200.0 + DEAD_ZONE, 250.0), Horizontal::Right);
    assert_eq!(walk(200.0 - DEAD_ZONE, 250.0), Horizontal::Left);
    assert_eq!(walk(200.0 + DEAD_ZONE - 1.0, 250.0), Horizontal::Still);
    assert_eq!(walk(200.0 - DEAD_ZONE + 1.0, 250.0), Horizontal::Still);
    assert_eq!(walk(200.0, 290.0), Horizontal::Still);
}

#[test]
fn given_the_thumb_far_from_the_center_when_it_turns_back_then_the_stick_follows_and_the_direction_changes_at_once()
 {
    let mut controls = TouchControls::default();
    let start = (200.0, 250.0);
    controls.follow(&[finger(1, start, start)], &PLAIN);

    controls.follow(&[finger(1, start, (320.0, 250.0))], &PLAIN);
    let stick = controls.stick.unwrap();
    assert_eq!(stick.center, Vec2::new(320.0 - REACH, 250.0));
    assert_eq!(stick.knob(), Vec2::new(320.0, 250.0));
    assert_eq!(controls.intent().horizontal, Horizontal::Right);

    controls.follow(
        &[finger(1, start, (320.0 - REACH - DEAD_ZONE, 250.0))],
        &PLAIN,
    );
    assert_eq!(controls.intent().horizontal, Horizontal::Left);
}

#[test]
fn given_a_thumb_landing_at_the_edge_when_the_stick_appears_then_its_knob_stays_on_the_safe_screen()
{
    let mut controls = TouchControls::default();

    controls.follow(&[finger(1, (10.0, 385.0), (10.0, 385.0))], &PHONE);
    assert_eq!(
        controls.stick.unwrap().center,
        Vec2::new(47.0 + REACH, 390.0 - 21.0 - REACH)
    );

    controls.follow(&[finger(2, (200.0, 5.0), (200.0, 5.0))], &PHONE);
    assert_eq!(controls.stick.unwrap().center, Vec2::new(200.0, REACH));
}

#[test]
fn given_a_finger_on_the_right_when_following_it_then_the_jump_is_held_until_it_lifts() {
    let mut controls = TouchControls::default();

    controls.follow(&[finger(1, (600.0, 200.0), (600.0, 200.0))], &PLAIN);
    assert!(controls.jump);
    assert_eq!(controls.stick, None);
    assert_eq!(controls.intent(), Intent::new(Horizontal::Still, true));

    controls.follow(&[], &PLAIN);
    assert!(!controls.jump);
}

#[test]
fn given_the_stick_thumb_sliding_to_the_right_half_when_following_it_then_it_still_walks_and_never_jumps()
 {
    let controls = followed(&[finger(1, (300.0, 250.0), (600.0, 250.0))]);

    assert_eq!(controls.intent(), Intent::new(Horizontal::Right, false));
}

#[test]
fn given_a_jump_finger_sliding_to_the_left_half_when_following_it_then_it_still_jumps_and_never_walks()
 {
    let controls = followed(&[finger(1, (600.0, 250.0), (100.0, 250.0))]);

    assert_eq!(controls.intent(), Intent::new(Horizontal::Still, true));
}

#[test]
fn given_two_thumbs_on_the_left_when_the_first_lifts_then_the_second_takes_the_stick_where_it_landed()
 {
    let mut controls = TouchControls::default();
    controls.follow(
        &[
            finger(1, (100.0, 250.0), (100.0, 250.0)),
            finger(2, (300.0, 250.0), (300.0, 250.0)),
        ],
        &PLAIN,
    );
    assert_eq!(controls.stick.unwrap().finger, 1);

    controls.follow(&[finger(2, (300.0, 250.0), (310.0, 250.0))], &PLAIN);

    let stick = controls.stick.unwrap();
    assert_eq!(stick.finger, 2);
    assert_eq!(stick.center, Vec2::new(300.0, 250.0));
    assert_eq!(controls.intent(), Intent::default());
}

#[test]
fn given_a_thumb_on_each_side_when_reading_the_intent_then_the_dinoshark_walks_and_jumps() {
    let controls = followed(&[
        finger(1, (200.0, 250.0), (240.0, 250.0)),
        finger(2, (650.0, 250.0), (650.0, 250.0)),
    ]);

    assert_eq!(controls.intent(), Intent::new(Horizontal::Right, true));
}

#[test]
fn given_the_controls_at_rest_when_placing_them_then_they_sit_in_the_bottom_corners_inside_the_safe_screen()
 {
    for screen in [PLAIN, PHONE] {
        let stick = screen.stick_rest();
        let jump = screen.jump_button();
        let bottom = screen.size.y - screen.safe.bottom - EDGE;
        assert!((stick.x - STICK_SIZE / 2.0 - screen.safe.left - EDGE).abs() < 1e-3);
        assert!((stick.y + STICK_SIZE / 2.0 - bottom).abs() < 1e-3);
        assert!(
            (jump.x + JUMP_SIZE / 2.0 - (screen.size.x - screen.safe.right - EDGE)).abs() < 1e-3
        );
        assert!((jump.y + JUMP_SIZE / 2.0 - bottom).abs() < 1e-3);
        assert!(stick.x + STICK_SIZE / 2.0 < screen.size.x / 2.0);
        assert!(jump.x - JUMP_SIZE / 2.0 > screen.size.x / 2.0);
    }
}

#[test]
fn given_a_point_on_the_screen_when_moving_it_to_the_view_then_the_camera_is_the_center_and_y_grows_upward()
 {
    assert!((PLAIN.tiles_per_point() - VIEW_HEIGHT / 400.0).abs() < f32::EPSILON);
    assert_eq!(PLAIN.to_view(Vec2::new(400.0, 200.0)), Vec2::ZERO);
    assert_eq!(
        PLAIN.to_view(Vec2::ZERO),
        Vec2::new(-VIEW_HEIGHT, VIEW_HEIGHT / 2.0)
    );
    assert_eq!(
        PLAIN.to_view(Vec2::new(800.0, 400.0)),
        Vec2::new(VIEW_HEIGHT, -VIEW_HEIGHT / 2.0)
    );
}

#[test]
fn given_how_the_game_was_played_when_deciding_whether_to_show_the_controls_then_a_touch_shows_them_and_a_key_hides_them()
 {
    assert!(!shown(false, false, false));
    assert!(shown(false, true, false));
    assert!(shown(true, false, false));
    assert!(!shown(true, false, true));
    assert!(shown(true, true, true));
}

#[test]
fn given_no_finger_when_drawing_the_controls_then_they_wait_faint_in_their_corners() {
    let controls = TouchControls::default();

    assert_eq!(
        look(Part::Stick, &controls, &PHONE),
        Look {
            center: PHONE.stick_rest(),
            size: STICK_SIZE,
            alpha: IDLE_ALPHA
        }
    );
    assert_eq!(
        look(Part::Knob, &controls, &PHONE),
        Look {
            center: PHONE.stick_rest(),
            size: KNOB_SIZE,
            alpha: IDLE_ALPHA
        }
    );
    assert_eq!(
        look(Part::Jump, &controls, &PHONE),
        Look {
            center: PHONE.jump_button(),
            size: JUMP_SIZE,
            alpha: IDLE_ALPHA
        }
    );
}

#[test]
fn given_fingers_on_the_controls_when_drawing_them_then_the_stick_moves_under_the_thumb_and_the_jump_lights_up()
 {
    let mut controls = TouchControls::default();
    controls.follow(
        &[
            finger(1, (200.0, 250.0), (300.0, 250.0)),
            finger(2, (700.0, 300.0), (700.0, 300.0)),
        ],
        &PHONE,
    );
    let stick = controls.stick.unwrap();

    assert_eq!(
        look(Part::Stick, &controls, &PHONE),
        Look {
            center: stick.center,
            size: STICK_SIZE,
            alpha: ACTIVE_ALPHA
        }
    );
    assert_eq!(
        look(Part::Knob, &controls, &PHONE),
        Look {
            center: Vec2::new(300.0, 250.0),
            size: KNOB_SIZE,
            alpha: ACTIVE_ALPHA
        }
    );
    assert_eq!(
        look(Part::Jump, &controls, &PHONE),
        Look {
            center: PHONE.jump_button(),
            size: JUMP_SIZE * PRESSED_SCALE,
            alpha: ACTIVE_ALPHA
        }
    );
}

#[test]
fn given_a_safe_margin_from_the_css_when_reading_it_then_it_becomes_points() {
    assert!((css_points("47px") - 47.0).abs() < f32::EPSILON);
    assert!((css_points(" 20.5px ") - 20.5).abs() < f32::EPSILON);
    assert!(css_points("0px").abs() < f32::EPSILON);
    assert!(css_points("").abs() < f32::EPSILON);
    assert!(css_points("auto").abs() < f32::EPSILON);
}

fn app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::input::InputPlugin,
        TouchControlsPlugin,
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

fn touch(app: &mut App, window: Entity, id: u64, at: (f32, f32), phase: TouchPhase) {
    app.world_mut().write_message(TouchInput {
        phase,
        position: at.into(),
        window,
        force: None,
        id,
    });
    app.update();
}

fn controls(app: &App) -> TouchControls {
    app.world().resource::<TouchControls>().clone()
}

fn root_visibility(app: &mut App) -> Visibility {
    *app.world_mut()
        .query_filtered::<&Visibility, With<TouchRoot>>()
        .single(app.world())
        .unwrap()
}

fn drawn(app: &mut App, part: Part) -> (Vec3, Vec2, f32) {
    let (_, sprite, transform) = app
        .world_mut()
        .query::<(&Part, &Sprite, &Transform)>()
        .iter(app.world())
        .find(|(candidate, ..)| **candidate == part)
        .unwrap();
    (
        transform.translation,
        sprite.custom_size.unwrap(),
        sprite.color.alpha(),
    )
}

#[test]
fn given_no_touch_yet_when_the_game_runs_then_the_controls_are_hidden_and_wait_in_their_corners() {
    let (mut app, _) = app();

    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
    let (translation, size, alpha) = drawn(&mut app, Part::Stick);
    // Nel gioco i comandi stanno dentro la cornice.
    let framed = Screen::new(PLAIN.size, PLAIN.safe);
    assert_eq!(translation.truncate(), framed.to_view(framed.stick_rest()));
    assert!((translation.z).abs() < f32::EPSILON);
    assert_eq!(size, Vec2::splat(STICK_SIZE * PLAIN.tiles_per_point()));
    assert!((alpha - IDLE_ALPHA).abs() < f32::EPSILON);
    let (knob, ..) = drawn(&mut app, Part::Knob);
    assert!((knob.z - 0.1).abs() < f32::EPSILON);
}

#[test]
fn given_thumbs_on_the_screen_when_the_game_runs_then_the_controls_appear_follow_them_and_drive_the_dinoshark()
 {
    let (mut app, window) = app();

    touch(&mut app, window, 1, (200.0, 250.0), TouchPhase::Started);
    assert_eq!(root_visibility(&mut app), Visibility::Inherited);
    assert_eq!(controls(&app).intent(), Intent::default());

    touch(&mut app, window, 1, (260.0, 250.0), TouchPhase::Moved);
    touch(&mut app, window, 2, (700.0, 300.0), TouchPhase::Started);
    let now = controls(&app);
    assert_eq!(now.intent(), Intent::new(Horizontal::Right, true));
    let (knob, ..) = drawn(&mut app, Part::Knob);
    assert_eq!(knob.truncate(), PLAIN.to_view(now.stick.unwrap().knob()));
    let (_, size, alpha) = drawn(&mut app, Part::Jump);
    assert_eq!(
        size,
        Vec2::splat(JUMP_SIZE * PRESSED_SCALE * PLAIN.tiles_per_point())
    );
    assert!((alpha - ACTIVE_ALPHA).abs() < f32::EPSILON);

    touch(&mut app, window, 1, (260.0, 250.0), TouchPhase::Ended);
    touch(&mut app, window, 2, (700.0, 300.0), TouchPhase::Canceled);
    assert_eq!(controls(&app).intent(), Intent::default());
    assert_eq!(root_visibility(&mut app), Visibility::Inherited);
}

#[test]
fn given_the_controls_shown_when_a_key_is_pressed_then_they_hide() {
    let (mut app, window) = app();
    touch(&mut app, window, 1, (200.0, 250.0), TouchPhase::Started);
    touch(&mut app, window, 1, (200.0, 250.0), TouchPhase::Ended);

    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::ArrowRight,
        logical_key: Key::ArrowRight,
        state: ButtonState::Pressed,
        text: None,
        repeat: false,
        window,
    });
    app.update();

    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
}

#[test]
fn given_the_controls_shown_when_a_gamepad_button_is_pressed_then_they_hide() {
    let (mut app, window) = app();
    let gamepad = app
        .world_mut()
        .spawn((Gamepad::default(), GamepadSettings::default()))
        .id();
    touch(&mut app, window, 1, (200.0, 250.0), TouchPhase::Started);
    touch(&mut app, window, 1, (200.0, 250.0), TouchPhase::Ended);
    assert_eq!(root_visibility(&mut app), Visibility::Inherited);

    app.world_mut()
        .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            gamepad,
            GamepadButton::South,
            1.0,
        )));
    app.update();

    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
}

#[test]
fn given_a_window_with_a_frame_when_making_the_screen_then_the_controls_keep_inside_frame_and_notch()
 {
    let notch = SafeArea {
        left: 40.0,
        ..PLAIN.safe
    };
    let margin = crate::frame::margin(PLAIN.size);

    let screen = Screen::new(PLAIN.size, notch);

    assert_eq!(screen.size, PLAIN.size);
    assert!((screen.safe.left - 40.0).abs() < f32::EPSILON);
    for side in [screen.safe.right, screen.safe.top, screen.safe.bottom] {
        assert!((side - margin).abs() < f32::EPSILON);
    }
}

#[test]
fn given_a_finger_on_the_map_button_when_following_it_then_it_neither_walks_nor_jumps() {
    for screen in [PLAIN, PHONE] {
        let button = screen.map_button();
        let mut controls = TouchControls::default();

        controls.follow(
            &[finger(1, button.into(), (button.x + 90.0, button.y))],
            &screen,
        );

        assert_eq!(controls.intent(), Intent::default());
        assert!(screen.on_map_button(button));
        assert!(!screen.on_map_button(button + Vec2::splat(MAP_BUTTON_SIZE)));
        assert!(button.x - MAP_BUTTON_SIZE / 2.0 >= screen.safe.left + EDGE);
        assert!(button.y - MAP_BUTTON_SIZE / 2.0 >= screen.safe.top + EDGE);
    }
}

#[test]
fn given_the_controls_held_off_when_fingers_stay_down_then_nothing_moves_until_all_lift() {
    let mut controls = TouchControls {
        held_off: true,
        ..TouchControls::default()
    };
    let thumbs = [
        finger(1, (200.0, 250.0), (260.0, 250.0)),
        finger(2, (700.0, 300.0), (700.0, 300.0)),
    ];

    controls.follow(&thumbs, &PLAIN);
    assert_eq!(controls.intent(), Intent::default());
    assert!(controls.held_off);

    controls.follow(&[], &PLAIN);
    assert!(!controls.held_off);

    controls.follow(&thumbs, &PLAIN);
    assert_eq!(controls.intent(), Intent::new(Horizontal::Right, true));
}

#[test]
fn given_the_controls_shown_when_the_evening_recap_is_up_then_they_step_aside() {
    let (mut app, window) = app();
    touch(&mut app, window, 1, (100.0, 200.0), TouchPhase::Started);
    assert_eq!(root_visibility(&mut app), Visibility::Inherited);
    let mut day = Day::new(dinoshark_core::Level::from_ascii("SB\n##").unwrap());
    while !day.simulation.day_over() {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    day.night_ticks = crate::recap::VEIL_TICK;

    app.insert_resource(day);
    app.update();

    assert_eq!(root_visibility(&mut app), Visibility::Hidden);
}

#[test]
fn given_a_finger_on_the_sound_icon_when_following_it_then_the_dinoshark_does_not_jump() {
    let screen = Screen::new(Vec2::new(800.0, 400.0), SafeArea::default());
    let icon = screen.sound_button();
    let mut controls = TouchControls::default();

    controls.follow(&[finger(1, icon.into(), icon.into())], &screen);

    assert!(!controls.intent().jump);
    assert!(screen.on_sound_button(icon) && !screen.on_map_button(icon));
}
