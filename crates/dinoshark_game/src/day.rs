//! La giornata in corso: lo shell fa avanzare la simulazione del core a passo fisso (ADR 0003).

use bevy::prelude::*;
use dinoshark_core::{Event, Intent, Level, Simulation, Tuning};

use crate::level_asset::{CurrentLevel, LevelSource};

/// Passi di notte prima che il dinoshark si svegli per una nuova giornata: 3 secondi.
pub const NIGHT_TICKS: u32 = 180;

/// La giornata in corso.
#[derive(Resource)]
pub struct Day {
    pub simulation: Simulation,
    /// Dove era il dinoshark al passo precedente: il rendering interpola da qui.
    pub previous_position: Vec2,
    /// Passi trascorsi da quando il dinoshark è andato a letto.
    pub night_ticks: u32,
}

impl Day {
    /// Una giornata appena iniziata su `level`.
    #[must_use]
    pub fn new(level: Level) -> Self {
        let simulation = Simulation::new(level, Tuning::default());
        let previous_position = simulation.dinoshark().position;
        Self {
            simulation,
            previous_position,
            night_ticks: 0,
        }
    }
}

/// L'intenzione del giocatore per il prossimo passo.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerIntent(pub Intent);

/// Qualcosa che è successo nella giornata: il feedback ci reagisce.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayEvent(pub Event);

/// È iniziata una nuova giornata: la vista del livello va ricostruita.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayStarted;

/// Fa partire le giornate e le fa avanzare.
pub struct DayPlugin;

impl Plugin for DayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerIntent>()
            .add_message::<DayEvent>()
            .add_message::<DayStarted>()
            .add_systems(
                Update,
                start_day_from_level.run_if(resource_exists::<CurrentLevel>),
            )
            .add_systems(FixedUpdate, advance_day.run_if(resource_exists::<Day>));
    }
}

/// Inizia una giornata quando il livello è caricato o quando il suo file cambia.
fn start_day_from_level(
    mut commands: Commands,
    mut asset_events: MessageReader<AssetEvent<LevelSource>>,
    sources: Res<Assets<LevelSource>>,
    current: Res<CurrentLevel>,
    mut started: MessageWriter<DayStarted>,
) {
    for event in asset_events.read() {
        let changed = event.is_added(&current.0) || event.is_modified(&current.0);
        let Some(source) = sources.get(&current.0).filter(|_| changed) else {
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

/// Un passo della giornata; di notte conta il tempo fino al risveglio.
fn advance_day(
    mut day: ResMut<Day>,
    intent: Res<PlayerIntent>,
    mut events: MessageWriter<DayEvent>,
    mut started: MessageWriter<DayStarted>,
) {
    if day.simulation.day_over() {
        day.night_ticks += 1;
        if day.night_ticks >= NIGHT_TICKS {
            *day = Day::new(day.simulation.level().clone());
            started.write(DayStarted);
        }
        return;
    }
    day.previous_position = day.simulation.dinoshark().position;
    events.write_batch(day.simulation.step(intent.0).into_iter().map(DayEvent));
}

#[cfg(test)]
mod tests;
