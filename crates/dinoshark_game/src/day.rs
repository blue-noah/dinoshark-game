//! La giornata in corso: lo shell fa avanzare la simulazione del core a passo fisso (ADR 0003).

use bevy::prelude::*;
use dinoshark_core::{Event, Intent, Level, Progress, Rainbow, Simulation, Tuning};

use crate::level_asset::{LevelSource, Levels};
use crate::place::Place;

/// Passi di notte prima che il dinoshark si svegli per una nuova giornata: 7 secondi, il tempo
/// del riepilogo della sera.
pub const NIGHT_TICKS: u32 = 420;

/// La giornata in corso.
#[derive(Resource)]
pub struct Day {
    pub simulation: Simulation,
    /// Dove era il dinoshark al passo precedente: il rendering interpola da qui.
    pub previous_position: Vec2,
    /// Dove erano gli animaletti al passo precedente, nell'ordine di [`Simulation::critters`].
    pub previous_critters: Vec<Vec2>,
    /// Passi trascorsi da quando il dinoshark è andato a letto.
    pub night_ticks: u32,
}

impl Day {
    /// Una giornata appena iniziata su `level`.
    #[must_use]
    pub fn new(level: Level) -> Self {
        let simulation = Simulation::new(level, Tuning::default());
        let previous_position = simulation.dinoshark().position;
        let previous_critters = critter_positions(&simulation);
        Self {
            simulation,
            previous_position,
            previous_critters,
            night_ticks: 0,
        }
    }
}

/// Dove sono gli animaletti adesso.
fn critter_positions(simulation: &Simulation) -> Vec<Vec2> {
    simulation
        .critters()
        .iter()
        .map(|critter| critter.position)
        .collect()
}

/// L'intenzione del giocatore per il prossimo passo.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerIntent(pub Intent);

/// Qualcosa che è successo nella giornata: il feedback ci reagisce.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayEvent(pub Event);

/// Il dinoshark si è svegliato alla fine di un mondo: si accende la placca di questo colore.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlateLit(pub Rainbow);

/// Fin dove è arrivato il giocatore, tra una giornata e l'altra.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Journey(pub Progress);

/// È iniziata una nuova giornata: la vista del livello va ricostruita.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayStarted;

/// Fa partire le giornate e le fa avanzare.
pub struct DayPlugin;

impl Plugin for DayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerIntent>()
            .init_resource::<Place>()
            .init_resource::<Journey>()
            .add_message::<DayEvent>()
            .add_message::<PlateLit>()
            .add_message::<DayStarted>()
            .add_systems(
                Update,
                start_day_from_level.run_if(resource_exists::<Levels>),
            )
            .add_systems(FixedUpdate, advance_day.run_if(resource_exists::<Day>));
    }
}

/// Inizia una giornata quando il livello è caricato o quando il suo file cambia.
fn start_day_from_level(
    mut commands: Commands,
    mut asset_events: MessageReader<AssetEvent<LevelSource>>,
    sources: Res<Assets<LevelSource>>,
    levels: Res<Levels>,
    place: Res<Place>,
    mut started: MessageWriter<DayStarted>,
) {
    let Some(current) = levels.of(*place) else {
        return;
    };
    for event in asset_events.read() {
        let changed = event.is_added(current) || event.is_modified(current);
        let Some(source) = sources.get(current).filter(|_| changed) else {
            continue;
        };
        match Level::from_ascii(&source.0) {
            Ok(level) => {
                commands.insert_resource(Day::new(level));
                started.write(DayStarted);
            }
            Err(error) => error!("livello non valido: {error}"),
        }
    }
}

/// Un passo della giornata; di notte conta il tempo fino al risveglio, che completa la giornata.
#[allow(
    clippy::too_many_arguments,
    reason = "la notte porta al livello del posto dopo"
)]
fn advance_day(
    mut day: ResMut<Day>,
    mut place: ResMut<Place>,
    levels: Option<Res<Levels>>,
    sources: Option<Res<Assets<LevelSource>>>,
    intent: Res<PlayerIntent>,
    mut journey: ResMut<Journey>,
    mut events: MessageWriter<DayEvent>,
    mut started: MessageWriter<DayStarted>,
    mut plates: MessageWriter<PlateLit>,
) {
    if day.simulation.day_over() {
        day.night_ticks += 1;
        if day.night_ticks >= NIGHT_TICKS {
            if let Some(color) = journey.0.complete_day() {
                plates.write(PlateLit(color));
            }
            let next = Place::of_day(journey.0.days_completed());
            let level = levels
                .as_deref()
                .zip(sources.as_deref())
                .and_then(|(levels, sources)| sources.get(levels.of(next)?))
                .and_then(|source| Level::from_ascii(&source.0).ok());
            // Se il livello del posto dopo non c'è, si resta dove si è.
            if let Some(level) = level {
                place.set_if_neq(next);
                *day = Day::new(level);
            } else {
                *day = Day::new(day.simulation.level().clone());
            }
            started.write(DayStarted);
        }
        return;
    }
    day.previous_position = day.simulation.dinoshark().position;
    day.previous_critters = critter_positions(&day.simulation);
    events.write_batch(day.simulation.step(intent.0).into_iter().map(DayEvent));
}

#[cfg(test)]
mod tests;
