//! La finestra: parte a schermo intero, F11 passa alla finestra e viceversa.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

/// Il tasto che entra ed esce dallo schermo intero.
pub const FULLSCREEN_KEY: KeyCode = KeyCode::F11;

/// Schermo intero senza cambiare risoluzione al monitor.
pub const FULLSCREEN: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);

/// Gestisce lo schermo intero.
pub struct WindowModePlugin;

impl Plugin for WindowModePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            toggle_fullscreen.run_if(resource_exists::<ButtonInput<KeyCode>>),
        );
    }
}

fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if keys.just_pressed(FULLSCREEN_KEY) {
        for mut window in &mut windows {
            window.mode = toggled(window.mode);
        }
    }
}

/// Da schermo intero a finestra, e da finestra a schermo intero.
#[must_use]
pub fn toggled(mode: WindowMode) -> WindowMode {
    match mode {
        WindowMode::Windowed => FULLSCREEN,
        _ => WindowMode::Windowed,
    }
}

#[cfg(test)]
mod tests;
