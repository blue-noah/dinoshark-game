//! I livelli come asset Bevy: lo shell legge il file, il core lo interpreta (ADR 0005).

use std::io;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;

/// Il livello giocato quando il gioco parte.
pub const PROTOTYPE_LEVEL_PATH: &str = "levels/prototipo.txt";

/// Il testo di un livello disegnato a caratteri, così come sta nel file.
#[derive(Asset, TypePath, Debug)]
pub struct LevelSource(pub String);

/// Legge i file `.txt` dei livelli.
#[derive(Default, TypePath)]
pub struct LevelSourceLoader;

impl AssetLoader for LevelSourceLoader {
    type Asset = LevelSource;
    type Settings = ();
    type Error = io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<LevelSource, io::Error> {
        let mut bytes = Vec::new();
        // Un carattere non valido diventa un simbolo sconosciuto: lo segnala il core.
        reader
            .read_to_end(&mut bytes)
            .await
            .map(|_| LevelSource(String::from_utf8_lossy(&bytes).into_owned()))
    }

    fn extensions(&self) -> &[&str] {
        &["txt"]
    }
}

/// Il livello della giornata in corso.
#[derive(Resource)]
pub struct CurrentLevel(pub Handle<LevelSource>);

/// Registra il tipo di asset dei livelli e carica il livello prototipo.
pub struct LevelAssetPlugin;

impl Plugin for LevelAssetPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<LevelSource>()
            .init_asset_loader::<LevelSourceLoader>()
            .add_systems(Startup, load_prototype_level);
    }
}

fn load_prototype_level(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(CurrentLevel(asset_server.load(PROTOTYPE_LEVEL_PATH)));
}
