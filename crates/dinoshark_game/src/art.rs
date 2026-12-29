//! I disegni del gioco: i file SVG in `assets/art`, caricati una volta all'avvio.

use bevy::asset::AssetPath;
use bevy::prelude::*;
use dinoshark_core::{Food, Species};

use crate::anim::{Frame, frame_path};
use crate::place::Place;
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
    /// I tronchi e le chiome degli alberi, nello stesso ordine di [`Place::ALL`].
    pub trunks: Vec<Handle<Image>>,
    pub crowns: Vec<Handle<Image>>,
    pub leaf: Handle<Image>,
    pub snowflake: Handle<Image>,
    pub bubble: Handle<Image>,
    pub plate: Handle<Image>,
    /// Le caselle di terra di ogni posto, nello stesso ordine di [`Place::ALL`], una per
    /// combinazione di lati liberi e variante: prima le 16 della prima variante, poi le altre.
    pub grounds: Vec<Vec<Handle<Image>>>,
    pub bridge: Handle<Image>,
    pub bridge_end: Handle<Image>,
    pub touch_stick: Handle<Image>,
    pub touch_knob: Handle<Image>,
    pub touch_jump: Handle<Image>,
    /// Il pulsante della mappa dei mondi, l'isola da colorare, quella arcobaleno e un passo del
    /// sentiero.
    pub map_button: Handle<Image>,
    pub map_island: Handle<Image>,
    pub map_rainbow: Handle<Image>,
    pub map_dot: Handle<Image>,
    pub bed: Handle<Image>,
    pub sun: Handle<Image>,
    pub moon: Handle<Image>,
    pub star: Handle<Image>,
    /// Uno sbuffo di sabbia tondo.
    pub puff: Handle<Image>,
    pub glitter: Handle<Image>,
    /// I piani dello sfondo di ogni posto, nello stesso ordine di [`Place::ALL`] e di
    /// [`Place::layers`].
    pub layers: Vec<Vec<Handle<Image>>>,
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

    /// La casella di terra del posto con i lati liberi `open`, nella variante `variant`; se la
    /// variante manca, la prima.
    #[must_use]
    pub fn ground(&self, place: Place, open: u8, variant: u8) -> Handle<Image> {
        if open >= GROUND_OPENINGS {
            return Handle::default();
        }
        let chosen = usize::from(variant) * usize::from(GROUND_OPENINGS) + usize::from(open);
        let has = |index: usize| {
            self.grounds
                .get(place.index())
                .is_some_and(|grounds| index < grounds.len())
        };
        pick(
            &self.grounds,
            place,
            if has(chosen) {
                chosen
            } else {
                usize::from(open)
            },
        )
    }

    /// Il piano `index` dello sfondo del posto.
    #[must_use]
    pub fn layer(&self, place: Place, index: usize) -> Handle<Image> {
        pick(&self.layers, place, index)
    }

    /// Il tronco degli alberi del posto.
    #[must_use]
    pub fn trunk(&self, place: Place) -> Handle<Image> {
        self.trunks.get(place.index()).cloned().unwrap_or_default()
    }

    /// La chioma degli alberi del posto.
    #[must_use]
    pub fn crown(&self, place: Place) -> Handle<Image> {
        self.crowns.get(place.index()).cloned().unwrap_or_default()
    }
}

/// Il disegno `index` del posto; quello vuoto se non è ancora caricato.
fn pick(drawings: &[Vec<Handle<Image>>], place: Place, index: usize) -> Handle<Image> {
    drawings
        .get(place.index())
        .and_then(|drawings| drawings.get(index))
        .cloned()
        .unwrap_or_default()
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
        // Il dinoshark ha già le sue luci e le sue ombre: niente volume calcolato (ADR 0043).
        frames: Frame::ALL
            .iter()
            .map(|frame| assets.load(frame_path(*frame)))
            .collect(),
        blink: assets.load("art/dinoshark/blink.svg"),
        gnam: assets.load("art/dinoshark/gnam.svg"),
        z: assets.load("art/z.svg"),
        blanket: rounded(&assets, "art/blanket.svg"),
        nightcap: assets.load("art/nightcap.svg"),
        shadow: assets.load("art/shadow.svg"),
        frame_corner: assets.load("art/frame_corner.svg"),
        trunks: Place::ALL
            .map(|place| blurred(&assets, place.grove().trunk_path, grove_blur(place)))
            .to_vec(),
        crowns: Place::ALL
            .map(|place| blurred(&assets, place.grove().crown_path, grove_blur(place)))
            .to_vec(),
        leaf: assets.load("art/leaf.svg"),
        snowflake: assets.load("art/snowflake.svg"),
        bubble: assets.load("art/bubble.svg"),
        plate: rounded(&assets, "art/plate.svg"),
        grounds: Place::ALL
            .map(|place| {
                let assets: &AssetServer = &assets;
                (0..GROUND_VARIANTS)
                    .flat_map(|variant| {
                        (0..GROUND_OPENINGS)
                            .map(move |open| rounded(assets, ground_path(place, open, variant)))
                    })
                    .collect()
            })
            .to_vec(),
        bridge: rounded(&assets, "art/bridge.svg"),
        bridge_end: rounded(&assets, "art/bridge_end.svg"),
        touch_stick: assets.load("art/touch_stick.svg"),
        touch_knob: assets.load("art/touch_knob.svg"),
        touch_jump: assets.load("art/touch_jump.svg"),
        map_button: assets.load("art/map/button.svg"),
        map_island: rounded(&assets, "art/map/island.svg"),
        map_rainbow: rounded(&assets, "art/map/rainbow.svg"),
        map_dot: assets.load("art/map/dot.svg"),
        bed: rounded(&assets, "art/bed.svg"),
        sun: assets.load("art/sun.svg"),
        moon: assets.load("art/moon.svg"),
        star: assets.load("art/star.svg"),
        puff: assets.load("art/puff.svg"),
        glitter: assets.load("art/glitter.svg"),
        layers: Place::ALL
            .map(|place| {
                place
                    .layers()
                    .iter()
                    .map(|layer| blurred(&assets, layer.path, layer.blur))
                    .collect()
            })
            .to_vec(),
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

/// Le combinazioni di lati liberi di una casella di terra.
pub const GROUND_OPENINGS: u8 = 16;
/// Le varianti di ogni casella di terra, con i sassolini in punti diversi.
pub const GROUND_VARIANTS: u8 = 2;

/// Il disegno della casella di terra del posto con i lati liberi `open`, nella variante
/// `variant`: la prima non ha suffisso, la seconda `_b`.
#[must_use]
pub fn ground_path(place: Place, open: u8, variant: u8) -> String {
    let suffix = if variant == 0 { "" } else { "_b" };
    format!("art/ground/{}/ground_{open:02}{suffix}.svg", place.name())
}

/// Gli alberi sono sfumati come il piano su cui stanno.
fn grove_blur(place: Place) -> u8 {
    place.layers()[place.grove().layer].blur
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
