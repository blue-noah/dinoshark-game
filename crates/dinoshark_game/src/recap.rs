//! Il riepilogo della sera: a letto, i cibi mangiati nella giornata compaiono uno dopo l'altro
//! nel cielo, con un saltello, senza una parola.

use bevy::prelude::*;

use crate::view::GameCamera;

use crate::art::Art;
use crate::day::{Day, DayStarted};
use crate::view::FOOD_SIZE;

/// Passi di notte prima che compaia il primo cibo: il tempo di far scendere il buio.
pub const FIRST_FOOD_TICK: u32 = 40;
/// Passi tra un cibo e il successivo.
pub const FOOD_INTERVAL: u32 = 10;
/// Quanto dura il saltello di un cibo che compare.
pub const POP_TICKS: u32 = 12;
/// Lato di un cibo del riepilogo, in caselle: come i cibi del livello, a pixel pieni.
pub const RECAP_FOOD_SIZE: f32 = FOOD_SIZE;
/// L'altezza della fila, rispetto al centro della vista.
const ROW_Y: f32 = 2.3;
/// La fila non è mai più larga di così.
const ROW_MAX_WIDTH: f32 = 13.0;

/// Un cibo del riepilogo: il `position`-esimo mangiato nella giornata.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecapFood {
    pub position: usize,
}

/// Mostra il riepilogo della sera.
pub struct RecapPlugin;

impl Plugin for RecapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                clear_recap.run_if(on_message::<DayStarted>),
                (show_recap, pop_recap).run_if(resource_exists::<Day>),
            )
                .chain(),
        );
    }
}

/// Dove sta il cibo `position` di una fila di `count`, rispetto al centro della vista.
#[must_use]
pub fn recap_slot(position: usize, count: usize) -> Vec2 {
    #[allow(clippy::cast_precision_loss)]
    let (position, count) = (position as f32, count as f32);
    let spacing = (ROW_MAX_WIDTH / count).min(RECAP_FOOD_SIZE * 1.25);
    Vec2::new((position - (count - 1.0) / 2.0) * spacing, ROW_Y)
}

/// Il passo di notte in cui compare il cibo `position`.
#[must_use]
pub fn appears_at(position: usize) -> u32 {
    let position = u32::try_from(position).unwrap_or(u32::MAX / FOOD_INTERVAL);
    FIRST_FOOD_TICK.saturating_add(position.saturating_mul(FOOD_INTERVAL))
}

/// La scala di un cibo `ticks` passi dopo essere comparso: cresce, supera la misura e torna giusto.
#[must_use]
pub fn pop_scale(ticks: u32) -> f32 {
    if ticks >= POP_TICKS {
        return 1.0;
    }
    #[allow(clippy::cast_precision_loss)]
    let t = ticks as f32 / POP_TICKS as f32;
    // Una molla smorzata: 0 all'inizio, un po' più di 1 a metà, 1 alla fine.
    1.0 - (1.0 - t) * (std::f32::consts::PI * 1.5 * t).cos()
}

fn show_recap(
    mut commands: Commands,
    day: Res<Day>,
    art: Res<Art>,
    shown: Query<&RecapFood>,
    camera: Single<Entity, With<GameCamera>>,
) {
    let meal = day.simulation.meal();
    let already = shown.iter().count();
    for (position, food) in meal.iter().enumerate().skip(already) {
        if day.night_ticks < appears_at(position) {
            break;
        }
        let slot = recap_slot(position, meal.len());
        let recap_food = commands
            .spawn((
                RecapFood { position },
                Sprite {
                    image: art.food(*food),
                    custom_size: Some(Vec2::splat(RECAP_FOOD_SIZE)),
                    ..default()
                },
                Transform::from_translation(slot.extend(10.0)).with_scale(Vec3::splat(pop_scale(
                    day.night_ticks - appears_at(position),
                ))),
            ))
            .id();
        commands.entity(*camera).add_child(recap_food);
    }
}

fn pop_recap(day: Res<Day>, mut foods: Query<(&RecapFood, &mut Transform)>) {
    for (food, mut transform) in &mut foods {
        let since = day.night_ticks.saturating_sub(appears_at(food.position));
        transform.scale = Vec3::splat(pop_scale(since));
    }
}

fn clear_recap(mut commands: Commands, foods: Query<Entity, With<RecapFood>>) {
    for food in &foods {
        commands.entity(food).despawn();
    }
}

#[cfg(test)]
mod tests;
