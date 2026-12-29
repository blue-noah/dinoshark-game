//! La nanna: arrivato al letto il dinoshark ci salta dentro, la coperta sale fino al collo e la
//! cuffia da notte gli cade in testa con un piccolo rimbalzo. I disegni si spostano e si allungano col tempo
//! della notte. Il letto è animato, di giorno e di notte: la coperta respira e la luna della testiera
//! brilla (ADR 0048).

use std::f32::consts::PI;

use bevy::prelude::*;
use dinoshark_core::FixedVec2;

use crate::TICK_SECONDS;
use crate::art::{Art, BED_FRAMES};
use crate::day::Day;
use crate::view::{DinosharkSprite, TILES_PER_UNIT, follow_dinoshark, place_dinoshark};

/// Il letto è più grande di una casella, perché il dinoshark ci stia dentro. La coperta e la pediera
/// sono disegni della stessa misura, da sovrapporre.
pub const BED_SIZE: Vec2 = Vec2::splat(192.0 * TILES_PER_UNIT);
/// Dove dorme il dinoshark rispetto alla base del letto: sul materasso, con il muso sul cuscino.
const ASLEEP: Vec2 = Vec2::new(-28.0 * TILES_PER_UNIT, 44.0 * TILES_PER_UNIT);
/// Quanto dura un respiro del letto, e di quanto alza la coperta sopra il dinoshark che dorme.
const BREATH_SECONDS: f32 = 2.4;
const BREATH_SWELL: f32 = 0.03;
/// Il salto nel letto: quanto dura e quanto sale.
const HOP_SECONDS: f32 = 0.5;
const HOP_HEIGHT: f32 = 0.8;
/// Quanto ci mette la coperta a salire.
const TUCK_SECONDS: f32 = 0.5;
/// La cuffia: da quanto in alto cade, quanto ci mette e quanto rimbalza.
const CAP_SECONDS: f32 = 0.6;
pub const CAP_DROP: f32 = 1.2;
const CAP_BOUNCE: f32 = 0.15;
/// Il disegno della cuffia: largo come il dinoshark, più alto perché sporge sopra la testa.
pub const CAP_SIZE: Vec2 = Vec2::new(1.5, 1.25);
/// La parte della caduta della cuffia che va fino alla testa; il resto è il rimbalzo.
const CAP_FALL: f32 = 0.7;

/// Il letto, che cambia fotogramma.
#[derive(Component)]
pub struct Bed;

/// La pediera davanti al dinoshark che dorme.
#[derive(Component)]
pub struct Footboard;

/// La coperta del letto.
#[derive(Component)]
pub struct Blanket;

/// La cuffia da notte, sulla testa del dinoshark.
#[derive(Component)]
pub struct Nightcap;

/// Come va messo a letto il dinoshark dopo un po' di notte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tucking {
    /// Quanta strada ha fatto verso il letto, da 0 a 1.
    pub hop: f32,
    /// Quanto è in aria nel salto.
    pub lift: f32,
    /// Quanto è salita la coperta, da 0 a 1, e poi quanto la alza il respiro.
    pub blanket: f32,
    /// Quanto sopra la testa è la cuffia, se è già comparsa.
    pub cap: Option<f32>,
}

/// La nanna dopo `seconds` di notte: prima il salto, poi la coperta, poi la cuffia.
#[must_use]
pub fn tucking(seconds: f32) -> Tucking {
    let hop = (seconds / HOP_SECONDS).clamp(0.0, 1.0);
    let tuck = ((seconds - HOP_SECONDS) / TUCK_SECONDS).clamp(0.0, 1.0);
    let breath = ((seconds - HOP_SECONDS - TUCK_SECONDS).max(0.0) * PI / BREATH_SECONDS).sin();
    let falling = (seconds - HOP_SECONDS - TUCK_SECONDS) / CAP_SECONDS;
    Tucking {
        hop: hop * hop * (3.0 - 2.0 * hop),
        lift: HOP_HEIGHT * (PI * hop).sin(),
        blanket: 1.0 - (1.0 - tuck) * (1.0 - tuck) + BREATH_SWELL * breath * breath,
        cap: (falling >= 0.0).then(|| cap_height(falling.min(1.0))),
    }
}

/// La cuffia cade accelerando fino alla testa, poi fa un saltello e si posa.
fn cap_height(falling: f32) -> f32 {
    if falling < CAP_FALL {
        let fallen = falling / CAP_FALL;
        CAP_DROP * (1.0 - fallen * fallen)
    } else {
        CAP_BOUNCE * (PI * (falling - CAP_FALL) / (1.0 - CAP_FALL)).sin()
    }
}

pub struct BedtimePlugin;

impl Plugin for BedtimePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                breathe.run_if(resource_exists::<Art>),
                tuck_in
                    .after(place_dinoshark)
                    .before(follow_dinoshark)
                    .run_if(resource_exists::<Day>),
            ),
        );
    }
}

/// Il fotogramma del letto dopo `seconds`.
#[must_use]
pub fn bed_frame(seconds: f32) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let frame = (seconds / BREATH_SECONDS * BED_FRAMES as f32) as usize;
    frame % BED_FRAMES
}

/// Anima il letto, giorno e notte.
fn breathe(time: Res<Time>, art: Res<Art>, mut beds: Query<&mut Sprite, With<Bed>>) {
    let image = art.bed(bed_frame(time.elapsed_secs_wrapped()));
    for mut sprite in &mut beds {
        if sprite.image != image {
            sprite.image = image.clone();
        }
    }
}

type Sleeper<'w, 's> = Query<
    'w,
    's,
    &'static mut Transform,
    (With<DinosharkSprite>, Without<Blanket>, Without<Nightcap>),
>;
type Covers<'w, 's, T, F> =
    Query<'w, 's, (&'static mut Transform, &'static mut Visibility), (With<T>, F)>;

type Front<'w, 's> =
    Query<'w, 's, &'static mut Visibility, (With<Footboard>, Without<Blanket>, Without<Nightcap>)>;

fn tuck_in(
    day: Res<Day>,
    time: Res<Time<Fixed>>,
    mut dinoshark: Sleeper,
    mut blankets: Covers<Blanket, Without<Nightcap>>,
    mut caps: Covers<Nightcap, Without<Blanket>>,
    mut footboards: Front,
) {
    let simulation = &day.simulation;
    if !simulation.day_over() {
        for (_, mut visibility) in blankets.iter_mut().chain(caps.iter_mut()) {
            visibility.set_if_neq(Visibility::Hidden);
        }
        for mut visibility in &mut footboards {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    #[allow(clippy::cast_precision_loss)]
    let seconds = (day.night_ticks as f32 + time.overstep_fraction()) * TICK_SECONDS;
    let tucking = tucking(seconds);
    let from = simulation.dinoshark().position.to_vec2();
    let bed = simulation.level().bed().map_or(from, FixedVec2::to_vec2) + ASLEEP;
    let drawn = from.lerp(bed, tucking.hop) + Vec2::new(0.0, tucking.lift);
    for mut transform in &mut dinoshark {
        transform.translation = drawn.extend(transform.translation.z);
    }
    for (mut transform, mut visibility) in &mut blankets {
        transform.scale.y = tucking.blanket;
        visibility.set_if_neq(shown(tucking.blanket > 0.0));
    }
    // Il dinoshark ricade dietro la pediera: compare quando è in cima al salto.
    for mut visibility in &mut footboards {
        visibility.set_if_neq(shown(tucking.hop >= 0.5));
    }
    for (mut transform, mut visibility) in &mut caps {
        transform.translation.y = tucking.cap.unwrap_or(CAP_DROP);
        visibility.set_if_neq(shown(tucking.cap.is_some()));
    }
}

fn shown(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

#[cfg(test)]
mod tests;
