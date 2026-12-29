//! Gli animaletti (ADR 0017): camminano e volano con otto fotogrammi (ADR 0046); i demoniaci
//! ondeggiano minacciosi, quelli tornati normali ogni tanto fanno un saltello di gioia. Quando un
//! animaletto perde il potere demoniaco esplode un arcobaleno di scintille e lui fa un balzo. I
//! demonietti volano su e giù a battiti d'ali, anche da angioletti mentre salgono in cielo.

use bevy::prelude::*;
use dinoshark_core::{Event, Level, Species};

use crate::art::{Art, CRITTER_FRAMES};
use crate::day::{Day, DayEvent, Journey, level_of};
use crate::drawing::{self, SvgSettings};
use crate::feedback::{STRETCH, Wobble, spawn_rainbow_sparkles};
use crate::level_asset::{LevelSource, Levels};
use crate::place::Place;
use crate::view::TILES_PER_UNIT;

/// Grandezza del disegno di un animaletto, in caselle: 192 × 160 unità, nelle stesse proporzioni
/// del dinoshark (ADR 0046). I piedi sono al centro del bordo in basso.
pub const CRITTER_DRAWING: Vec2 = Vec2::new(192.0 * TILES_PER_UNIT, 160.0 * TILES_PER_UNIT);
/// Quanto ondeggia un animaletto demoniaco, in radianti, e quanto in fretta, in giri al secondo.
pub const SWAY: f32 = 0.05;
const SWAY_RATE: f32 = 1.5;
/// Quanto salta un animaletto contento, in caselle, per quanti secondi, e ogni quanti.
pub const HOP: f32 = 0.18;
const HOP_SECONDS: f32 = 0.4;
const HOP_EVERY: f32 = 2.2;
/// I battiti d'ali al secondo di chi vola.
const WING_RATE: f32 = 1.6;
/// Quanto sale e scende un demonietto in volo, in caselle, e quante volte al secondo.
pub const HOVER_BOB: f32 = 0.1;
const HOVER_RATE: f32 = 1.2;
/// Scintille quando un animaletto torna normale.
pub const PURIFY_SPARKLES: usize = 18;

/// Lo sprite dell'animaletto `index` di [`dinoshark_core::Simulation::critters`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CritterSprite(pub usize);

/// Muove e anima gli animaletti.
pub struct CritterPlugin;

impl Plugin for CritterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                load_critters.run_if(resource_exists::<AssetServer>),
                place_critters,
            )
                .chain()
                .run_if(resource_exists::<Day>),
        )
        .add_systems(
            FixedPostUpdate,
            celebrate_purified.run_if(resource_exists::<Day>),
        );
    }
}

/// Di quanto è inclinato un animaletto adesso: i demoniaci ondeggiano, i normali stanno dritti.
/// `phase` sfasa gli animaletti tra loro.
#[must_use]
pub fn sway(seconds: f32, phase: f32, demonic: bool) -> f32 {
    if demonic {
        SWAY * (std::f32::consts::TAU * SWAY_RATE * seconds + phase).sin()
    } else {
        0.0
    }
}

/// Quanto è sollevato un animaletto adesso: i normali ogni tanto fanno un saltello di gioia, i
/// demoniaci restano giù.
#[must_use]
pub fn hop(seconds: f32, phase: f32, demonic: bool) -> f32 {
    let since = (seconds + phase).rem_euclid(HOP_EVERY);
    if demonic || since > HOP_SECONDS {
        0.0
    } else {
        HOP * (std::f32::consts::PI * since / HOP_SECONDS).sin()
    }
}

/// Le caselle che una specie percorre in un ciclo di passi: chi è lento fa passi corti.
const fn stride(species: Species) -> f32 {
    match species {
        Species::Crab | Species::Imp => 0.8,
        Species::Hedgehog => 0.7,
        Species::Penguin => 0.6,
        Species::Snail => 0.5,
    }
}

/// Il fotogramma da mostrare: chi cammina lo cambia con la strada fatta, `x`, avanti in tutti e due
/// i versi; chi vola con il tempo.
#[must_use]
pub fn frame(species: Species, x: f32, facing_right: bool, seconds: f32, phase: f32) -> usize {
    let cycles = if species.flies() {
        WING_RATE * seconds + phase
    } else {
        let road = if facing_right { x } else { -x };
        road / stride(species)
    };
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let frame = (cycles.rem_euclid(1.0) * CRITTER_FRAMES as f32) as usize;
    frame.min(CRITTER_FRAMES - 1)
}

/// Le specie che servono: quelle di `today` e, di notte, anche quelle di `tomorrow`, così al
/// risveglio i disegni sono già pronti.
#[must_use]
pub fn wanted(today: &Level, tomorrow: Option<&Level>) -> Vec<Species> {
    let mut species = Vec::new();
    for level in std::iter::once(today).chain(tomorrow) {
        for (_, one) in level.critters() {
            if !species.contains(one) {
                species.push(*one);
            }
        }
    }
    species
}

/// Carica i disegni delle specie del livello, e di notte quelli del livello di domani.
fn load_critters(
    day: Res<Day>,
    journey: Option<Res<Journey>>,
    levels: Option<Res<Levels>>,
    sources: Option<Res<Assets<LevelSource>>>,
    assets: Res<AssetServer>,
    mut art: ResMut<Art>,
) {
    let tomorrow = journey
        .filter(|_| day.simulation.day_over())
        .and_then(|journey| {
            let days = journey.0.days_completed() + 1;
            level_of(
                Place::of_day(days),
                Place::variant_of_day(days),
                levels.as_deref(),
                sources.as_deref(),
            )
        });
    let wanted = wanted(day.simulation.level(), tomorrow.as_ref());
    if !art.has_critters(&wanted) {
        // Le luci sono già nel disegno, come nel dinoshark: niente volume calcolato.
        art.keep_critters(&wanted, |path| {
            drawing::load(&assets, path, SvgSettings::default())
        });
    }
}

/// Quanto è sollevato chi vola adesso: sale e scende piano, a battiti d'ali.
#[must_use]
pub fn hover(seconds: f32, phase: f32) -> f32 {
    HOVER_BOB * (std::f32::consts::TAU * HOVER_RATE * seconds + phase).sin()
}

/// Lo sfasamento dell'animaletto `index`, perché non si muovano tutti insieme.
#[must_use]
pub fn phase(index: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let index = index as f32;
    index * 1.3
}

/// Ogni animaletto è disegnato tra il passo precedente e quello attuale, girato verso dove va,
/// con il disegno demoniaco o normale.
fn place_critters(
    day: Res<Day>,
    art: Res<Art>,
    time: Res<Time>,
    fixed: Res<Time<Fixed>>,
    mut sprites: Query<(&CritterSprite, &mut Sprite, &mut Transform)>,
) {
    let critters = day.simulation.critters();
    let seconds = time.elapsed_secs();
    for (index, mut sprite, mut transform) in &mut sprites {
        // Lo scenario di una giornata nuova arriva un fotogramma dopo il livello.
        let Some(critter) = critters.get(index.0) else {
            continue;
        };
        let previous = day
            .previous_critters
            .get(index.0)
            .copied()
            .unwrap_or(critter.position.to_vec2());
        let drawn = previous.lerp(critter.position.to_vec2(), fixed.overstep_fraction());
        let phase = phase(index.0);
        transform.translation.x = drawn.x;
        let lift = if critter.species.flies() {
            hover(seconds, phase)
        } else {
            hop(seconds, phase, critter.demonic)
        };
        transform.translation.y = drawn.y + lift;
        transform.rotation = Quat::from_rotation_z(sway(seconds, phase, critter.demonic));
        sprite.flip_x = critter.direction < 0;
        let frame = frame(critter.species, drawn.x, !sprite.flip_x, seconds, phase);
        let image = art.critter(critter.species, critter.demonic, frame);
        if sprite.image != image {
            sprite.image = image;
        }
    }
}

/// Un animaletto che torna normale: scintille di tutti i colori e un balzo di gioia.
fn celebrate_purified(
    mut commands: Commands,
    mut events: MessageReader<DayEvent>,
    day: Res<Day>,
    sprites: Query<(Entity, &CritterSprite)>,
) {
    for DayEvent(event) in events.read() {
        let Event::Purified(index) = event else {
            continue;
        };
        let Some(critter) = day.simulation.critters().get(*index) else {
            continue;
        };
        spawn_rainbow_sparkles(
            &mut commands,
            critter.position.to_vec2() + Vec2::new(0.0, 0.55),
            PURIFY_SPARKLES,
        );
        for (entity, sprite) in &sprites {
            if sprite.0 == *index {
                commands.entity(entity).insert(Wobble::new(STRETCH));
            }
        }
    }
}

#[cfg(test)]
mod tests;
