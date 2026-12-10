//! Le palme dietro la spiaggia: stanno tra la duna di dietro e quella davanti, scorrono con loro e
//! le chiome ondeggiano nel vento, ognuna col suo ritmo.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::daylight::Daylight;
use crate::parallax::{BEACH, Backdrop, UNITS_PER_TILE, layer_tint};

/// Il piano a cui sono attaccate le palme: la duna di dietro.
pub const PALM_LAYER: usize = 6;
/// Grandezza del tronco e della chioma, in caselle, per una palma in scala 1.
pub const TRUNK_SIZE: Vec2 = Vec2::new(64.0 / UNITS_PER_TILE, 212.0 / UNITS_PER_TILE);
pub const CROWN_SIZE: Vec2 = Vec2::new(248.0 / UNITS_PER_TILE, 236.0 / UNITS_PER_TILE);
/// Dove sta la chioma rispetto alla base del tronco, in caselle.
pub const CROWN_AT: Vec2 = Vec2::new(22.0 / UNITS_PER_TILE, 204.0 / UNITS_PER_TILE);
/// Quanto ondeggia la chioma, in radianti, e il tronco rispetto alla chioma.
pub const CROWN_SWAY: f32 = 0.07;
const TRUNK_SHARE: f32 = 0.2;
/// Quante volte al secondo ondeggia una palma.
const SWAY_RATE: f32 = 0.35;

/// Una palma nel disegno della spiaggia, largo 2048 unità e alto 576: dove poggia la base, quanto è
/// grande e se guarda dall'altra parte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palm {
    pub base: Vec2,
    pub scale: f32,
    pub flipped: bool,
}

pub const PALMS: [Palm; 4] = [
    Palm {
        base: Vec2::new(300.0, 342.0),
        scale: 1.0,
        flipped: false,
    },
    Palm {
        base: Vec2::new(372.0, 354.0),
        scale: 0.78,
        flipped: false,
    },
    Palm {
        base: Vec2::new(1180.0, 344.0),
        scale: 0.92,
        flipped: true,
    },
    Palm {
        base: Vec2::new(1720.0, 350.0),
        scale: 0.85,
        flipped: false,
    },
];

impl Palm {
    /// Dove sta la base rispetto al centro del bordo in basso del piano, in caselle.
    #[must_use]
    pub fn offset(&self) -> Vec2 {
        Vec2::new(self.base.x - 1024.0, 576.0 - self.base.y) / UNITS_PER_TILE
    }
}

/// Di quanto è piegata la chioma della palma `index` adesso.
#[must_use]
pub fn crown_sway(seconds: f32, index: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let phase = index as f32 * 1.7;
    CROWN_SWAY * (TAU * SWAY_RATE * seconds + phase).sin()
}

/// Il tronco di una palma, con la chioma come figlia.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trunk(pub usize);

/// La chioma della palma.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crown(pub usize);

pub struct PalmsPlugin;

impl Plugin for PalmsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (plant_palms, sway_palms, tint_palms).chain());
    }
}

/// Ogni copia della duna di dietro riceve le sue palme.
fn plant_palms(
    mut commands: Commands,
    art: Res<Art>,
    dunes: Query<(Entity, &Backdrop), Added<Backdrop>>,
) {
    for (dune, backdrop) in &dunes {
        if backdrop.layer != PALM_LAYER {
            continue;
        }
        for (index, palm) in PALMS.iter().enumerate() {
            let flip = if palm.flipped { -1.0 } else { 1.0 };
            commands.spawn((
                Trunk(index),
                Sprite {
                    image: art.palm_trunk.clone(),
                    custom_size: Some(TRUNK_SIZE),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(palm.offset().extend(0.5)).with_scale(Vec3::new(
                    flip * palm.scale,
                    palm.scale,
                    1.0,
                )),
                ChildOf(dune),
                children![(
                    Crown(index),
                    Sprite {
                        image: art.palm_crown.clone(),
                        custom_size: Some(CROWN_SIZE),
                        ..default()
                    },
                    Transform::from_translation(CROWN_AT.extend(0.01)),
                )],
            ));
        }
    }
}

fn sway_palms(
    time: Res<Time>,
    mut trunks: Query<(&Trunk, &mut Transform), Without<Crown>>,
    mut crowns: Query<(&Crown, &mut Transform), Without<Trunk>>,
) {
    let seconds = time.elapsed_secs();
    for (trunk, mut transform) in &mut trunks {
        transform.rotation = Quat::from_rotation_z(crown_sway(seconds, trunk.0) * TRUNK_SHARE);
    }
    for (crown, mut transform) in &mut crowns {
        transform.rotation = Quat::from_rotation_z(crown_sway(seconds, crown.0));
    }
}

type PalmParts = Or<(With<Trunk>, With<Crown>)>;

/// Le palme prendono la luce e la foschia della loro duna.
fn tint_palms(daylight: Option<Res<Daylight>>, mut sprites: Query<&mut Sprite, PalmParts>) {
    let Some(daylight) = daylight else {
        return;
    };
    let tint = layer_tint(&BEACH[PALM_LAYER], daylight.progress, daylight.darkness);
    for mut sprite in &mut sprites {
        sprite.color = tint;
    }
}

#[cfg(test)]
mod tests;
