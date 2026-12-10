//! I disegni del gioco: i file SVG in `assets/art`, caricati una volta all'avvio.

use bevy::asset::AssetPath;
use bevy::prelude::*;
use dinoshark_core::{Food, Species};

use crate::anim::{Frame, frame_path};
use crate::palms::PALM_LAYER;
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
    pub frame_corner: Handle<Image>,
    pub palm_trunk: Handle<Image>,
    pub palm_crown: Handle<Image>,
    pub bubble: Handle<Image>,
    pub plate: Handle<Image>,
    /// Le caselle di terra, una per combinazione di lati liberi.
    pub grounds: Vec<Handle<Image>>,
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

    /// La casella di terra con i lati liberi `open`.
    #[must_use]
    pub fn ground(&self, open: u8) -> Handle<Image> {
        self.grounds
            .get(usize::from(open))
            .cloned()
            .unwrap_or_default()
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
            .map(|frame| rounded(&assets, frame_path(*frame)))
            .collect(),
        blink: assets.load("art/dinoshark/blink.svg"),
        gnam: assets.load("art/dinoshark/gnam.svg"),
        z: assets.load("art/z.svg"),
        blanket: rounded(&assets, "art/blanket.svg"),
        nightcap: assets.load("art/nightcap.svg"),
        shadow: assets.load("art/shadow.svg"),
        frame_corner: assets.load("art/frame_corner.svg"),
        palm_trunk: blurred(&assets, "art/beach/palm_trunk.svg", BEACH[PALM_LAYER].blur),
        palm_crown: blurred(&assets, "art/beach/palm_crown.svg", BEACH[PALM_LAYER].blur),
        bubble: assets.load("art/bubble.svg"),
        plate: rounded(&assets, "art/plate.svg"),
        grounds: (0..16)
            .map(|open| rounded(&assets, ground_path(open)))
            .collect(),
        bridge: rounded(&assets, "art/bridge.svg"),
        bridge_end: rounded(&assets, "art/bridge_end.svg"),
        touch_stick: assets.load("art/touch_stick.svg"),
        touch_knob: assets.load("art/touch_knob.svg"),
        touch_jump: assets.load("art/touch_jump.svg"),
        bed: rounded(&assets, "art/bed.svg"),
        sun: assets.load("art/sun.svg"),
        moon: assets.load("art/moon.svg"),
        star: assets.load("art/star.svg"),
        glitter: assets.load("art/glitter.svg"),
        layers: BEACH
            .iter()
            .map(|layer| blurred(&assets, layer.path, layer.blur))
            .collect(),
        foods: Food::ALL
            .into_iter()
            .map(|food| rounded(&assets, food_path(food)))
            .collect(),
        critters: Species::ALL
            .into_iter()
            .map(|species| rounded(&assets, critter_path(species, false)))
            .collect(),
        demons: Species::ALL
            .into_iter()
            .map(|species| rounded(&assets, critter_path(species, true)))
            .collect(),
    };
}

/// Il disegno della casella di terra con i lati liberi `open`.
#[must_use]
pub fn ground_path(open: u8) -> String {
    format!("art/ground/ground_{open:02}.svg")
}

/// Un disegno con il volume: i bordi in luce e in ombra.
fn rounded(assets: &AssetServer, path: impl Into<AssetPath<'static>>) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(|settings: &mut SvgSettings| settings.volume = true)
        .load(path)
}

/// Un disegno sfumato di `blur` unità, come il piano dello sfondo a cui appartiene.
fn blurred(assets: &AssetServer, path: &'static str, blur: u8) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(move |settings: &mut SvgSettings| settings.blur = blur)
        .load(path)
}

#[cfg(test)]
mod tests;
