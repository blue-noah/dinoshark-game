//! La bolla che riporta a riva chi cade in una buca (ADR 0094): lo tiene sollevato, trema, i colori
//! del sapone le girano dentro, e alla fine scoppia in goccioline.

use std::f32::consts::TAU;

use bevy::prelude::*;
use dinoshark_core::Event;

use crate::anim::animate_dinoshark;
use crate::art::Art;
use crate::day::{Day, DayEvent};
use crate::feedback::sparkle_directions;
use crate::view::{DinosharkBody, DinosharkSprite};
use crate::water::{Wet, spawn_drops};

/// Quanto resta la bolla, in passi, e quanto ci mette a scoppiare.
pub const BUBBLE_TICKS: u32 = 66;
pub const POP_TICKS: u32 = 10;
/// Le goccioline dello scoppio.
pub const POP_DROPS: usize = 12;
const POP_SPEED: f32 = 3.0;

/// Il lato del disegno, in caselle, e il raggio del vetro: il dinoshark ci sta tutto, coda compresa.
const SIZE: f32 = 2.05;
pub const RADIUS: f32 = SIZE * 121.0 / 256.0;
/// Il centro del dinoshark sopra i suoi piedi: è anche il centro della bolla.
pub const MIDDLE: f32 = 0.5;
/// Quanto il dinoshark sta sollevato: la bolla sfiora terra.
const LIFT: f32 = RADIUS - MIDDLE + 0.03;
/// Quanto ondeggia su e giù.
const FLOAT: f32 = 0.03;
/// Quanto trema, e quanto di più appena nata.
const TREMBLE: f32 = 0.02;
const SHAKE: f32 = 0.03;
/// Davanti al dinoshark e ai suoi pezzi.
const BUBBLE_Z: f32 = 0.5;

/// La bolla, figlia del dinoshark: da quanti passi c'è.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bubble(pub u32);

/// I colori del sapone, che girano dentro al vetro.
#[derive(Component)]
struct Film;

#[allow(clippy::cast_precision_loss)]
impl Bubble {
    /// Quanto è avanti lo scoppio, da 0 a 1.
    fn popping(self) -> f32 {
        self.0.saturating_sub(BUBBLE_TICKS) as f32 / POP_TICKS as f32
    }

    /// Quanto è larga e alta rispetto al disegno: si allunga da una parte mentre si stringe dall'altra, e
    /// scoppiando si allarga.
    #[must_use]
    pub fn stretch(self) -> Vec2 {
        let age = self.0 as f32;
        let tremble = TREMBLE + SHAKE * (-age / 14.0).exp();
        let wave = tremble * (TAU * age / 22.0).sin();
        Vec2::new(1.0 + wave, 1.0 - wave) * (1.0 + 0.25 * self.popping())
    }

    #[must_use]
    pub fn alpha(self) -> f32 {
        1.0 - self.popping()
    }

    /// Quanto solleva il dinoshark: quando scoppia lo lascia cadere.
    #[must_use]
    pub fn lift(self) -> f32 {
        let float = FLOAT * (TAU * self.0 as f32 / 48.0).sin();
        (LIFT + float) * (1.0 - self.popping().powi(2))
    }
}

/// Mostra la bolla quando il dinoshark cade in una buca.
pub struct BubblePlugin;

impl Plugin for BubblePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wet>()
            .add_systems(FixedPostUpdate, (age_bubbles, blow_bubble).chain())
            .add_systems(
                PostUpdate,
                (shape_bubble, lift_dinoshark.after(animate_dinoshark))
                    .run_if(resource_exists::<Day>)
                    .before(TransformSystems::Propagate),
            );
    }
}

fn blow_bubble(
    mut commands: Commands,
    art: Res<Art>,
    mut events: MessageReader<DayEvent>,
    dinosharks: Query<Entity, With<DinosharkSprite>>,
    old: Query<Entity, With<Bubble>>,
) {
    let fell = events
        .read()
        .any(|DayEvent(event)| *event == Event::FellInPit);
    if !fell {
        return;
    }
    // Una sola alla volta: due lo solleverebbero il doppio.
    for bubble in &old {
        commands.entity(bubble).despawn();
    }
    let drawing = |image: &Handle<Image>| Sprite {
        image: image.clone(),
        custom_size: Some(Vec2::splat(SIZE)),
        ..default()
    };
    for dinoshark in &dinosharks {
        commands.entity(dinoshark).with_children(|dinoshark| {
            dinoshark
                .spawn((
                    Bubble::default(),
                    Transform::from_xyz(0.0, MIDDLE + LIFT, BUBBLE_Z),
                    Visibility::default(),
                ))
                .with_children(|bubble| {
                    bubble.spawn((Film, drawing(&art.bubble_film)));
                    bubble.spawn((
                        drawing(&art.bubble_glass),
                        Transform::from_xyz(0.0, 0.0, 0.01),
                    ));
                });
        });
    }
}

fn age_bubbles(
    mut commands: Commands,
    mut bubbles: Query<(Entity, &mut Bubble, &ChildOf)>,
    dinosharks: Query<&Transform, With<DinosharkSprite>>,
    wet: Res<Wet>,
) {
    for (entity, mut bubble, parent) in &mut bubbles {
        bubble.0 += 1;
        // Chi ricade subito in acqua la fa scoppiare: non va a fondo.
        if wet.0 {
            bubble.0 = bubble.0.max(BUBBLE_TICKS);
        }
        let popping = (bubble.0 == BUBBLE_TICKS).then_some(parent.parent());
        for dinoshark in dinosharks.iter_many(popping).flatten() {
            let feet = dinoshark.translation.truncate();
            let centre = feet + Vec2::new(0.0, MIDDLE + bubble.lift());
            let drops = sparkle_directions(POP_DROPS)
                .into_iter()
                .map(|way| (centre + way * RADIUS, way * POP_SPEED));
            spawn_drops(&mut commands, feet.y, drops);
        }
        // In acqua non svanisce piano: resterebbe vuota davanti alla sponda.
        if wet.0 || bubble.0 == BUBBLE_TICKS + POP_TICKS {
            commands.entity(entity).despawn();
        }
    }
}

fn shape_bubble(
    mut bubbles: Query<(&Bubble, &mut Transform, &Children)>,
    mut layers: Query<(&mut Sprite, &mut Transform, Has<Film>), Without<Bubble>>,
) {
    for (bubble, mut transform, children) in &mut bubbles {
        transform.translation.y = MIDDLE + bubble.lift();
        transform.scale = bubble.stretch().extend(1.0);
        let mut drawings = layers.iter_many_mut(children);
        while let Some(Ok((mut sprite, mut transform, film))) = drawings.fetch_next() {
            sprite.color = Color::WHITE.with_alpha(bubble.alpha());
            if film {
                #[allow(clippy::cast_precision_loss)]
                let turn = TAU * bubble.0 as f32 / 90.0;
                transform.rotation = Quat::from_rotation_z(turn);
            }
        }
    }
}

/// Dopo che l'animazione ha messo il disegno al suo posto, la bolla lo solleva.
fn lift_dinoshark(
    bubbles: Query<(&Bubble, &ChildOf)>,
    mut bodies: Query<(&mut Transform, &ChildOf), With<DinosharkBody>>,
) {
    for (bubble, holder) in &bubbles {
        for (mut transform, parent) in &mut bodies {
            if parent.parent() == holder.parent() {
                transform.translation.y += bubble.lift();
            }
        }
    }
}

#[cfg(test)]
mod tests;
