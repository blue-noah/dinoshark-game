//! I disegni del gioco: i file SVG in `assets/art`, caricati una volta all'avvio.

use bevy::prelude::*;
use dinoshark_core::{Food, Species};

use crate::anim::{Frame, frame_path};
use crate::parallax::BEACH;
use crate::svg_asset::SvgSettings;

/// Il disegno di ogni cosa che si vede.
#[derive(Resource, Default, Debug, Clone)]
pub struct Art {
    /// I fotogrammi del dinoshark, nello stesso ordine di [`Frame::ALL`].
    pub frames: Vec<Handle<Image>>,
    pub blink: Handle<Image>,
    pub gnam: Handle<Image>,
    pub z: Handle<Image>,
    pub blanket: Handle<Image>,
    pub nightcap: Handle<Image>,
    pub shadow: Handle<Image>,
    pub bubble: Handle<Image>,
    pub plate: Handle<Image>,
    pub grass: Handle<Image>,
    pub dirt: Handle<Image>,
    pub bridge: Handle<Image>,
    pub bridge_end: Handle<Image>,
    pub touch_stick: Handle<Image>,
    pub touch_knob: Handle<Image>,
    pub touch_jump: Handle<Image>,
    pub bed: Handle<Image>,
    pub sun: Handle<Image>,
    pub moon: Handle<Image>,
    pub star: Handle<Image>,
    pub glitter: Handle<Image>,
    /// I piani dello sfondo, nello stesso ordine di [`BEACH`].
    pub layers: Vec<Handle<Image>>,
    /// Nello stesso ordine di [`Food::ALL`].
    pub foods: Vec<Handle<Image>>,
    /// Gli animaletti normali e quelli demoniaci, nello stesso ordine di [`Species::ALL`].
    pub critters: Vec<Handle<Image>>,
    pub demons: Vec<Handle<Image>>,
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

    /// Il disegno di un animaletto, demoniaco o normale; quello vuoto se non è ancora caricato.
    #[must_use]
    pub fn critter(&self, species: Species, demonic: bool) -> Handle<Image> {
        let drawings = if demonic {
            &self.demons
        } else {
            &self.critters
        };
        let index = Species::ALL
            .iter()
            .position(|candidate| *candidate == species);
        index
            .and_then(|index| drawings.get(index))
            .cloned()
            .unwrap_or_default()
    }

    /// Il disegno di un fotogramma del dinoshark; quello vuoto se non è ancora caricato.
    #[must_use]
    pub fn frame(&self, frame: Frame) -> Handle<Image> {
        self.frames.get(frame.index()).cloned().unwrap_or_default()
    }
}

/// Il percorso del disegno di un cibo, dentro `assets`.
#[must_use]
pub fn food_path(food: Food) -> String {
    format!("art/food/{}.svg", food.name())
}

/// Il percorso del disegno di un animaletto, dentro `assets`.
#[must_use]
pub fn critter_path(species: Species, demonic: bool) -> String {
    let suffix = if demonic { "_demon" } else { "" };
    format!("art/critters/{}{suffix}.svg", species.name())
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
        frames: Frame::ALL
            .iter()
            .map(|frame| assets.load(frame_path(*frame)))
            .collect(),
        blink: assets.load("art/dinoshark/blink.svg"),
        gnam: assets.load("art/dinoshark/gnam.svg"),
        z: assets.load("art/z.svg"),
        blanket: assets.load("art/blanket.svg"),
        nightcap: assets.load("art/nightcap.svg"),
        shadow: assets.load("art/shadow.svg"),
        bubble: assets.load("art/bubble.svg"),
        plate: assets.load("art/plate.svg"),
        grass: assets.load("art/grass.svg"),
        dirt: assets.load("art/dirt.svg"),
        bridge: assets.load("art/bridge.svg"),
        bridge_end: assets.load("art/bridge_end.svg"),
        touch_stick: assets.load("art/touch_stick.svg"),
        touch_knob: assets.load("art/touch_knob.svg"),
        touch_jump: assets.load("art/touch_jump.svg"),
        bed: assets.load("art/bed.svg"),
        sun: assets.load("art/sun.svg"),
        moon: assets.load("art/moon.svg"),
        star: assets.load("art/star.svg"),
        glitter: assets.load("art/glitter.svg"),
        layers: BEACH
            .iter()
            .map(|layer| {
                let blur = layer.blur;
                assets
                    .load_builder()
                    .with_settings(move |settings: &mut SvgSettings| settings.blur = blur)
                    .load(layer.path)
            })
            .collect(),
        foods: Food::ALL
            .into_iter()
            .map(|food| assets.load(food_path(food)))
            .collect(),
        critters: Species::ALL
            .into_iter()
            .map(|species| assets.load(critter_path(species, false)))
            .collect(),
        demons: Species::ALL
            .into_iter()
            .map(|species| assets.load(critter_path(species, true)))
            .collect(),
    };
}

#[cfg(test)]
mod tests;
