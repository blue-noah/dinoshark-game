//! Le ombre: un'ombra morbida sotto dinoshark, animaletti e cibi, proiettata sul terreno che hanno
//! sotto. Più sono in alto, più l'ombra è piccola e chiara; sopra un burrone non c'è ombra.

use bevy::prelude::*;
use dinoshark_core::{Level, Tile};

use crate::anim::bob_foods;
use crate::critter::CritterSprite;
use crate::day::Day;
use crate::view::{DayScenery, DinosharkSprite, FOOD_SIZE, FoodSprite};

/// Larghezza delle ombre, in caselle, quando chi la proietta tocca terra.
const DINOSHARK_SHADOW: f32 = 1.0;
const CRITTER_SHADOW: f32 = 0.9;
const FOOD_SHADOW: f32 = 0.55;
/// L'ombra è un'ellisse tre volte più larga che alta.
const SHADOW_ASPECT: f32 = 0.33;
/// Quanto è scura un'ombra a terra.
pub const SHADOW_ALPHA: f32 = 0.5;
/// L'ombra sta poco sotto la cima del terreno, sull'erba, e non dietro i piedi.
pub const SHADOW_SINK: f32 = 0.06;
/// Quanto in fretta l'ombra rimpicciolisce salendo, per casella di altezza.
const SHRINK: f32 = 0.35;
/// Le ombre stanno sopra il terreno e sotto tutto il resto.
const SHADOW_Z: f32 = 0.3;

/// L'ombra di qualcuno: chi la proietta, quanto è larga, e quanto sopra i suoi piedi è il punto
/// in cui è disegnato.
#[derive(Component, Debug, Clone, Copy)]
pub struct Shadow {
    pub of: Entity,
    pub width: f32,
    pub lift: f32,
}

/// L'altezza del primo terreno sotto `at`: la cima della prima casella solida o del primo ponte.
#[must_use]
pub fn ground_below(level: &Level, at: Vec2) -> Option<f32> {
    #[allow(clippy::cast_possible_truncation)]
    let (column, top) = (at.x.floor() as i32, (at.y - 1e-3).floor() as i32);
    (0..=top)
        .rev()
        .find(|row| matches!(level.tile(column, *row), Tile::Solid | Tile::Bridge))
        .map(|row| {
            #[allow(clippy::cast_precision_loss)]
            let surface = (row + 1) as f32;
            surface
        })
}

/// Quanto è grande e quanto è scura un'ombra a `height` caselle da terra.
#[must_use]
pub fn shade(height: f32) -> (f32, f32) {
    let scale = 1.0 / (1.0 + SHRINK * height.max(0.0));
    (scale, SHADOW_ALPHA * scale * scale)
}

pub struct ShadowPlugin;

impl Plugin for ShadowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (attach_shadows, cast_shadows)
                .chain()
                .after(bob_foods)
                .before(TransformSystems::Propagate)
                .run_if(resource_exists::<Day>),
        );
    }
}

/// Chi compare nello scenario riceve la sua ombra, che sparisce con lo scenario.
fn attach_shadows(
    mut commands: Commands,
    art: Res<crate::art::Art>,
    dinosharks: Query<Entity, Added<DinosharkSprite>>,
    critters: Query<Entity, Added<CritterSprite>>,
    foods: Query<Entity, Added<FoodSprite>>,
) {
    let casters = dinosharks
        .iter()
        .map(|of| (of, DINOSHARK_SHADOW, 0.0))
        .chain(critters.iter().map(|of| (of, CRITTER_SHADOW, 0.0)))
        .chain(foods.iter().map(|of| (of, FOOD_SHADOW, FOOD_SIZE / 2.0)));
    for (of, width, lift) in casters {
        commands.spawn((
            DayScenery,
            Shadow { of, width, lift },
            Sprite {
                image: art.shadow.clone(),
                custom_size: Some(Vec2::new(width, width * SHADOW_ASPECT)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, SHADOW_Z),
            Visibility::Hidden,
        ));
    }
}

/// Ogni ombra va sul terreno sotto chi la proietta. Chi è nascosto, come un cibo mangiato, non ne
/// ha; nemmeno il dinoshark a letto, che è sotto le coperte.
fn cast_shadows(
    day: Res<Day>,
    casters: Query<(&Transform, &Visibility, Has<DinosharkSprite>), Without<Shadow>>,
    mut shadows: Query<(&Shadow, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let level = day.simulation.level();
    for (shadow, mut transform, mut sprite, mut visibility) in &mut shadows {
        let Ok((caster, seen, dinoshark)) = casters.get(shadow.of) else {
            continue;
        };
        let feet = caster.translation.truncate() - Vec2::new(0.0, shadow.lift);
        let ground = ground_below(level, feet)
            .filter(|_| *seen != Visibility::Hidden && !(dinoshark && day.simulation.day_over()));
        let Some(ground) = ground else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (scale, alpha) = shade(feet.y - ground);
        transform.translation = Vec3::new(feet.x, ground - SHADOW_SINK, SHADOW_Z);
        transform.scale = Vec3::new(scale, scale, 1.0);
        sprite.color = Color::WHITE.with_alpha(alpha);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests;
