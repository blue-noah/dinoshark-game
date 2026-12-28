//! Gli animaletti sulla spiaggia (ADR 0017): i demoniaci ondeggiano minacciosi, quelli tornati
//! normali saltellano contenti. Quando un animaletto perde il potere demoniaco esplode un
//! arcobaleno di scintille e lui fa un balzo di gioia. I demonietti volano su e giù a battiti
//! d'ali, anche da angioletti mentre salgono in cielo.

use bevy::prelude::*;
use dinoshark_core::Event;

use crate::art::Art;
use crate::day::{Day, DayEvent};
use crate::feedback::{STRETCH, Wobble, spawn_rainbow_sparkles};

/// Grandezza del disegno di un animaletto, in caselle: i piedi sono al centro del bordo in basso.
pub const CRITTER_DRAWING: Vec2 = Vec2::new(1.0, 1.0);
/// Quanto ondeggia un animaletto demoniaco, in radianti, e quanto in fretta, in giri al secondo.
pub const SWAY: f32 = 0.12;
const SWAY_RATE: f32 = 3.0;
/// Quanto salta un animaletto contento, in caselle, e quante volte al secondo.
pub const HOP: f32 = 0.18;
const HOP_RATE: f32 = 1.5;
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
        app.add_systems(Update, place_critters.run_if(resource_exists::<Day>))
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

/// Quanto è sollevato un animaletto adesso: i normali saltellano, i demoniaci restano giù.
#[must_use]
pub fn hop(seconds: f32, phase: f32, demonic: bool) -> f32 {
    if demonic {
        0.0
    } else {
        HOP * (std::f32::consts::PI * HOP_RATE * seconds + phase)
            .sin()
            .abs()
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
        sprite.image = art.critter(critter.species, critter.demonic);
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
            critter.position.to_vec2() + Vec2::new(0.0, 0.4),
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
