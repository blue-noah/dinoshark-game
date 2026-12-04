//! Il feedback esagerato: il dinoshark si allunga quando salta, si schiaccia quando atterra
//! e una bolla lo avvolge quando viene salvato dalla buca.

use bevy::prelude::*;
use dinoshark_core::Event;

use crate::day::DayEvent;
use crate::view::DinosharkSprite;

/// Quanto dura una deformazione, in passi.
pub const WOBBLE_TICKS: u32 = 12;
/// Quanto resta visibile la bolla, in passi.
pub const BUBBLE_TICKS: u32 = 45;

/// La forma del dinoshark quando salta: stretto e lungo.
pub const STRETCH: Vec2 = Vec2::new(0.75, 1.35);
/// La forma del dinoshark quando atterra: largo e basso.
pub const SQUASH: Vec2 = Vec2::new(1.35, 0.7);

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

/// Reagisce a quello che succede nella giornata.
pub struct FeedbackPlugin;

impl Plugin for FeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            (start_feedback, wobble, pop_bubbles).chain(),
        );
    }
}

fn start_feedback(
    mut commands: Commands,
    mut events: MessageReader<DayEvent>,
    dinosharks: Query<Entity, With<DinosharkSprite>>,
) {
    for DayEvent(event) in events.read() {
        for dinoshark in &dinosharks {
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
                Event::ReachedBed => {}
            }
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
