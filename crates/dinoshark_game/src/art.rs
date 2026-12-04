//! I disegni del gioco: i file SVG in `assets/art`, caricati una volta all'avvio.

use bevy::prelude::*;
use dinoshark_core::Food;

use crate::parallax::BEACH;

/// Il disegno di ogni cosa che si vede.
#[derive(Resource, Default, Debug, Clone)]
pub struct Art {
    pub dinoshark: Handle<Image>,
    pub plate: Handle<Image>,
    pub grass: Handle<Image>,
    pub dirt: Handle<Image>,
    pub bed: Handle<Image>,
    pub sun: Handle<Image>,
    pub moon: Handle<Image>,
    pub star: Handle<Image>,
    pub glitter: Handle<Image>,
    /// I piani dello sfondo, nello stesso ordine di [`BEACH`].
    pub layers: Vec<Handle<Image>>,
    /// Nello stesso ordine di [`Food::ALL`].
    pub foods: Vec<Handle<Image>>,
}

impl Art {
    /// Il disegno di un cibo; quello vuoto se il cibo non ha ancora un disegno caricato.
    #[must_use]
    pub fn food(&self, food: Food) -> Handle<Image> {
        let index = Food::ALL.iter().position(|candidate| *candidate == food);
        index
            .and_then(|index| self.foods.get(index))
            .cloned()
            .unwrap_or_default()
    }
}

/// Il percorso del disegno di un cibo, dentro `assets`.
#[must_use]
pub fn food_path(food: Food) -> String {
    format!("art/food/{}.svg", food.name())
}

/// Carica i disegni all'avvio.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Art>().add_systems(PreStartup, load_art);
    }
}

fn load_art(mut art: ResMut<Art>, assets: Res<AssetServer>) {
    *art = Art {
        dinoshark: assets.load("art/dinoshark.svg"),
        plate: assets.load("art/plate.svg"),
        grass: assets.load("art/grass.svg"),
        dirt: assets.load("art/dirt.svg"),
        bed: assets.load("art/bed.svg"),
        sun: assets.load("art/sun.svg"),
        moon: assets.load("art/moon.svg"),
        star: assets.load("art/star.svg"),
        glitter: assets.load("art/glitter.svg"),
        layers: BEACH.iter().map(|layer| assets.load(layer.path)).collect(),
        foods: Food::ALL
            .into_iter()
            .map(|food| assets.load(food_path(food)))
            .collect(),
    };
}

#[cfg(test)]
mod tests;
