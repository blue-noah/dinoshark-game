//! I ponti arcobaleno luccicano: stelline sparse sulle strisce si accendono e si spengono, ognuna
//! al suo tempo.

use bevy::prelude::*;

use crate::art::Art;

/// Stelline per ogni casella di ponte.
pub const SPARKLES_PER_TILE: usize = 2;
/// Lato di una stellina, in caselle.
const SPARKLE_SIZE: f32 = 0.4;
/// Ogni quanto si riaccende una stellina, in secondi.
const SPARKLE_SECONDS: f32 = 1.4;

/// Una casella di ponte arcobaleno, nella colonna `column` del livello.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct BridgeTile {
    pub column: i32,
}

/// Una stellina di un ponte: `phase` dice quando si accende, come frazione del suo giro.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct BridgeSparkle {
    pub phase: f32,
}

/// Dove sta la stellina `index` della colonna `column`, rispetto al centro della casella: sulle
/// strisce, sparse ma sempre uguali. Niente caso, solo numeri.
#[must_use]
pub fn sparkle_spot(column: i32, index: usize) -> Vec2 {
    #[allow(clippy::cast_precision_loss)]
    let seed = column as f32 * 0.618_034 + index as f32 * 0.414_214;
    let x = (seed.fract() - 0.5) * 0.9;
    let y = 0.42 - (seed * 1.7).fract() * 0.4;
    Vec2::new(x, y)
}

/// Quando si accende la stellina `index` della colonna `column`, come frazione del giro.
#[must_use]
pub fn sparkle_phase(column: i32, index: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let seed = (column * 7) as f32 + (index * 3) as f32;
    (seed * 0.37).fract()
}

/// Quanto brilla una stellina, da 0 a 1: un lampo breve, poi niente fino al giro dopo.
#[must_use]
pub fn glint(seconds: f32, phase: f32) -> f32 {
    let turn = (seconds / SPARKLE_SECONDS + phase).fract();
    (1.0 - (turn * 5.0 - 1.0).abs()).max(0.0)
}

/// Fa luccicare i ponti.
pub struct BridgePlugin;

impl Plugin for BridgePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (sprinkle_sparkles, twinkle_sparkles).chain());
    }
}

/// Ogni casella di ponte appena disegnata riceve le sue stelline, spente.
fn sprinkle_sparkles(
    mut commands: Commands,
    art: Res<Art>,
    tiles: Query<(Entity, &BridgeTile), Added<BridgeTile>>,
) {
    for (entity, tile) in &tiles {
        commands.entity(entity).with_children(|tile_entity| {
            for index in 0..SPARKLES_PER_TILE {
                tile_entity.spawn((
                    BridgeSparkle {
                        phase: sparkle_phase(tile.column, index),
                    },
                    Sprite {
                        image: art.star.clone(),
                        custom_size: Some(Vec2::splat(SPARKLE_SIZE)),
                        color: Color::WHITE.with_alpha(0.0),
                        ..default()
                    },
                    Transform::from_translation(sparkle_spot(tile.column, index).extend(0.1)),
                ));
            }
        });
    }
}

/// Le stelline si accendono, crescono e si spengono.
fn twinkle_sparkles(
    time: Res<Time>,
    mut sparkles: Query<(&BridgeSparkle, &mut Sprite, &mut Transform)>,
) {
    for (sparkle, mut sprite, mut transform) in &mut sparkles {
        let shine = glint(time.elapsed_secs(), sparkle.phase);
        sprite.color = Color::WHITE.with_alpha(shine);
        transform.scale = Vec3::splat(0.3 + 0.7 * shine);
    }
}

#[cfg(test)]
mod tests;
