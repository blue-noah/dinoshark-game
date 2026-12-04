//! Shell Bevy del gioco (ADR 0002): un plugin per funzionalità, nessuna regola di gioco.

use bevy::prelude::*;

/// Raccoglie tutti i plugin del gioco. Il binario lo aggiunge sopra a `DefaultPlugins`.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, _app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_headless_app_when_the_game_plugin_is_added_then_the_app_updates() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, GamePlugin));

        app.update();

        assert!(app.is_plugin_added::<GamePlugin>());
    }
}
