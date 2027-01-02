//! La giornata aspetta i suoi disegni (ADR 0100): con una rete o un telefono lenti arrivano uno alla
//! volta, e il gioco si comporrebbe a pezzi, con gli animaletti che lampeggiano tra i fotogrammi
//! già arrivati e quelli no.

use bevy::asset::LoadState;
use bevy::prelude::*;

use crate::art::Art;
use crate::critter::load_critters;
use crate::day::Day;
use crate::food::load_foods;
use crate::ground::load_places;
use crate::place::Place;

/// Se i disegni della giornata ci sono tutti; di notte, anche quelli di domani. Senza chi li carica,
/// come nei test, non c'è niente da aspettare.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawingsReady(pub bool);

impl Default for DrawingsReady {
    fn default() -> Self {
        Self(true)
    }
}

/// Controlla a ogni fotogramma se i disegni sono arrivati.
pub struct ReadyPlugin;

impl Plugin for ReadyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DrawingsReady>().add_systems(
            Update,
            check_drawings
                .after(load_critters)
                .after(load_foods)
                .after(load_places)
                .run_if(resource_exists::<AssetServer>),
        );
    }
}

/// Il disegno è arrivato, o non arriverà: aspettarlo ancora non serve.
#[must_use]
pub fn settled(assets: &AssetServer, image: &Handle<Image>) -> bool {
    !matches!(
        assets.get_load_state(image),
        Some(LoadState::NotLoaded | LoadState::Loading)
    )
}

/// Se sono già stati chiesti i disegni che servono a `day` nel posto `place`.
#[must_use]
pub fn asked(art: &Art, day: &Day, place: Place) -> bool {
    let level = day.simulation.level();
    let food = |one| art.foods.iter().any(|art| art.food == one);
    let species = |one| art.critters.iter().any(|art| art.species == one);
    level.foods().iter().all(|(_, one)| food(*one))
        && level.critters().iter().all(|(_, one)| species(*one))
        && art
            .grounds
            .get(place.index())
            .is_some_and(|tiles| !tiles.is_empty())
}

fn check_drawings(
    art: Res<Art>,
    assets: Res<AssetServer>,
    day: Option<Res<Day>>,
    place: Res<Place>,
    mut ready: ResMut<DrawingsReady>,
) {
    let all = day.is_some_and(|day| asked(&art, &day, *place))
        && art.of_the_day().all(|image| settled(&assets, image));
    ready.set_if_neq(DrawingsReady(all));
}

#[cfg(test)]
mod tests;
