//! I disegni del gioco: i file SVG in `assets/art`. Quasi tutti si caricano all'avvio; quelli del
//! posto e del livello quando servono.

use bevy::prelude::*;
use dinoshark_core::{Food, Species};

use crate::anim::{Frame, frame_path};
use crate::drawing::{self, SvgSettings};
use crate::place::Place;

/// I nomi dei disegni delle isole, nell'ordine dei mondi.
const ISLANDS: [&str; 7] = [
    "red", "orange", "yellow", "green", "blue", "violet", "rainbow",
];

/// Il disegno di ogni cosa che si vede.
#[derive(Resource, Default, Debug, Clone)]
pub struct Art {
    /// I fotogrammi del dinoshark, nello stesso ordine di [`Frame::ALL`].
    pub frames: Vec<Handle<Image>>,
    pub blink: Handle<Image>,
    pub gnam: Handle<Image>,
    pub z: Handle<Image>,
    pub blanket: Handle<Image>,
    /// La pediera del letto, da mettere davanti al dinoshark che dorme.
    pub footboard: Handle<Image>,
    pub nightcap: Handle<Image>,
    pub shadow: Handle<Image>,
    pub frame_corner: Handle<Image>,
    /// I fogli di alberi, erba e quant'altro vive nello sfondo, nell'ordine di [`Place::groves`].
    pub groves: Vec<Vec<Handle<Image>>>,
    /// I particolari dello sfondo di ogni posto, nell'ordine di [`Place::ornaments`].
    pub ornaments: Vec<Vec<Handle<Image>>>,
    pub leaf: Handle<Image>,
    pub snowflake: Handle<Image>,
    /// La bolla: i colori del sapone e il vetro con i riflessi.
    pub bubble_film: Handle<Image>,
    pub bubble_glass: Handle<Image>,
    /// L'acqua delle buche (ADR 0094).
    pub water_pool: Handle<Image>,
    pub water_veil: Handle<Image>,
    pub water_ray: Handle<Image>,
    pub water_wave_back: Handle<Image>,
    pub water_wave_front: Handle<Image>,
    pub water_drop: Handle<Image>,
    pub water_glint: Handle<Image>,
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
    /// Le isole della mappa, una per mondo.
    pub map_islands: Vec<Handle<Image>>,
    pub map_dot: Handle<Image>,
    /// Le dieci cifre dei numeri, il cesto dei cibi, il cuore degli animaletti e i due cartelli del
    /// riepilogo della sera.
    pub digits: Vec<Handle<Image>>,
    pub basket: Handle<Image>,
    pub heart: Handle<Image>,
    pub score_sun: Handle<Image>,
    /// L'altoparlante dell'interruttore del suono, acceso e spento.
    pub sound_on: Handle<Image>,
    pub sound_off: Handle<Image>,
    pub board_today: Handle<Image>,
    pub board_total: Handle<Image>,
    /// I fotogrammi del letto: un respiro della coperta.
    pub beds: Vec<Handle<Image>>,
    /// Il viso del sole, lo stesso con l'occhiolino, e i raggi che gli girano dietro.
    pub sun: Handle<Image>,
    pub sun_wink: Handle<Image>,
    pub sun_rays: Handle<Image>,
    /// La luna che dorme, e che respira.
    pub moon: Handle<Image>,
    pub moon_breath: Handle<Image>,
    pub star: Handle<Image>,
    /// La stellina a cinque punte di quando mangia.
    pub spark: Handle<Image>,
    /// Uno sbuffo di sabbia tondo.
    pub puff: Handle<Image>,
    pub glitter: Handle<Image>,
    /// I piani dello sfondo di ogni posto, nello stesso ordine di [`Place::ALL`] e di
    /// [`Place::layers`].
    pub layers: Vec<Vec<Handle<Image>>>,
    /// I fotogrammi dei cibi che servono adesso (vedi [`Art::keep_foods`]).
    pub foods: Vec<FoodArt>,
    /// I fotogrammi degli animaletti che servono adesso (vedi [`Art::keep_critters`]).
    pub critters: Vec<CritterArt>,
}

/// I fotogrammi di una specie, normali e demoniaci.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CritterArt {
    pub species: Species,
    pub calm: Vec<Handle<Image>>,
    pub demonic: Vec<Handle<Image>>,
}

/// I fotogrammi di un cibo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoodArt {
    pub food: Food,
    pub frames: Vec<Handle<Image>>,
}

impl Art {
    /// Il fotogramma `frame` di un cibo, 0 a riposo; quello vuoto se il cibo non è caricato.
    #[must_use]
    pub fn food(&self, food: Food, frame: usize) -> Handle<Image> {
        self.foods
            .iter()
            .find(|art| art.food == food)
            .and_then(|art| art.frames.get(frame))
            .cloned()
            .unwrap_or_default()
    }

    /// Se sono caricati proprio i cibi `wanted`, in qualunque ordine.
    #[must_use]
    pub fn has_foods(&self, wanted: &[Food]) -> bool {
        self.foods.len() == wanted.len() && self.foods.iter().all(|art| wanted.contains(&art.food))
    }

    /// Tiene i fotogrammi dei soli cibi `wanted`: chiede con `load` quelli che mancano e lascia
    /// andare gli altri (ADR 0051).
    pub fn keep_foods(&mut self, wanted: &[Food], load: impl Fn(String) -> Handle<Image>) {
        self.foods.retain(|art| wanted.contains(&art.food));
        for food in wanted {
            if self.foods.iter().any(|art| art.food == *food) {
                continue;
            }
            self.foods.push(FoodArt {
                food: *food,
                frames: (0..FOOD_FRAMES)
                    .map(|frame| load(food_path(*food, frame)))
                    .collect(),
            });
        }
    }

    /// Il fotogramma `frame` di un animaletto, demoniaco o normale; quello vuoto se la sua specie
    /// non è caricata.
    #[must_use]
    pub fn critter(&self, species: Species, demonic: bool, frame: usize) -> Handle<Image> {
        self.critters
            .iter()
            .find(|art| art.species == species)
            .and_then(|art| {
                let frames = if demonic { &art.demonic } else { &art.calm };
                frames.get(frame)
            })
            .cloned()
            .unwrap_or_default()
    }

    /// Se sono caricate proprio le specie `wanted`, in qualunque ordine.
    #[must_use]
    pub fn has_critters(&self, wanted: &[Species]) -> bool {
        self.critters.len() == wanted.len()
            && self
                .critters
                .iter()
                .all(|art| wanted.contains(&art.species))
    }

    /// Tiene i fotogrammi delle sole specie `wanted`: chiede con `load` quelli che mancano e lascia
    /// andare gli altri. Tutte e cinque le specie sarebbero 37,5 MiB di memoria grafica (ADR 0046).
    pub fn keep_critters(
        &mut self,
        wanted: &[Species],
        mut load: impl FnMut(String) -> Handle<Image>,
    ) {
        self.critters.retain(|art| wanted.contains(&art.species));
        for species in wanted {
            if self.critters.iter().any(|art| art.species == *species) {
                continue;
            }
            let mut frames = |demonic| {
                (0..CRITTER_FRAMES)
                    .map(|frame| load(critter_path(*species, demonic, frame)))
                    .collect()
            };
            self.critters.push(CritterArt {
                species: *species,
                calm: frames(false),
                demonic: frames(true),
            });
        }
    }

    /// Il disegno di un fotogramma del dinoshark; quello vuoto se non è ancora caricato.
    #[must_use]
    pub fn frame(&self, frame: Frame) -> Handle<Image> {
        self.frames.get(frame.index()).cloned().unwrap_or_default()
    }

    /// L'isola del mondo `world` sulla mappa; quella vuota se non è ancora caricata.
    #[must_use]
    pub fn island(&self, world: u32) -> Handle<Image> {
        self.map_islands
            .get(world as usize)
            .cloned()
            .unwrap_or_default()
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

    /// Se sono caricati la terra e lo sfondo dei soli posti `wanted`.
    #[must_use]
    pub fn has_places(&self, wanted: &[Place]) -> bool {
        Place::ALL.iter().all(|place| {
            let loaded = self.grounds.get(place.index());
            loaded.is_some_and(|tiles| !tiles.is_empty()) == wanted.contains(place)
        })
    }

    /// Tiene la terra e lo sfondo dei soli posti `wanted`: chiede con `load` quelli che mancano e
    /// lascia andare gli altri (ADR 0053 e 0056).
    pub fn keep_places(
        &mut self,
        wanted: &[Place],
        load: impl Fn(String, SvgSettings) -> Handle<Image>,
    ) {
        let count = Place::ALL.len();
        self.grounds.resize(count, Vec::new());
        self.layers.resize(count, Vec::new());
        self.ornaments.resize(count, Vec::new());
        self.groves.resize(count, Vec::new());
        for place in Place::ALL {
            let index = place.index();
            if !wanted.contains(&place) {
                self.grounds[index].clear();
                self.layers[index].clear();
                self.ornaments[index].clear();
                self.groves[index].clear();
            } else if self.grounds[index].is_empty() {
                // Le luci della terra sono già nel disegno: niente volume calcolato.
                self.grounds[index] = (0..GROUND_VARIANTS)
                    .flat_map(|variant| (0..GROUND_OPENINGS).map(move |open| (open, variant)))
                    .map(|(open, variant)| {
                        load(ground_path(place, open, variant), SvgSettings::default())
                    })
                    .collect();
                // Alberi e particolari sono sfumati come il piano su cui stanno.
                let layers = place.layers();
                let on_layer = |path: &str, layer: usize| {
                    let blur = layers[layer].blur;
                    load(path.to_owned(), SvgSettings { blur, ..default() })
                };
                self.layers[index] = (0..layers.len())
                    .map(|layer| on_layer(layers[layer].path, layer))
                    .collect();
                self.ornaments[index] = place
                    .ornaments()
                    .iter()
                    .map(|ornament| on_layer(ornament.path, ornament.layer))
                    .collect();
                self.groves[index] = place
                    .groves()
                    .iter()
                    .map(|grove| on_layer(grove.sheet, grove.layer))
                    .collect();
            }
        }
    }

    /// I disegni della giornata: il dinoshark, il posto, i cibi e gli animaletti caricati adesso.
    pub fn of_the_day(&self) -> impl Iterator<Item = &Handle<Image>> {
        let places = [&self.grounds, &self.layers, &self.ornaments, &self.groves];
        places
            .into_iter()
            .flatten()
            .flatten()
            .chain(&self.frames)
            .chain(&self.beds)
            .chain(self.foods.iter().flat_map(|art| &art.frames))
            .chain(
                self.critters
                    .iter()
                    .flat_map(|art| art.calm.iter().chain(&art.demonic)),
            )
    }

    /// Il piano `index` dello sfondo del posto.
    #[must_use]
    pub fn layer(&self, place: Place, index: usize) -> Handle<Image> {
        pick(&self.layers, place, index)
    }

    /// Il particolare `index` dello sfondo del posto.
    #[must_use]
    pub fn ornament(&self, place: Place, index: usize) -> Handle<Image> {
        pick(&self.ornaments, place, index)
    }

    /// Il fotogramma `frame` del letto; quello vuoto se non è ancora caricato.
    #[must_use]
    pub fn bed(&self, frame: usize) -> Handle<Image> {
        self.beds.get(frame).cloned().unwrap_or_default()
    }

    /// Il foglio `index` di quello che vive nello sfondo del posto.
    #[must_use]
    pub fn grove(&self, place: Place, index: usize) -> Handle<Image> {
        pick(&self.groves, place, index)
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

/// I fotogrammi del letto.
pub const BED_FRAMES: usize = 8;

/// I fotogrammi del movimento di un cibo.
pub const FOOD_FRAMES: usize = 8;

/// Il percorso di un fotogramma di un cibo, dentro `assets`.
#[must_use]
pub fn food_path(food: Food, frame: usize) -> String {
    format!("art/food/{}_{frame}.svg", food.name())
}

/// I fotogrammi del ciclo di un animaletto: un passo intero, o un battito d'ali.
pub const CRITTER_FRAMES: usize = 8;

/// Il percorso di un fotogramma di un animaletto, dentro `assets`.
#[must_use]
pub fn critter_path(species: Species, demonic: bool, frame: usize) -> String {
    let suffix = if demonic { "_demon" } else { "" };
    format!("art/critters/{}{suffix}_{frame}.svg", species.name())
}

/// Carica i disegni all'avvio.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Art>().add_systems(PreStartup, load_art);
    }
}

pub(crate) fn load_art(mut art: ResMut<Art>, assets: Res<AssetServer>) {
    *art = all(|path, settings| drawing::load(&assets, path, settings));
}

/// Tutti i disegni dell'avvio, chiesti uno per uno a `load`: il gioco li carica, la build web li
/// converte (`examples/bake.rs`).
pub fn all(load: impl Fn(String, SvgSettings) -> Handle<Image>) -> Art {
    let plain = |path: &str| load(path.to_owned(), SvgSettings::default());
    // Con il volume: i bordi in luce e in ombra.
    let rounded = |path: &str| {
        load(
            path.to_owned(),
            SvgSettings {
                volume: true,
                ..default()
            },
        )
    };
    Art {
        // Il dinoshark ha già le sue luci e le sue ombre: niente volume calcolato (ADR 0043).
        frames: Frame::ALL
            .iter()
            .map(|frame| plain(&frame_path(*frame)))
            .collect(),
        blink: plain("art/dinoshark/blink.svg"),
        gnam: plain("art/dinoshark/gnam.svg"),
        z: plain("art/z.svg"),
        blanket: plain("art/bed/blanket.svg"),
        footboard: plain("art/bed/footboard.svg"),
        nightcap: plain("art/nightcap.svg"),
        shadow: plain("art/shadow.svg"),
        frame_corner: plain("art/frame_corner.svg"),
        leaf: plain("art/leaf.svg"),
        snowflake: plain("art/snowflake.svg"),
        bubble_film: plain("art/bubble/film.svg"),
        bubble_glass: plain("art/bubble/glass.svg"),
        water_pool: plain("art/water/pool.svg"),
        water_veil: plain("art/water/veil.svg"),
        water_ray: plain("art/water/ray.svg"),
        water_wave_back: plain("art/water/wave_back.svg"),
        water_wave_front: plain("art/water/wave_front.svg"),
        water_drop: plain("art/water/drop.svg"),
        water_glint: plain("art/water/glint.svg"),
        plate: rounded("art/plate.svg"),
        bridge: rounded("art/bridge.svg"),
        bridge_end: rounded("art/bridge_end.svg"),
        touch_stick: plain("art/touch_stick.svg"),
        touch_knob: plain("art/touch_knob.svg"),
        touch_jump: plain("art/touch_jump.svg"),
        map_button: plain("art/map/button.svg"),
        // Le isole hanno già le loro luci (ADR 0090).
        map_islands: ISLANDS
            .iter()
            .map(|world| plain(&format!("art/map/{world}.svg")))
            .collect(),
        map_dot: plain("art/map/dot.svg"),
        digits: (0..10)
            .map(|digit| plain(&format!("art/score/digit_{digit}.svg")))
            .collect(),
        basket: plain("art/score/basket.svg"),
        heart: plain("art/score/heart.svg"),
        score_sun: plain("art/score/sun.svg"),
        sound_on: plain("art/title/sound_on.svg"),
        sound_off: plain("art/title/sound_off.svg"),
        board_today: plain("art/score/today.svg"),
        board_total: plain("art/score/total.svg"),
        // Anche il letto ha già le sue luci (ADR 0048).
        beds: (0..BED_FRAMES)
            .map(|frame| plain(&format!("art/bed/bed_{frame}.svg")))
            .collect(),
        sun: plain("art/sun.svg"),
        sun_wink: plain("art/sun_wink.svg"),
        sun_rays: plain("art/sun_rays.svg"),
        moon: plain("art/moon.svg"),
        moon_breath: plain("art/moon_breath.svg"),
        star: plain("art/star.svg"),
        spark: plain("art/spark.svg"),
        puff: plain("art/puff.svg"),
        glitter: plain("art/glitter.svg"),
        // La terra e lo sfondo si caricano con il posto, i cibi e gli animaletti con il livello.
        grounds: Vec::new(),
        layers: Vec::new(),
        ornaments: Vec::new(),
        groves: Vec::new(),
        foods: Vec::new(),
        critters: Vec::new(),
    }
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

#[cfg(test)]
mod tests;
