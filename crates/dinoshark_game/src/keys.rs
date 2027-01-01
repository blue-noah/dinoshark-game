//! I tasti di questa versione, da [`dinoshark_controls`] a Bevy: nessun altro modulo ne nomina uno.

use bevy::prelude::*;
use dinoshark_controls::{Action, Key, Platform, ways};

/// La versione che si sta compilando.
pub const PLATFORM: Platform = if cfg!(target_arch = "wasm32") {
    Platform::Web
} else {
    Platform::Desktop
};

/// Lo stesso tasto per Bevy.
#[must_use]
pub fn key_code(key: Key) -> KeyCode {
    match key {
        Key::Left => KeyCode::ArrowLeft,
        Key::Right => KeyCode::ArrowRight,
        Key::Up => KeyCode::ArrowUp,
        Key::Down => KeyCode::ArrowDown,
        Key::A => KeyCode::KeyA,
        Key::D => KeyCode::KeyD,
        Key::M => KeyCode::KeyM,
        Key::N => KeyCode::KeyN,
        Key::Q => KeyCode::KeyQ,
        Key::S => KeyCode::KeyS,
        Key::V => KeyCode::KeyV,
        Key::W => KeyCode::KeyW,
        Key::Y => KeyCode::KeyY,
        Key::Space => KeyCode::Space,
        Key::Enter => KeyCode::Enter,
        Key::Escape => KeyCode::Escape,
        Key::F11 => KeyCode::F11,
    }
}

/// I tasti di `action` verso `place`: 0 per sinistra o su, e per chi non ha direzioni.
fn keys(action: Action, place: usize) -> impl Iterator<Item = KeyCode> {
    let ways = ways(PLATFORM, action).iter();
    ways.filter_map(move |way| way.get(place).copied().map(key_code))
}

/// Uno dei tasti di `action` verso `place` è giù.
#[must_use]
pub fn held(input: &ButtonInput<KeyCode>, action: Action, place: usize) -> bool {
    input.any_pressed(keys(action, place))
}

/// Uno dei tasti di `action` è appena andato giù.
#[must_use]
pub fn pressed(input: &ButtonInput<KeyCode>, action: Action) -> bool {
    input.any_just_pressed(keys(action, 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_every_key_when_translating_it_then_bevy_calls_it_the_same() {
        for key in Key::ALL {
            assert_eq!(format!("{:?}", key_code(key)), key.code());
        }
    }

    #[test]
    fn given_a_key_when_it_is_down_then_only_its_action_and_side_answer() {
        let mut input = ButtonInput::default();
        input.press(KeyCode::KeyD);

        assert!(held(&input, Action::Walk, 1) && !held(&input, Action::Walk, 0));
        assert!(!pressed(&input, Action::OpenMap));
        input.press(KeyCode::KeyM);
        assert!(pressed(&input, Action::OpenMap));
        input.clear();
        assert!(!pressed(&input, Action::OpenMap) && held(&input, Action::OpenMap, 0));
    }
}
