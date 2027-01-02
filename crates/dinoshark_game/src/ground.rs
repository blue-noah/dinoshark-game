//! I disegni del posto (ADR 0053 e 0056): si caricano la terra e lo sfondo di oggi, e di notte anche
//! quelli di domani, così al risveglio sono già pronti.

use bevy::prelude::*;

use crate::art::Art;
use crate::day::{Day, Journey};
use crate::drawing;
use crate::parallax::spawn_backdrop;
use crate::place::Place;
use crate::view::build_scenery;

/// Carica la terra e lo sfondo.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            // Prima dello scenario e dello sfondo, che nascono così con i disegni giusti.
            load_places
                .before(build_scenery)
                .before(spawn_backdrop)
                .run_if(resource_exists::<AssetServer>)
                .run_if(resource_exists::<Place>)
                .run_if(resource_exists::<Journey>),
        );
    }
}

/// I posti di cui servono i disegni: quello di oggi e, di `night`, quello di domani.
#[must_use]
pub fn wanted(today: Place, days_completed: u32, night: bool) -> Vec<Place> {
    let mut places = vec![today];
    let tomorrow = Place::of_day(days_completed + 1);
    if night && tomorrow != today {
        places.push(tomorrow);
    }
    places
}

pub(crate) fn load_places(
    place: Res<Place>,
    journey: Res<Journey>,
    day: Option<Res<Day>>,
    assets: Res<AssetServer>,
    mut art: ResMut<Art>,
) {
    let night = day.is_some_and(|day| day.simulation.day_over());
    let wanted = wanted(*place, journey.0.days_completed(), night);
    if !art.has_places(&wanted) {
        art.keep_places(&wanted, |path, settings| {
            drawing::load(&assets, path, settings)
        });
    }
}

#[cfg(test)]
mod tests;
