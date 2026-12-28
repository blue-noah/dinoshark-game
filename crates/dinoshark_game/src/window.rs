//! La finestra: parte a schermo intero, F11 passa alla finestra e viceversa, Q chiude il gioco.

use bevy::prelude::*;
use bevy::window::{MonitorSelection, PrimaryWindow, WindowMode};

/// Il tasto che entra ed esce dallo schermo intero.
pub const FULLSCREEN_KEY: KeyCode = KeyCode::F11;

/// Il tasto che chiude il gioco sul desktop. I progressi sono già salvati a ogni cambiamento.
pub const QUIT_KEY: KeyCode = KeyCode::KeyQ;

/// Schermo intero sul monitor principale, senza cambiarne la risoluzione. Il monitor "corrente"
/// non esiste ancora quando la finestra viene creata.
pub const FULLSCREEN: WindowMode = WindowMode::BorderlessFullscreen(MonitorSelection::Primary);

/// Gestisce lo schermo intero e, sul desktop, l'uscita dal gioco.
pub struct WindowModePlugin;

impl Plugin for WindowModePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            toggle_fullscreen.run_if(resource_exists::<ButtonInput<KeyCode>>),
        );
        // Nel browser si chiude la scheda: uscire lascerebbe la pagina ferma.
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Update, quit.run_if(resource_exists::<ButtonInput<KeyCode>>));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn quit(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(QUIT_KEY) {
        exit.write(AppExit::Success);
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
