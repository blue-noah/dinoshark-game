//! Avvio dell'App: l'unico codice che richiede finestra e GPU, escluso dalla copertura (ADR 0006).

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use dinoshark_game::GamePlugin;
use dinoshark_game::save::SaveSlot;
use dinoshark_game::title::TitleScreen;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window()),
                    ..default()
                })
                // I disegni non hanno file .meta: nel browser cercarli sarebbe una richiesta
                // fallita per ogni disegno.
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
            GamePlugin,
        ))
        // Solo il gioco vero salva: test ed esempi non toccano i progressi della bambina.
        .insert_resource(SaveSlot::for_this_device())
        .insert_resource(TitleScreen::opening())
        .run();
}

/// Sul desktop la finestra parte a schermo intero.
#[cfg(not(target_arch = "wasm32"))]
fn window() -> Window {
    Window {
        title: "Dinoshark".into(),
        mode: dinoshark_game::window::FULLSCREEN,
        ..default()
    }
}

/// Nel browser il gioco disegna nella tela della pagina, grande quanto la pagina, e tiene per sé
/// tocchi e tasti: niente zoom o scorrimento della pagina mentre si gioca.
#[cfg(target_arch = "wasm32")]
fn window() -> Window {
    Window {
        title: "Dinoshark".into(),
        canvas: Some("#dinoshark".into()),
        fit_canvas_to_parent: true,
        prevent_default_event_handling: true,
        ..default()
    }
}
