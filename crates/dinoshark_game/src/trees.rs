//! Gli alberi dietro il gioco: palme sulla spiaggia, querce nel bosco, abeti in montagna. Stanno sul
//! piano di dietro, scorrono con lui e le chiome ondeggiano nel vento, ognuna col suo ritmo.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::daylight::Daylight;
use crate::parallax::{Backdrop, UNITS_PER_TILE, layer_tint};
use crate::place::Place;

/// Un albero sul suo piano, largo 2048 unità e misurato come se fosse alto 576: dove poggia la
/// base, quanto è grande e se guarda dall'altra parte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub base: Vec2,
    pub scale: f32,
    pub flipped: bool,
}

impl Tree {
    /// Dove sta la base rispetto al centro del bordo in basso del piano, in caselle.
    #[must_use]
    pub fn offset(&self) -> Vec2 {
        Vec2::new(self.base.x - 1024.0, 576.0 - self.base.y) / UNITS_PER_TILE
    }
}

const fn tree(x: f32, y: f32, scale: f32, flipped: bool) -> Tree {
    Tree {
        base: Vec2::new(x, y),
        scale,
        flipped,
    }
}

/// Gli alberi di un posto e come sono fatti.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grove {
    /// Il piano a cui sono attaccati.
    pub layer: usize,
    /// I disegni del tronco e della chioma, dentro `assets`.
    pub trunk_path: &'static str,
    pub crown_path: &'static str,
    /// Grandezza del tronco e della chioma, in caselle, per un albero in scala 1.
    pub trunk: Vec2,
    pub crown: Vec2,
    /// Dove sta il centro della chioma rispetto alla base del tronco, in caselle.
    pub crown_at: Vec2,
    /// Quanto ondeggia la chioma, in radianti.
    pub sway: f32,
    pub trees: &'static [Tree],
}

const fn units(x: f32, y: f32) -> Vec2 {
    Vec2::new(x / UNITS_PER_TILE, y / UNITS_PER_TILE)
}

/// Le palme tra la duna di dietro e quella davanti.
pub const BEACH_GROVE: Grove = Grove {
    layer: 7,
    trunk_path: "art/beach/palm_trunk.svg",
    crown_path: "art/beach/palm_crown.svg",
    trunk: units(112.0, 216.0),
    crown: units(288.0, 288.0),
    crown_at: units(22.0, 204.0),
    sway: 0.07,
    trees: &[
        tree(300.0, 336.0, 1.0, false),
        tree(372.0, 344.0, 0.78, false),
        tree(1180.0, 334.0, 0.92, true),
        tree(1720.0, 340.0, 0.85, false),
    ],
};

/// Le querce sul prato, tra il prato di dietro e quello con i fiori. Dove poggiano lo dice
/// `tools/woods_layers.py`.
pub const FOREST_GROVE: Grove = Grove {
    layer: 5,
    trunk_path: "art/forest/tree_trunk.svg",
    crown_path: "art/forest/tree_crown.svg",
    trunk: units(144.0, 200.0),
    crown: units(336.0, 280.0),
    crown_at: units(0.0, 196.0),
    sway: 0.03,
    trees: &[
        tree(260.0, 334.0, 1.0, false),
        tree(700.0, 314.0, 0.85, true),
        tree(1165.0, 342.0, 0.92, false),
        tree(1770.0, 308.0, 0.95, true),
    ],
};

/// Gli abeti sulla neve, con la stella in cima.
pub const SNOW_GROVE: Grove = Grove {
    layer: 5,
    trunk_path: "art/snow/pine_trunk.svg",
    crown_path: "art/snow/pine_crown.svg",
    trunk: units(80.0, 90.0),
    crown: units(232.0, 336.0),
    crown_at: units(0.0, 186.0),
    sway: 0.025,
    trees: &[
        tree(220.0, 336.0, 1.0, false),
        tree(380.0, 334.0, 0.72, true),
        tree(980.0, 328.0, 0.72, true),
        tree(1160.0, 343.0, 0.92, false),
        tree(1760.0, 318.0, 0.98, false),
    ],
};

/// Il tronco segue la chioma solo un po'.
const TRUNK_SHARE: f32 = 0.2;
/// Quante volte al secondo ondeggia un albero.
const SWAY_RATE: f32 = 0.35;

/// Di quanto è piegata adesso la chioma dell'albero `index`, che ondeggia al massimo di `sway`.
#[must_use]
pub fn crown_sway(seconds: f32, index: usize, sway: f32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let phase = index as f32 * 1.7;
    sway * (TAU * SWAY_RATE * seconds + phase).sin()
}

/// Il tronco di un albero, con la chioma come figlia.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trunk {
    pub place: Place,
    pub index: usize,
}

/// La chioma dell'albero.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crown {
    pub place: Place,
    pub index: usize,
}

pub struct TreesPlugin;

impl Plugin for TreesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (plant_trees, sway_trees, tint_trees).chain());
    }
}

/// Ogni copia del piano di dietro riceve i suoi alberi.
fn plant_trees(
    mut commands: Commands,
    art: Res<Art>,
    backdrops: Query<(Entity, &Backdrop), Added<Backdrop>>,
) {
    for (backdrop_entity, backdrop) in &backdrops {
        let place = backdrop.place;
        let grove = place.grove();
        if backdrop.layer != grove.layer {
            continue;
        }
        for (index, tree) in grove.trees.iter().enumerate() {
            let flip = if tree.flipped { -1.0 } else { 1.0 };
            commands.spawn((
                Trunk { place, index },
                Sprite {
                    image: art.trunk(place),
                    custom_size: Some(grove.trunk),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(tree.offset().extend(0.5)).with_scale(Vec3::new(
                    flip * tree.scale,
                    tree.scale,
                    1.0,
                )),
                ChildOf(backdrop_entity),
                children![(
                    Crown { place, index },
                    Sprite {
                        image: art.crown(place),
                        custom_size: Some(grove.crown),
                        ..default()
                    },
                    Transform::from_translation(grove.crown_at.extend(0.01)),
                )],
            ));
        }
    }
}

fn sway_trees(
    time: Res<Time>,
    mut trunks: Query<(&Trunk, &mut Transform), Without<Crown>>,
    mut crowns: Query<(&Crown, &mut Transform), Without<Trunk>>,
) {
    let seconds = time.elapsed_secs();
    for (trunk, mut transform) in &mut trunks {
        let sway = crown_sway(seconds, trunk.index, trunk.place.grove().sway);
        transform.rotation = Quat::from_rotation_z(sway * TRUNK_SHARE);
    }
    for (crown, mut transform) in &mut crowns {
        let sway = crown_sway(seconds, crown.index, crown.place.grove().sway);
        transform.rotation = Quat::from_rotation_z(sway);
    }
}

/// Gli alberi prendono la luce e la foschia del loro piano.
fn tint_trees(
    daylight: Option<Res<Daylight>>,
    mut trunks: Query<(&Trunk, &mut Sprite), Without<Crown>>,
    mut crowns: Query<(&Crown, &mut Sprite), Without<Trunk>>,
) {
    let Some(daylight) = daylight else {
        return;
    };
    let tint = |place: Place| {
        let layer = &place.layers()[place.grove().layer];
        layer_tint(layer, daylight.progress, daylight.darkness)
    };
    for (trunk, mut sprite) in &mut trunks {
        sprite.color = tint(trunk.place);
    }
    for (crown, mut sprite) in &mut crowns {
        sprite.color = tint(crown.place);
    }
}

#[cfg(test)]
mod tests;
