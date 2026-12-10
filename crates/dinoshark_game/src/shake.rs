//! Una testata da sotto fa tremare tutta la piattaforma, con i cibi appoggiati sopra (ADR 0017).

use bevy::prelude::*;
use dinoshark_core::{Event, Level};

use crate::day::{Day, DayEvent};
use crate::view::{FoodSprite, TileSprite};

/// Quanto dura il tremolio, in passi.
pub const SHAKE_TICKS: u32 = 24;
/// Di quanto si solleva al massimo la piattaforma, in caselle.
pub const SHAKE_HEIGHT: f32 = 0.2;

/// Uno sprite che trema: passi trascorsi dalla testata.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shake {
    pub ticks: u32,
}

/// Di quanto è spostato in alto uno sprite che trema: prima balza su, poi oscilla e si calma.
#[must_use]
pub fn shake_offset(ticks: u32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let done = (ticks as f32 / SHAKE_TICKS as f32).min(1.0);
    SHAKE_HEIGHT * (1.0 - done).powi(2) * (std::f32::consts::TAU * 1.5 * done).sin()
}

/// Le caselle della piattaforma colpita in `tile` e i cibi appoggiati sopra di lei.
#[must_use]
pub fn shaken(level: &Level, tile: IVec2) -> (Vec<IVec2>, Vec<usize>) {
    let platform = level.platform_of(tile);
    let foods = level
        .foods()
        .iter()
        .enumerate()
        .filter(|(_, (at, _))| platform.contains(&(*at - IVec2::Y)))
        .map(|(index, _)| index)
        .collect();
    (platform, foods)
}

/// Fa tremare le piattaforme colpite.
pub struct ShakePlugin;

impl Plugin for ShakePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            (start_shaking.run_if(resource_exists::<Day>), calm_down).chain(),
        )
        .add_systems(Update, shake_tiles);
    }
}

fn start_shaking(
    mut commands: Commands,
    mut events: MessageReader<DayEvent>,
    day: Res<Day>,
    tiles: Query<(Entity, &TileSprite)>,
    foods: Query<(Entity, &FoodSprite)>,
) {
    for DayEvent(event) in events.read() {
        let Event::Bumped(tile) = event else {
            continue;
        };
        let (platform, on_top) = shaken(day.simulation.level(), *tile);
        let tiles = tiles
            .iter()
            .filter(|(_, sprite)| platform.contains(&sprite.0));
        let foods = foods
            .iter()
            .filter(|(_, sprite)| on_top.contains(&sprite.0));
        for entity in tiles
            .map(|(entity, _)| entity)
            .chain(foods.map(|(entity, _)| entity))
        {
            commands.entity(entity).insert(Shake { ticks: 0 });
        }
    }
}

/// Il tremolio passa; una casella che ha finito di tremare torna esattamente al suo posto.
fn calm_down(
    mut commands: Commands,
    mut shaking: Query<(Entity, &mut Shake, Option<&TileSprite>, &mut Transform)>,
) {
    for (entity, mut shake, tile, mut transform) in &mut shaking {
        shake.ticks += 1;
        if shake.ticks >= SHAKE_TICKS {
            commands.entity(entity).remove::<Shake>();
            if let Some(tile) = tile {
                transform.translation.y = tile_center(tile.0);
            }
        }
    }
}

fn shake_tiles(mut tiles: Query<(&TileSprite, &Shake, &mut Transform)>) {
    for (tile, shake, mut transform) in &mut tiles {
        transform.translation.y = tile_center(tile.0) + shake_offset(shake.ticks);
    }
}

#[allow(clippy::cast_precision_loss)]
fn tile_center(tile: IVec2) -> f32 {
    tile.y as f32 + 0.5
}

#[cfg(test)]
mod tests;
