//! Tastiera, gamepad e comandi touch (vedi [`crate::touch`]) diventano l'intenzione del giocatore:
//! un movimento e un salto.

use bevy::prelude::*;
use dinoshark_controls::Action;
use dinoshark_core::{Horizontal, Intent};

use crate::day::PlayerIntent;
use crate::keys::held;
use crate::touch::TouchControls;

/// Sotto questa inclinazione la levetta analogica conta come ferma.
pub const STICK_DEAD_ZONE: f32 = 0.4;

const JUMP_BUTTONS: [GamepadButton; 2] = [GamepadButton::South, GamepadButton::East];

/// Aggiorna l'intenzione del giocatore prima di ogni passo fisso.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            read_player_intent.after(bevy::input::InputSystems),
        );
    }
}

pub(crate) fn read_player_intent(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    touch: Option<Res<TouchControls>>,
    gamepads: Query<&Gamepad>,
    mut intent: ResMut<PlayerIntent>,
) {
    let keyboard = keys.map_or_else(Intent::default, |keys| intent_from_keyboard(&keys));
    let touch = touch.map_or_else(Intent::default, |touch| touch.intent());
    let intent_now = gamepads
        .iter()
        .map(intent_from_gamepad)
        .fold(combine(keyboard, touch), combine);
    intent.set_if_neq(PlayerIntent(intent_now));
}

/// L'intenzione espressa dalla tastiera. Nel titolo e sulla mappa gli stessi tasti scelgono.
#[must_use]
pub fn intent_from_keyboard(keys: &ButtonInput<KeyCode>) -> Intent {
    let left = held(keys, Action::Walk, 0);
    let right = held(keys, Action::Walk, 1);
    Intent::new(horizontal(left, right), held(keys, Action::Jump, 0))
}

/// L'intenzione espressa da un gamepad: levetta sinistra o croce, e il tasto in basso o a destra.
#[must_use]
pub fn intent_from_gamepad(gamepad: &Gamepad) -> Intent {
    let x = gamepad.left_stick().x + gamepad.dpad().x;
    let jump = JUMP_BUTTONS
        .into_iter()
        .any(|button| gamepad.pressed(button));
    Intent::new(
        horizontal(x <= -STICK_DEAD_ZONE, x >= STICK_DEAD_ZONE),
        jump,
    )
}

/// Due dispositivi insieme: si salta se uno dei due salta, e direzioni opposte si annullano.
#[must_use]
pub fn combine(first: Intent, second: Intent) -> Intent {
    let sign = first.horizontal.sign() + second.horizontal.sign();
    Intent::new(horizontal(sign < 0, sign > 0), first.jump || second.jump)
}

fn horizontal(left: bool, right: bool) -> Horizontal {
    match (left, right) {
        (true, false) => Horizontal::Left,
        (false, true) => Horizontal::Right,
        _ => Horizontal::Still,
    }
}

#[cfg(test)]
mod tests;
