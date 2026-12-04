//! Il feedback esagerato: il dinoshark si allunga quando salta, si schiaccia quando atterra,
//! gonfia le guance quando mangia, una bolla lo avvolge quando viene salvato dalla buca e
//! le scintille esplodono quando mangia o quando si accende una placca.

use bevy::prelude::*;
use dinoshark_core::{Event, TICK_SECONDS};

use crate::day::{Day, DayEvent, PlateLit};
use crate::palette::rainbow;
use crate::view::DinosharkSprite;

/// Quanto dura una deformazione, in passi.
pub const WOBBLE_TICKS: u32 = 12;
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
const SPARKLE_SIZE: Vec2 = Vec2::new(0.12, 0.12);

const BUBBLE: Color = Color::oklcha(0.9, 0.06, 220.0, 0.55);
const BUBBLE_SIZE: Vec2 = Vec2::new(1.4, 1.4);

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
            )
                .chain(),
        );
    }
}

fn start_feedback(
    mut commands: Commands,
    mut events: MessageReader<DayEvent>,
    dinosharks: Query<(Entity, &Transform), With<DinosharkSprite>>,
) {
    for DayEvent(event) in events.read() {
        for (dinoshark, transform) in &dinosharks {
            match event {
                Event::Jumped => {
                    commands.entity(dinoshark).insert(Wobble::new(STRETCH));
                }
                Event::Landed => {
                    commands.entity(dinoshark).insert(Wobble::new(SQUASH));
                }
                Event::FellInPit => {
                    commands.entity(dinoshark).with_child((
                        Bubble {
                            ticks_left: BUBBLE_TICKS,
                        },
                        Sprite::from_color(BUBBLE, BUBBLE_SIZE),
                        Transform::from_xyz(0.0, 0.35, 0.5),
                    ));
                }
                Event::Ate(food) => {
                    commands.entity(dinoshark).insert(Wobble::new(GNAM));
                    let mouth = transform.translation.truncate() + Vec2::new(0.0, 0.4);
                    spawn_sparkles(&mut commands, mouth, rainbow(food.color()), MEAL_SPARKLES);
                }
                Event::ReachedBed => {}
            }
        }
    }
}

/// Una placca appena accesa: una grande esplosione del suo colore dove il dinoshark si sveglia.
fn celebrate_plates(mut commands: Commands, mut plates: MessageReader<PlateLit>, day: Res<Day>) {
    for PlateLit(color) in plates.read() {
        let wake_up = day.simulation.level().start() + Vec2::new(0.0, 0.5);
        spawn_sparkles(&mut commands, wake_up, rainbow(*color), PLATE_SPARKLES);
    }
}

fn spawn_sparkles(commands: &mut Commands, at: Vec2, color: Color, count: usize) {
    for direction in sparkle_directions(count) {
        commands.spawn((
            Sparkle {
                velocity: direction * SPARKLE_SPEED,
                ticks_left: SPARKLE_TICKS,
            },
            Sprite::from_color(color, SPARKLE_SIZE),
            Transform::from_translation(at.extend(2.0)),
        ));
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

    /// La scala da dare allo sprite adesso.
    #[must_use]
    pub fn scale(&self) -> Vec2 {
        #[allow(clippy::cast_precision_loss)]
        let left = self.ticks_left as f32 / WOBBLE_TICKS as f32;
        Vec2::ONE.lerp(self.shape, left)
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
