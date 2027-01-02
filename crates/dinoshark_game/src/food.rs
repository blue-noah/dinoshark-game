//! I cibi si muovono sempre (ADR 0051): otto fotogrammi a testa, ognuno al suo tempo. Si caricano
//! solo quelli del livello, e di notte anche quelli di domani.

use bevy::prelude::*;
use dinoshark_core::{Food, Level};

use crate::art::{Art, FOOD_FRAMES};
use crate::day::{Day, Journey, tomorrow};
use crate::drawing::{self, SvgSettings};
use crate::level_asset::{LevelSource, Levels};
use crate::ready::settled;
use crate::view::{FoodSprite, build_scenery};

/// Quanto dura il giro dei fotogrammi di un cibo.
pub const FOOD_SECONDS: f32 = 1.1;
/// Di quanto un cibo è avanti rispetto a quello prima, in giri: vicini, si muovono diversi.
const FOOD_LAG: f32 = 0.38;

/// Carica e anima i cibi.
pub struct FoodPlugin;

impl Plugin for FoodPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                // Prima dello scenario, che nasce così con i disegni giusti.
                load_foods
                    .before(build_scenery)
                    .run_if(resource_exists::<AssetServer>),
                animate_foods.after(build_scenery),
            )
                .run_if(resource_exists::<Day>),
        );
    }
}

/// Il fotogramma del cibo `index` dopo `seconds`.
#[must_use]
pub fn food_frame(seconds: f32, index: usize) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let frame = ((seconds / FOOD_SECONDS + index as f32 * FOOD_LAG) * FOOD_FRAMES as f32) as usize;
    frame % FOOD_FRAMES
}

/// I cibi che servono: quelli di `today` e, di notte, anche quelli di `tomorrow`, così al risveglio
/// i disegni sono già pronti.
#[must_use]
pub fn wanted(today: &Level, tomorrow: Option<&Level>) -> Vec<Food> {
    let mut foods = Vec::new();
    for level in std::iter::once(today).chain(tomorrow) {
        for (_, one) in level.foods() {
            if !foods.contains(one) {
                foods.push(*one);
            }
        }
    }
    foods
}

/// Carica i disegni dei cibi del livello, e di notte quelli del livello di domani.
pub(crate) fn load_foods(
    day: Res<Day>,
    journey: Option<Res<Journey>>,
    levels: Option<Res<Levels>>,
    sources: Option<Res<Assets<LevelSource>>>,
    assets: Res<AssetServer>,
    mut art: ResMut<Art>,
) {
    let tomorrow = tomorrow(
        &day,
        journey.as_deref(),
        levels.as_deref(),
        sources.as_deref(),
    );
    let wanted = wanted(day.simulation.level(), tomorrow.as_ref());
    if !art.has_foods(&wanted) {
        // Le luci sono già nel disegno: niente volume calcolato.
        art.keep_foods(&wanted, |path| {
            drawing::load(&assets, path, SvgSettings::default())
        });
    }
}

/// Dà a ogni cibo del livello il fotogramma di adesso, anche mentre vola verso la bocca.
fn animate_foods(
    day: Res<Day>,
    art: Res<Art>,
    time: Res<Time>,
    assets: Option<Res<AssetServer>>,
    mut sprites: Query<(&FoodSprite, &mut Sprite)>,
) {
    let foods = day.simulation.level().foods();
    let seconds = time.elapsed_secs_wrapped();
    for (food, mut sprite) in &mut sprites {
        // Un cibo che il livello nuovo non ha più tiene il suo disegno.
        if let Some((_, kind)) = foods.get(food.0) {
            let image = art.food(*kind, food_frame(seconds, food.0));
            // Come per gli animaletti: un fotogramma non ancora arrivato non si vedrebbe.
            if sprite.image != image && assets.as_ref().is_none_or(|all| settled(all, &image)) {
                sprite.image = image;
            }
        }
    }
}

#[cfg(test)]
mod tests;
