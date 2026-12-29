//! Il cibo mangiato non sparisce di colpo: vola girando verso la bocca del dinoshark,
//! rimpicciolendo, e arrivato si sbriciola in briciole del suo colore.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::day::Day;
use crate::feedback::spawn_sparkles;
use crate::palette::rainbow;
use crate::view::{DinosharkBody, DinosharkSprite, FoodSprite, place_dinoshark};

/// Quanto dura il volo verso la bocca.
pub const SWALLOW_SECONDS: f32 = 0.3;
/// Quanto sale il cibo a metà volo, e quanto resta grande arrivando.
const ARC: f32 = 0.35;
const LAST_SCALE: f32 = 0.2;
/// Dov'è la bocca rispetto ai piedi del dinoshark che guarda a destra.
pub const MOUTH: Vec2 = Vec2::new(0.48, 0.45);
/// Le briciole all'arrivo.
pub const CRUMBS: usize = 5;

/// Un cibo in volo verso la bocca: da dove è partito e da quanto vola.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Swallowed {
    pub from: Vec2,
    pub seconds: f32,
}

/// Il volo dopo `seconds`: dove sta tra la partenza e la bocca, quanto è alto sopra quella linea,
/// quanto è grande e quanto ha girato.
#[must_use]
pub fn flight(seconds: f32) -> (f32, f32, f32, f32) {
    let t = (seconds / SWALLOW_SECONDS).clamp(0.0, 1.0);
    (
        t * t,
        ARC * (PI * t).sin(),
        1.0 - (1.0 - LAST_SCALE) * t,
        TAU * t,
    )
}

pub struct SwallowPlugin;

impl Plugin for SwallowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (start_swallowing, swallow)
                .chain()
                .after(place_dinoshark)
                .run_if(resource_exists::<Day>),
        );
    }
}

/// Il cibo appena mangiato parte verso la bocca.
fn start_swallowing(
    mut commands: Commands,
    day: Res<Day>,
    foods: Query<(Entity, &FoodSprite, &Transform), Without<Swallowed>>,
) {
    for (entity, food, transform) in &foods {
        if day.simulation.is_eaten(food.0) {
            commands.entity(entity).insert(Swallowed {
                from: transform.translation.truncate(),
                seconds: 0.0,
            });
        }
    }
}

type Mouth<'w, 's> =
    Single<'w, 's, &'static Transform, (With<DinosharkSprite>, Without<Swallowed>)>;

fn swallow(
    mut commands: Commands,
    day: Res<Day>,
    time: Res<Time>,
    dinoshark: Mouth,
    bodies: Query<&Transform, (With<DinosharkBody>, Without<Swallowed>)>,
    mut foods: Query<(&FoodSprite, &mut Swallowed, &mut Transform, &mut Visibility)>,
) {
    let facing = bodies
        .iter()
        .next()
        .map_or(1.0, |body| body.scale.x.signum());
    let mouth = dinoshark.translation.truncate() + MOUTH * Vec2::new(facing, 1.0);
    for (food, mut swallowed, mut transform, mut visibility) in &mut foods {
        if *visibility == Visibility::Hidden {
            continue;
        }
        swallowed.seconds += time.delta_secs();
        if swallowed.seconds >= SWALLOW_SECONDS {
            visibility.set_if_neq(Visibility::Hidden);
            let color = day.simulation.level().foods()[food.0].1.color();
            spawn_sparkles(&mut commands, mouth, rainbow(color), CRUMBS);
            continue;
        }
        let (along, lift, scale, turn) = flight(swallowed.seconds);
        let at = swallowed.from.lerp(mouth, along) + Vec2::new(0.0, lift);
        transform.translation = at.extend(transform.translation.z);
        transform.scale = Vec3::new(scale, scale, 1.0);
        transform.rotation = Quat::from_rotation_z(turn);
    }
}

#[cfg(test)]
mod tests;
