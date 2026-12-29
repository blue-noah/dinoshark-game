//! I particolari dello sfondo che si muovono da soli: le pale del mulino e la finestra della casetta,
//! che si accende la sera (ADR 0056). Come gli alberi, sono attaccati al loro piano.

use bevy::prelude::*;

use crate::art::Art;
use crate::daylight::{Daylight, sunset};
use crate::parallax::{Backdrop, UNITS_PER_TILE, layer_tint};

/// Che cosa fa un particolare.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Motion {
    /// Gira, di tanti radianti al secondo.
    Spins(f32),
    /// Si accende al tramonto e resta acceso di notte.
    LightsUp,
}

/// Un particolare di un piano.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ornament {
    /// Il piano a cui è attaccato.
    pub layer: usize,
    /// Il disegno, dentro `assets`, e la sua grandezza in caselle.
    pub path: &'static str,
    pub size: Vec2,
    /// Dove sta il centro, nelle unità del piano: dall'angolo in alto a sinistra.
    pub at: Vec2,
    pub motion: Motion,
}

/// Grandezza dei particolari: disegni da 64 × 64 unità.
const SIZE: Vec2 = Vec2::splat(64.0 / UNITS_PER_TILE);

/// La finestra della casetta, la stessa nel bosco e sulla neve. I punti li dice
/// `tools/woods_layers.py`.
const WINDOW: Ornament = Ornament {
    layer: 4,
    path: "art/sky/window_glow.svg",
    size: SIZE,
    at: Vec2::new(1513.5, 89.0),
    motion: Motion::LightsUp,
};

/// Il mulino sulla collina e la casetta nella radura.
pub const FOREST_ORNAMENTS: [Ornament; 2] = [
    Ornament {
        layer: 3,
        path: "art/forest/mill_sails.svg",
        size: SIZE,
        at: Vec2::new(1310.0, 50.0),
        motion: Motion::Spins(-0.35),
    },
    WINDOW,
];

/// La casetta sulla neve.
pub const SNOW_ORNAMENTS: [Ornament; 1] = [WINDOW];

/// Quanto è accesa una finestra: niente di giorno, piena dal tramonto a tutta la notte.
#[must_use]
pub fn window_light(progress: f32, darkness: f32) -> f32 {
    sunset(progress, 0.0).max(darkness)
}

/// Un particolare attaccato a una copia del suo piano.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Attached {
    pub backdrop: Backdrop,
    pub ornament: Ornament,
}

pub struct OrnamentPlugin;

impl Plugin for OrnamentPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, (attach_ornaments, move_ornaments).chain());
    }
}

/// Ogni copia di un piano riceve i suoi particolari.
fn attach_ornaments(
    mut commands: Commands,
    art: Res<Art>,
    backdrops: Query<(Entity, &Backdrop), Added<Backdrop>>,
) {
    for (entity, backdrop) in &backdrops {
        let size = backdrop.spec().size;
        for (index, ornament) in backdrop.place.ornaments().iter().enumerate() {
            if ornament.layer != backdrop.layer {
                continue;
            }
            let at = ornament.at / UNITS_PER_TILE;
            commands.spawn((
                Attached {
                    backdrop: *backdrop,
                    ornament: *ornament,
                },
                Sprite {
                    image: art.ornament(backdrop.place, index),
                    custom_size: Some(ornament.size),
                    ..default()
                },
                // Il piano è ancorato al centro del suo bordo in basso.
                Transform::from_xyz(at.x - size.x / 2.0, size.y - at.y, 0.1),
                ChildOf(entity),
            ));
        }
    }
}

fn move_ornaments(
    time: Res<Time>,
    daylight: Res<Daylight>,
    mut ornaments: Query<(&Attached, &mut Transform, &mut Sprite)>,
) {
    let (progress, darkness) = (daylight.progress, daylight.darkness);
    for (attached, mut transform, mut sprite) in &mut ornaments {
        match attached.ornament.motion {
            Motion::Spins(speed) => {
                transform.rotation = Quat::from_rotation_z(speed * time.elapsed_secs());
                sprite.color = layer_tint(attached.backdrop.spec(), progress, darkness);
            }
            Motion::LightsUp => {
                sprite.color = Color::WHITE.with_alpha(window_light(progress, darkness));
            }
        }
    }
}

#[cfg(test)]
mod tests;
