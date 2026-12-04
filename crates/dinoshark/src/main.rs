//! Avvio dell'App: l'unico codice che richiede finestra e GPU, escluso dalla copertura (ADR 0006).

use bevy::prelude::*;
use dinoshark_game::GamePlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Dinoshark".into(),
                    ..default()
                }),
                ..default()
            }),
            GamePlugin,
        ))
        .run();
}
