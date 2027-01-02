//! La giornata in corso: lo shell fa avanzare la simulazione del core a passo fisso (ADR 0003).

use bevy::prelude::*;
use dinoshark_core::{
    Difficulty, Event, Intent, Level, Progress, Rainbow, Simulation, Tally, Tuning,
};

use crate::level_asset::{LevelSource, Levels};
use crate::place::Place;
use crate::ready::DrawingsReady;
use crate::recap::Show;

/// Passi di notte prima che il dinoshark si svegli per una nuova giornata: almeno 7 secondi, di più
/// se il riepilogo della sera ha tanto da mostrare (vedi [`Show::night`]). A metà di questi è buio.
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
        Self::with_tuning(level, Tuning::default())
    }

    /// Una giornata appena iniziata su `level`, con i parametri `tuning`.
    #[must_use]
    pub fn with_tuning(level: Level, tuning: Tuning) -> Self {
        let simulation = Simulation::new(level, tuning);
        let previous_position = simulation.dinoshark().position.to_vec2();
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
        .map(|critter| critter.position.to_vec2())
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

/// I cibi mangiati e gli animaletti tornati buoni in tutte le giornate completate, in qualunque
/// mondo: tornare indietro sulla mappa non li tocca.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals(pub Tally);

/// Quanto è difficile il gioco, scelto nella schermata iniziale: vale per tutti i livelli.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Challenge(pub Difficulty);

/// La giornata è ferma: per esempio mentre si guarda la mappa dei mondi.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paused(pub bool);

fn not_paused(paused: Res<Paused>) -> bool {
    !paused.0
}

/// Sulla mappa è stato scelto un mondo: si ricomincia dal suo inizio, nel posto di oggi.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldChosen(pub u32);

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
            .init_resource::<Totals>()
            .init_resource::<Challenge>()
            .init_resource::<Paused>()
            .init_resource::<DrawingsReady>()
            .add_message::<DayEvent>()
            .add_message::<WorldChosen>()
            .add_message::<PlateLit>()
            .add_message::<DayStarted>()
            .add_systems(
                Update,
                (
                    start_day_from_level.run_if(resource_exists::<Levels>),
                    start_chosen_world.run_if(on_message::<WorldChosen>),
                    start_again
                        .run_if(resource_changed::<Challenge>.and_then(resource_exists::<Day>)),
                )
                    .chain(),
            )
            .add_systems(
                FixedUpdate,
                advance_day
                    .run_if(resource_exists::<Day>)
                    .run_if(not_paused),
            );
    }
}

/// Inizia una giornata quando il livello è caricato o quando il suo file cambia.
#[allow(
    clippy::too_many_arguments,
    reason = "la giornata nasce dal posto, dai progressi e dalla difficoltà"
)]
fn start_day_from_level(
    mut commands: Commands,
    mut asset_events: MessageReader<AssetEvent<LevelSource>>,
    sources: Res<Assets<LevelSource>>,
    levels: Res<Levels>,
    place: Res<Place>,
    journey: Res<Journey>,
    challenge: Res<Challenge>,
    mut started: MessageWriter<DayStarted>,
) {
    let variant = Place::variant_of_day(journey.0.days_completed());
    let Some(current) = levels.of(*place, variant) else {
        return;
    };
    for event in asset_events.read() {
        let changed = event.is_added(current) || event.is_modified(current);
        let Some(source) = sources.get(current).filter(|_| changed) else {
            continue;
        };
        match Level::from_ascii(&source.0) {
            Ok(level) => {
                commands.insert_resource(begin(level, *place, &journey.0, challenge.0));
                started.write(DayStarted);
            }
            Err(error) => error!("livello non valido: {error}"),
        }
    }
}

/// Il livello apparecchiato con i cibi del posto nel mondo in corso.
fn serve(level: Level, place: Place, progress: &Progress) -> Level {
    level.serve(&place.orchard().menu(progress.world()))
}

/// Una giornata nuova sul livello `level`, apparecchiato e alla difficoltà scelta.
fn begin(level: Level, place: Place, progress: &Progress, difficulty: Difficulty) -> Day {
    let level = difficulty.level(serve(level, place, progress));
    Day::with_tuning(level, difficulty.tuning())
}

/// La difficoltà è cambiata: la giornata in corso ricomincia, senza toccare i progressi.
fn start_again(
    mut day: ResMut<Day>,
    challenge: Res<Challenge>,
    place: Res<Place>,
    journey: Res<Journey>,
    levels: Option<Res<Levels>>,
    sources: Option<Res<Assets<LevelSource>>>,
    mut started: MessageWriter<DayStarted>,
) {
    let variant = Place::variant_of_day(journey.0.days_completed());
    // Senza il livello com'è disegnato non si può cambiare difficoltà.
    if let Some(level) = level_of(*place, variant, levels.as_deref(), sources.as_deref()) {
        *day = begin(level, *place, &journey.0, challenge.0);
        started.write(DayStarted);
    }
}

/// Il livello numero `variant` di un posto, se è già caricato e valido.
pub(crate) fn level_of(
    place: Place,
    variant: usize,
    levels: Option<&Levels>,
    sources: Option<&Assets<LevelSource>>,
) -> Option<Level> {
    levels
        .zip(sources)
        .and_then(|(levels, sources)| sources.get(levels.of(place, variant)?))
        .and_then(|source| Level::from_ascii(&source.0).ok())
}

/// Il livello di domani, già apparecchiato: solo di notte, e se è già caricato.
pub(crate) fn tomorrow(
    day: &Day,
    journey: Option<&Journey>,
    levels: Option<&Levels>,
    sources: Option<&Assets<LevelSource>>,
) -> Option<Level> {
    let mut progress = journey.filter(|_| day.simulation.day_over())?.0;
    progress.complete_day();
    let days = progress.days_completed();
    let place = Place::of_day(days);
    level_of(place, Place::variant_of_day(days), levels, sources)
        .map(|level| serve(level, place, &progress))
}

/// Porta il giocatore all'inizio del mondo scelto e ricomincia la giornata, se ce n'è una.
#[allow(
    clippy::too_many_arguments,
    reason = "il mondo nuovo ha il suo livello, alla difficoltà scelta"
)]
fn start_chosen_world(
    mut chosen: MessageReader<WorldChosen>,
    mut journey: ResMut<Journey>,
    day: Option<ResMut<Day>>,
    challenge: Res<Challenge>,
    place: Res<Place>,
    levels: Option<Res<Levels>>,
    sources: Option<Res<Assets<LevelSource>>>,
    mut started: MessageWriter<DayStarted>,
) {
    // Il sistema gira solo quando c'è una scelta; se sono più d'una vale l'ultima.
    for WorldChosen(world) in chosen.read() {
        journey.0.go_to_world(*world);
    }
    if let Some(mut day) = day {
        let variant = Place::variant_of_day(journey.0.days_completed());
        let level = level_of(*place, variant, levels.as_deref(), sources.as_deref())
            .unwrap_or_else(|| day.simulation.level().clone());
        *day = begin(level, *place, &journey.0, challenge.0);
        started.write(DayStarted);
    }
}

/// Un passo della giornata; di notte conta il tempo fino al risveglio, che completa la giornata. Di
/// giorno sta ferma finché mancano i suoi disegni, e di notte si dorme finché mancano quelli di
/// domani (ADR 0100).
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
    challenge: Res<Challenge>,
    ready: Res<DrawingsReady>,
    mut journey: ResMut<Journey>,
    mut totals: ResMut<Totals>,
    mut events: MessageWriter<DayEvent>,
    mut started: MessageWriter<DayStarted>,
    mut plates: MessageWriter<PlateLit>,
) {
    if day.simulation.day_over() {
        day.night_ticks += 1;
        let today = Tally::of_day(&day.simulation);
        if ready.0 && day.night_ticks >= Show::new(&today).night() {
            totals.0 = totals.0.plus(&today);
            if let Some(color) = journey.0.complete_day() {
                plates.write(PlateLit(color));
            }
            let days = journey.0.days_completed();
            let next = Place::of_day(days);
            let variant = Place::variant_of_day(days);
            let level = level_of(next, variant, levels.as_deref(), sources.as_deref());
            // Se il livello del posto dopo non c'è, si resta dove si è.
            if let Some(level) = level {
                place.set_if_neq(next);
                *day = begin(level, next, &journey.0, challenge.0);
            } else {
                let level = day.simulation.level().clone();
                *day = begin(level, *place, &journey.0, challenge.0);
            }
            started.write(DayStarted);
        }
        return;
    }
    if !ready.0 {
        return;
    }
    day.previous_position = day.simulation.dinoshark().position.to_vec2();
    day.previous_critters = critter_positions(&day.simulation);
    events.write_batch(day.simulation.step(intent.0).into_iter().map(DayEvent));
}

#[cfg(test)]
mod tests;
