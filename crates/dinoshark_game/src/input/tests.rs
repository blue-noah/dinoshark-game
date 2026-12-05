use bevy::input::gamepad::GamepadInput;
use bevy::input::touch::{TouchInput, TouchPhase};

use super::*;

fn keys(pressed: &[KeyCode]) -> ButtonInput<KeyCode> {
    let mut keys = ButtonInput::default();
    for key in pressed {
        keys.press(*key);
    }
    keys
}

fn gamepad(stick_x: f32, dpad_x: f32, buttons: &[GamepadButton]) -> Gamepad {
    let mut gamepad = Gamepad::default();
    let analog = gamepad.analog_mut();
    analog.set(GamepadInput::Axis(GamepadAxis::LeftStickX), stick_x);
    analog.set(
        GamepadInput::Button(GamepadButton::DPadRight),
        dpad_x.max(0.0),
    );
    analog.set(
        GamepadInput::Button(GamepadButton::DPadLeft),
        (-dpad_x).max(0.0),
    );
    for button in buttons {
        gamepad.digital_mut().press(*button);
    }
    gamepad
}

fn intent(horizontal: Horizontal, jump: bool) -> Intent {
    Intent::new(horizontal, jump)
}

#[test]
fn given_no_key_pressed_when_reading_the_keyboard_then_the_dinoshark_stays_still() {
    assert_eq!(intent_from_keyboard(&keys(&[])), Intent::default());
}

#[test]
fn given_an_arrow_or_a_letter_when_reading_the_keyboard_then_the_dinoshark_goes_that_way() {
    assert_eq!(
        intent_from_keyboard(&keys(&[KeyCode::ArrowLeft])),
        intent(Horizontal::Left, false)
    );
    assert_eq!(
        intent_from_keyboard(&keys(&[KeyCode::KeyA])),
        intent(Horizontal::Left, false)
    );
    assert_eq!(
        intent_from_keyboard(&keys(&[KeyCode::ArrowRight])),
        intent(Horizontal::Right, false)
    );
    assert_eq!(
        intent_from_keyboard(&keys(&[KeyCode::KeyD])),
        intent(Horizontal::Right, false)
    );
}

#[test]
fn given_both_directions_held_when_reading_the_keyboard_then_the_dinoshark_stays_still() {
    let both = keys(&[KeyCode::ArrowLeft, KeyCode::ArrowRight]);

    assert_eq!(intent_from_keyboard(&both), Intent::default());
}

#[test]
fn given_any_jump_key_when_reading_the_keyboard_then_the_dinoshark_jumps() {
    for key in [
        KeyCode::Space,
        KeyCode::ArrowUp,
        KeyCode::KeyW,
        KeyCode::Enter,
    ] {
        assert_eq!(
            intent_from_keyboard(&keys(&[key])),
            intent(Horizontal::Still, true),
            "{key:?}"
        );
    }
}

#[test]
fn given_a_stick_tilted_beyond_the_dead_zone_when_reading_the_gamepad_then_the_dinoshark_goes_that_way()
 {
    assert_eq!(
        intent_from_gamepad(&gamepad(STICK_DEAD_ZONE, 0.0, &[])),
        intent(Horizontal::Right, false)
    );
    assert_eq!(
        intent_from_gamepad(&gamepad(-STICK_DEAD_ZONE, 0.0, &[])),
        intent(Horizontal::Left, false)
    );
}

#[test]
fn given_a_stick_tilted_within_the_dead_zone_when_reading_the_gamepad_then_the_dinoshark_stays_still()
 {
    let slightly = STICK_DEAD_ZONE - 0.01;

    assert_eq!(
        intent_from_gamepad(&gamepad(slightly, 0.0, &[])),
        Intent::default()
    );
    assert_eq!(
        intent_from_gamepad(&gamepad(-slightly, 0.0, &[])),
        Intent::default()
    );
}

#[test]
fn given_the_dpad_when_reading_the_gamepad_then_the_dinoshark_goes_that_way() {
    assert_eq!(
        intent_from_gamepad(&gamepad(0.0, 1.0, &[])),
        intent(Horizontal::Right, false)
    );
    assert_eq!(
        intent_from_gamepad(&gamepad(0.0, -1.0, &[])),
        intent(Horizontal::Left, false)
    );
}

#[test]
fn given_the_bottom_or_right_button_when_reading_the_gamepad_then_the_dinoshark_jumps() {
    for button in [GamepadButton::South, GamepadButton::East] {
        assert_eq!(
            intent_from_gamepad(&gamepad(0.0, 0.0, &[button])),
            intent(Horizontal::Still, true)
        );
    }
    assert_eq!(
        intent_from_gamepad(&gamepad(0.0, 0.0, &[GamepadButton::North])),
        Intent::default()
    );
}

#[test]
fn given_two_devices_when_combining_them_then_opposite_directions_cancel_out_and_any_jump_counts() {
    let left = intent(Horizontal::Left, false);
    let right_jumping = intent(Horizontal::Right, true);
    let still = Intent::default();

    assert_eq!(
        combine(left, right_jumping),
        intent(Horizontal::Still, true)
    );
    assert_eq!(combine(left, still), left);
    assert_eq!(combine(still, right_jumping), right_jumping);
    assert_eq!(combine(still, still), still);
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin))
        .init_resource::<PlayerIntent>();
    app
}

#[test]
fn given_a_keyboard_and_a_gamepad_when_a_frame_starts_then_the_player_intent_combines_them() {
    let mut app = app();
    app.insert_resource(keys(&[KeyCode::ArrowRight]));
    app.world_mut()
        .spawn(gamepad(0.0, 0.0, &[GamepadButton::South]));

    app.update();

    assert_eq!(
        app.world().resource::<PlayerIntent>().0,
        intent(Horizontal::Right, true)
    );
}

#[test]
fn given_no_keyboard_when_a_frame_starts_then_the_gamepad_alone_decides() {
    let mut app = app();
    app.world_mut().spawn(gamepad(-1.0, 0.0, &[]));

    app.update();

    assert_eq!(
        app.world().resource::<PlayerIntent>().0,
        intent(Horizontal::Left, false)
    );
}

#[test]
fn given_a_point_on_the_screen_when_finding_its_zone_then_the_left_half_walks_and_the_right_half_jumps()
 {
    assert_eq!(Pad::at(0.0), Pad::Left);
    assert_eq!(Pad::at(0.249), Pad::Left);
    assert_eq!(Pad::at(0.25), Pad::Right);
    assert_eq!(Pad::at(0.499), Pad::Right);
    assert_eq!(Pad::at(0.5), Pad::Jump);
    assert_eq!(Pad::at(1.0), Pad::Jump);
}

#[test]
fn given_fingers_on_the_screen_when_reading_them_then_the_dinoshark_walks_and_jumps_where_they_press()
 {
    assert_eq!(intent_from_touches([], 800.0), Intent::default());
    assert_eq!(
        intent_from_touches([100.0], 800.0),
        intent(Horizontal::Left, false)
    );
    assert_eq!(
        intent_from_touches([300.0, 700.0], 800.0),
        intent(Horizontal::Right, true)
    );
    assert_eq!(
        intent_from_touches([100.0, 300.0], 800.0),
        intent(Horizontal::Still, false)
    );
    assert_eq!(
        pressed_pads([100.0, 700.0], 800.0),
        vec![Pad::Left, Pad::Jump]
    );
}

/// Un'app con la finestra e i tocchi di Bevy, per premere lo schermo.
pub(crate) fn touch_app(plugin: impl Plugin) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, plugin))
        .init_resource::<PlayerIntent>();
    let window = app
        .world_mut()
        .spawn((
            Window {
                resolution: (800, 400).into(),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ))
        .id();
    (app, window)
}

/// Un dito che tocca lo schermo, o si alza, nel punto `x` a metà altezza.
pub(crate) fn touch(app: &mut App, window: Entity, id: u64, x: f32, phase: TouchPhase) {
    app.world_mut().write_message(TouchInput {
        phase,
        position: Vec2::new(x, 200.0),
        window,
        force: None,
        id,
    });
}

#[test]
fn given_fingers_and_a_keyboard_when_a_frame_starts_then_the_player_intent_combines_them() {
    let (mut app, window) = touch_app(InputPlugin);
    app.insert_resource(keys(&[KeyCode::ArrowLeft]));
    touch(&mut app, window, 1, 700.0, TouchPhase::Started);

    app.update();

    assert_eq!(
        app.world().resource::<PlayerIntent>().0,
        intent(Horizontal::Left, true)
    );

    touch(&mut app, window, 1, 700.0, TouchPhase::Ended);
    app.update();

    assert_eq!(
        app.world().resource::<PlayerIntent>().0,
        intent(Horizontal::Left, false)
    );
}
