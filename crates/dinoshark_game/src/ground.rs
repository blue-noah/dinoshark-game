//! Le caselle di terra (ADR 0053): si caricano quelle del posto, e di notte anche quelle del posto
//! di domani, così al risveglio sono già pronte.

use bevy::prelude::*;

use crate::art::Art;
use crate::day::{Day, Journey};
use crate::drawing::{self, SvgSettings};
use crate::place::Place;
use crate::view::build_scenery;

/// Carica la terra.
pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            // Prima dello scenario, che nasce così con i disegni giusti.
            load_grounds
                .before(build_scenery)
                .run_if(resource_exists::<AssetServer>)
                .run_if(resource_exists::<Place>)
                .run_if(resource_exists::<Journey>),
        );
    }
}

/// I posti di cui serve la terra: quello di oggi e, di `night`, quello di domani.
#[must_use]
pub fn wanted(today: Place, days_completed: u32, night: bool) -> Vec<Place> {
    let mut places = vec![today];
    let tomorrow = Place::of_day(days_completed + 1);
    if night && tomorrow != today {
        places.push(tomorrow);
    }
    places
}

fn load_grounds(
    place: Res<Place>,
    journey: Res<Journey>,
    day: Option<Res<Day>>,
    assets: Res<AssetServer>,
    mut art: ResMut<Art>,
) {
    let night = day.is_some_and(|day| day.simulation.day_over());
    let wanted = wanted(*place, journey.0.days_completed(), night);
    if !art.has_grounds(&wanted) {
        // Le luci sono già nel disegno: niente volume calcolato.
        art.keep_grounds(&wanted, |path| {
            drawing::load(&assets, path, SvgSettings::default())
        });
    }
}

#[cfg(test)]
mod tests;
