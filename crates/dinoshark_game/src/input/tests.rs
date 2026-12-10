use bevy::input::gamepad::GamepadInput;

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
fn given_touch_controls_and_a_keyboard_when_a_frame_starts_then_the_player_intent_combines_them() {
    let mut app = app();
    app.insert_resource(keys(&[KeyCode::ArrowLeft]))
        .insert_resource(TouchControls {
            jump: true,
            ..default()
        });

    app.update();

    assert_eq!(
        app.world().resource::<PlayerIntent>().0,
        intent(Horizontal::Left, true)
    );
}
