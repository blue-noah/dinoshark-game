//! Il feedback esagerato: il dinoshark si allunga quando salta, si schiaccia quando atterra,
//! gonfia le guance quando mangia, una bolla lo avvolge quando viene salvato dalla buca e
//! le scintille esplodono quando mangia o quando si accende una placca. Rimbalzando su un
//! animaletto si allunga; spinto via da un animaletto demoniaco si schiaccia e lampeggia.

use bevy::prelude::*;
use dinoshark_core::{Event, Rainbow};

use crate::TICK_SECONDS;
use crate::art::Art;
use crate::day::{Day, DayEvent, PlateLit};
use crate::palette::rainbow;
use crate::view::DinosharkSprite;

/// Quanto dura una deformazione, in passi: abbastanza per un rimbalzo elastico.
pub const WOBBLE_TICKS: u32 = 18;
/// Quanto resta visibile la bolla, in passi.
pub const BUBBLE_TICKS: u32 = 45;

/// La forma del dinoshark quando salta: stretto e lungo.
pub const STRETCH: Vec2 = Vec2::new(0.75, 1.35);
/// La forma del dinoshark quando atterra: largo e basso.
pub const SQUASH: Vec2 = Vec2::new(1.35, 0.7);
/// La forma del dinoshark quando mangia: guance piene.
pub const GNAM: Vec2 = Vec2::new(1.25, 0.9);

/// Scintille quando il dinoshark mangia.
pub const MEAL_SPARKLES: usize = 8;
/// Scintille quando si accende una placca: molte di più.
pub const PLATE_SPARKLES: usize = 32;
/// Quanto dura una scintilla, in passi.
pub const SPARKLE_TICKS: u32 = 30;
const SPARKLE_SPEED: f32 = 4.0;
const SPARKLE_GRAVITY: f32 = 6.0;
/// Una scintilla è una stellina a quattro punte, non un quadrato: in un disegno vettoriale un
/// quadrato pieno sembra un errore (guida alla pixel art, sezione 15).
const SPARKLE_SIZE: Vec2 = Vec2::new(0.45, 0.45);
/// Quanto gira una scintilla a ogni passo, in radianti.
const SPARKLE_SPIN: f32 = 0.18;

const BUBBLE_SIZE: Vec2 = Vec2::new(1.5, 1.5);

/// Sbuffi di sabbia quando il dinoshark atterra, per lato.
pub const DUST_PUFFS: usize = 3;
/// Quanto dura uno sbuffo, in passi.
pub const DUST_TICKS: u32 = 20;
const DUST_COLOR: Color = Color::oklch(0.93, 0.04, 85.0);
/// Lato iniziale di uno sbuffo, tondo.
const DUST_SIZE: f32 = 0.22;

/// Una deformazione che torna pian piano alla forma normale.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Wobble {
    pub shape: Vec2,
    pub ticks_left: u32,
}

/// La bolla che avvolge il dinoshark salvato dalla buca.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bubble {
    pub ticks_left: u32,
}

/// Uno sbuffo di sabbia che scivola via e si rimpicciolisce.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Dust {
    pub velocity: Vec2,
    pub ticks_left: u32,
}

/// Una scintilla che vola via e si spegne.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Sparkle {
    pub velocity: Vec2,
    pub ticks_left: u32,
}

/// Reagisce a quello che succede nella giornata.
pub struct FeedbackPlugin;

impl Plugin for FeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            (
                start_feedback,
                celebrate_plates.run_if(resource_exists::<Day>),
                wobble,
                pop_bubbles,
                fly_sparkles,
                blow_dust,
            )
                .chain(),
        )
        .add_systems(Update, flicker.run_if(resource_exists::<Day>))
        .add_systems(PostUpdate, dress_particles.run_if(resource_exists::<Art>));
    }
}

fn start_feedback(
    mut commands: Commands,
    art: Res<Art>,
    mut events: MessageReader<DayEvent>,
    dinosharks: Query<(Entity, &Transform), With<DinosharkSprite>>,
) {
    for DayEvent(event) in events.read() {
        for (dinoshark, transform) in &dinosharks {
            match event {
                Event::Jumped | Event::Bounced => {
                    commands.entity(dinoshark).insert(Wobble::new(STRETCH));
                }
                Event::Landed => {
                    commands.entity(dinoshark).insert(Wobble::new(SQUASH));
                    let feet = transform.translation.truncate() + Vec2::new(0.0, DUST_SIZE / 2.0);
                    spawn_dust(&mut commands, feet);
                }
                Event::FellInPit => {
                    commands.entity(dinoshark).with_child((
                        Bubble {
                            ticks_left: BUBBLE_TICKS,
                        },
                        Sprite {
                            image: art.bubble.clone(),
                            custom_size: Some(BUBBLE_SIZE),
                            ..default()
                        },
                        Transform::from_xyz(0.0, 0.35, 0.5),
                    ));
                }
                Event::Ate(food) => {
                    commands.entity(dinoshark).insert(Wobble::new(GNAM));
                    let mouth = transform.translation.truncate() + Vec2::new(0.0, 0.4);
                    spawn_sparkles(&mut commands, mouth, rainbow(food.color()), MEAL_SPARKLES);
                }
                Event::Pushed => {
                    commands.entity(dinoshark).insert(Wobble::new(SQUASH));
                }
                Event::ReachedBed | Event::Bumped(_) | Event::Purified(_) => {}
            }
        }
    }
}

/// Quante volte al secondo lampeggia il dinoshark appena spinto via.
const FLICKER_TICKS: u64 = 4;

/// Il dinoshark appena spinto via lampeggia finché non può essere spinto di nuovo.
#[must_use]
pub fn flicker_visible(shielded: bool, tick: u64) -> bool {
    !shielded || (tick / FLICKER_TICKS).is_multiple_of(2)
}

fn flicker(day: Res<Day>, mut dinosharks: Query<&mut Visibility, With<DinosharkSprite>>) {
    let simulation = &day.simulation;
    let shielded = simulation.dinoshark().shielded(simulation.tuning());
    let visible = flicker_visible(shielded, simulation.tick());
    for mut visibility in &mut dinosharks {
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Una placca appena accesa: una grande esplosione del suo colore dove il dinoshark si sveglia.
fn celebrate_plates(mut commands: Commands, mut plates: MessageReader<PlateLit>, day: Res<Day>) {
    for PlateLit(color) in plates.read() {
        let wake_up = day.simulation.level().start().to_vec2() + Vec2::new(0.0, 0.5);
        spawn_sparkles(&mut commands, wake_up, rainbow(*color), PLATE_SPARKLES);
    }
}

/// Scintille di tutti i colori dell'arcobaleno, a turno.
pub(crate) fn spawn_rainbow_sparkles(commands: &mut Commands, at: Vec2, count: usize) {
    for (index, direction) in sparkle_directions(count).into_iter().enumerate() {
        let color = rainbow(Rainbow::ALL[index % Rainbow::ALL.len()]);
        spawn_sparkle(commands, at, color, direction);
    }
}

pub(crate) fn spawn_sparkles(commands: &mut Commands, at: Vec2, color: Color, count: usize) {
    for direction in sparkle_directions(count) {
        spawn_sparkle(commands, at, color, direction);
    }
}

fn spawn_sparkle(commands: &mut Commands, at: Vec2, color: Color, direction: Vec2) {
    commands.spawn((
        Sparkle {
            velocity: direction * SPARKLE_SPEED,
            ticks_left: SPARKLE_TICKS,
        },
        Sprite::from_color(color, SPARKLE_SIZE),
        Transform::from_translation(at.extend(2.0)),
    ));
}

/// Le scintille e gli sbuffi appena nati prendono il loro disegno: la stellina e lo sbuffo
/// tondo. Nascono con il solo colore, così chi li crea non deve conoscere i disegni.
fn dress_particles(
    art: Res<Art>,
    mut sparkles: Query<&mut Sprite, (Added<Sparkle>, Without<Dust>)>,
    mut puffs: Query<&mut Sprite, (Added<Dust>, Without<Sparkle>)>,
) {
    for mut sprite in &mut sparkles {
        sprite.image = art.spark.clone();
    }
    for mut sprite in &mut puffs {
        sprite.image = art.puff.clone();
    }
}

/// Sbuffi di sabbia ai due lati dei piedi, più veloci quelli vicini.
fn spawn_dust(commands: &mut Commands, feet: Vec2) {
    for velocity in dust_velocities() {
        commands.spawn((
            Dust {
                velocity,
                ticks_left: DUST_TICKS,
            },
            Sprite::from_color(DUST_COLOR, Vec2::splat(DUST_SIZE)),
            Transform::from_translation(feet.extend(1.5)),
        ));
    }
}

/// Le velocità degli sbuffi: metà a sinistra e metà a destra, un po' verso l'alto.
#[must_use]
pub fn dust_velocities() -> Vec<Vec2> {
    (1..=DUST_PUFFS)
        .flat_map(|puff| {
            #[allow(clippy::cast_precision_loss)]
            let speed = 1.2 * puff as f32;
            [Vec2::new(-speed, 0.4), Vec2::new(speed, 0.4)]
        })
        .collect()
}

/// Gli sbuffi rallentano e si rimpiccioliscono fino a sparire.
fn blow_dust(mut commands: Commands, mut puffs: Query<(Entity, &mut Dust, &mut Transform)>) {
    for (entity, mut dust, mut transform) in &mut puffs {
        transform.translation += (dust.velocity * TICK_SECONDS).extend(0.0);
        dust.velocity *= 0.9;
        dust.ticks_left -= 1;
        #[allow(clippy::cast_precision_loss)]
        let left = dust.ticks_left as f32 / DUST_TICKS as f32;
        transform.scale = Vec3::new(left, left, 1.0);
        if dust.ticks_left == 0 {
            commands.entity(entity).despawn();
        }
    }
}

/// `count` direzioni distribuite in cerchio, la prima verso l'alto.
#[must_use]
pub fn sparkle_directions(count: usize) -> Vec<Vec2> {
    #[allow(clippy::cast_precision_loss)]
    let step = std::f32::consts::TAU / count as f32;
    (0..count)
        .map(|index| {
            #[allow(clippy::cast_precision_loss)]
            let angle = std::f32::consts::FRAC_PI_2 + step * index as f32;
            Vec2::from_angle(angle)
        })
        .collect()
}

fn fly_sparkles(
    mut commands: Commands,
    mut sparkles: Query<(Entity, &mut Sparkle, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut sparkle, mut transform, mut sprite) in &mut sparkles {
        sparkle.velocity.y -= SPARKLE_GRAVITY * TICK_SECONDS;
        transform.translation += (sparkle.velocity * TICK_SECONDS).extend(0.0);
        sparkle.ticks_left -= 1;
        #[allow(clippy::cast_precision_loss)]
        let alpha = sparkle.ticks_left as f32 / SPARKLE_TICKS as f32;
        sprite.color.set_alpha(alpha);
        // Gira, metà in un senso e metà nell'altro, e si rimpicciolisce mentre si spegne.
        let turn = if sparkle.velocity.x < 0.0 { 1.0 } else { -1.0 };
        transform.rotate_z(turn * SPARKLE_SPIN);
        let size = 0.6 + 0.4 * alpha;
        transform.scale = Vec3::new(size, size, 1.0);
        if sparkle.ticks_left == 0 {
            commands.entity(entity).despawn();
        }
    }
}

impl Wobble {
    /// Una deformazione appena iniziata.
    #[must_use]
    pub fn new(shape: Vec2) -> Self {
        Self {
            shape,
            ticks_left: WOBBLE_TICKS,
        }
    }

    /// La scala da dare allo sprite adesso: dalla forma iniziale torna a quella normale
    /// rimbalzando, come una molla che oscilla e si calma.
    #[must_use]
    pub fn scale(&self) -> Vec2 {
        #[allow(clippy::cast_precision_loss)]
        let done = 1.0 - self.ticks_left as f32 / WOBBLE_TICKS as f32;
        let spring = (1.0 - done).powi(2) * (std::f32::consts::TAU * 1.25 * done).cos();
        Vec2::ONE + (self.shape - Vec2::ONE) * spring
    }
}

fn wobble(mut commands: Commands, mut wobbling: Query<(Entity, &mut Wobble, &mut Transform)>) {
    for (entity, mut wobble, mut transform) in &mut wobbling {
        wobble.ticks_left -= 1;
        transform.scale = wobble.scale().extend(1.0);
        if wobble.ticks_left == 0 {
            commands.entity(entity).remove::<Wobble>();
        }
    }
}

fn pop_bubbles(mut commands: Commands, mut bubbles: Query<(Entity, &mut Bubble)>) {
    for (entity, mut bubble) in &mut bubbles {
        bubble.ticks_left -= 1;
        if bubble.ticks_left == 0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests;
