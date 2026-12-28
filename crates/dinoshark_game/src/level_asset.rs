//! I livelli come asset Bevy: lo shell legge il file, il core lo interpreta (ADR 0005).

use std::io;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;

use crate::place::{LEVELS_PER_PLACE, Place};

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

/// I livelli di tutti i posti: prima il primo di ogni posto, nell'ordine di [`Place::ALL`], poi il
/// secondo di ognuno, e così via.
#[derive(Resource, Debug, Clone, Default)]
pub struct Levels(pub Vec<Handle<LevelSource>>);

impl Levels {
    /// Il livello numero `variant` del posto, se è stato chiesto; se no il primo del posto.
    #[must_use]
    pub fn of(&self, place: Place, variant: usize) -> Option<&Handle<LevelSource>> {
        self.0
            .get(variant * Place::ALL.len() + place.index())
            .or_else(|| self.0.get(place.index()))
    }
}

/// Registra il tipo di asset dei livelli e carica i livelli di tutti i posti.
pub struct LevelAssetPlugin;

impl Plugin for LevelAssetPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<LevelSource>()
            .init_asset_loader::<LevelSourceLoader>()
            .add_systems(Startup, load_levels);
    }
}

fn load_levels(mut commands: Commands, asset_server: Res<AssetServer>) {
    let handles = (0..LEVELS_PER_PLACE)
        .flat_map(|variant| Place::ALL.map(|place| asset_server.load(place.level_path(variant))))
        .collect();
    commands.insert_resource(Levels(handles));
}
