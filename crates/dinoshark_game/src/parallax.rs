//! Lo sfondo a più piani: ogni piano scorre più lento quanto più è lontano, si ripete senza fine
//! e si tinge della luce del momento, con un velo di foschia sui piani lontani.

use bevy::prelude::*;

use crate::view::GameCamera;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::daylight::{Daylight, HORIZON_Y, blend, light, sky};

/// Un piano dello sfondo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Il disegno, dentro `assets`.
    pub path: &'static str,
    /// Quanto scorre rispetto al gioco: 0 fermo come il cielo, 1 come il terreno, oltre 1 davanti.
    pub factor: f32,
    /// Larghezza e altezza nel mondo, in caselle: i disegni usano 64 unità per casella.
    pub size: Vec2,
    /// Dove poggia il bordo inferiore, nel mondo.
    pub bottom: f32,
    /// Profondità di disegno: i piani lontani hanno z più basso.
    pub z: f32,
    /// Quanto il piano prende il colore dell'orizzonte: la foschia della distanza.
    pub haze: f32,
    /// Quanto scorre da solo, in caselle al secondo: il vento sulle nuvole, le onde sul mare.
    pub drift: f32,
}

const fn layer(
    path: &'static str,
    factor: f32,
    height_units: f32,
    bottom: f32,
    z: f32,
    haze: f32,
    drift: f32,
) -> Layer {
    Layer {
        path,
        factor,
        size: Vec2::new(BEACH_WIDTH, height_units / UNITS_PER_TILE),
        bottom,
        z,
        haze,
        drift,
    }
}

/// Unità dei disegni dello sfondo per casella.
pub const UNITS_PER_TILE: f32 = 64.0;
/// Larghezza di ogni piano della spiaggia, in caselle: 2048 unità.
pub const BEACH_WIDTH: f32 = 2048.0 / UNITS_PER_TILE;

/// La spiaggia del mondo rosso, dal piano più lontano al primo piano.
pub const BEACH: [Layer; 7] = [
    layer(
        "art/beach/clouds_far.svg",
        0.04,
        288.0,
        6.0,
        -80.0,
        0.3,
        0.12,
    ),
    layer(
        "art/beach/islands.svg",
        0.1,
        168.0,
        HORIZON_Y - 0.3,
        -70.0,
        0.45,
        0.0,
    ),
    layer(
        "art/beach/clouds_near.svg",
        0.16,
        224.0,
        HORIZON_Y + 0.4,
        -60.0,
        0.2,
        0.25,
    ),
    layer(
        "art/beach/sea.svg",
        0.22,
        208.0,
        SEA_BOTTOM,
        -50.0,
        0.15,
        0.0,
    ),
    layer(
        "art/beach/sea_glints.svg",
        0.22,
        208.0,
        SEA_BOTTOM,
        -49.0,
        0.15,
        -0.35,
    ),
    layer("art/beach/dunes.svg", 0.5, 448.0, -1.5, -40.0, 0.05, 0.0),
    layer("art/beach/front.svg", 1.3, 96.0, -0.8, 5.0, 0.0, 0.0),
];

/// Dove finisce il mare in basso: sotto l'orizzonte di tutta la sua altezza.
const SEA_BOTTOM: f32 = HORIZON_Y - 208.0 / UNITS_PER_TILE;

/// La vista più larga che lo sfondo copre, in caselle: uno schermo ultra-largo.
pub const MAX_VIEW_WIDTH: f32 = 40.0;

/// Quante copie di un piano largo `width` servono per coprire la vista più larga mentre scorre.
#[must_use]
pub fn copies(width: f32) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let needed = (MAX_VIEW_WIDTH / width).ceil() as usize;
    needed + 1
}

/// Il centro della copia `copy` di un piano, nel mondo, con la telecamera in `camera_x` e il
/// piano spostato da solo di `drifted` caselle verso destra.
///
/// Rispetto allo schermo il piano scorre di `factor` caselle per ogni casella della telecamera;
/// le copie si danno il cambio così che la vista sia sempre coperta.
#[must_use]
pub fn copy_x(camera_x: f32, factor: f32, width: f32, copy: usize, drifted: f32) -> f32 {
    let scroll = (camera_x * factor - drifted).rem_euclid(width);
    #[allow(clippy::cast_precision_loss)]
    let copy = copy as f32;
    camera_x - MAX_VIEW_WIDTH / 2.0 - scroll + width * (copy + 0.5)
}

/// Il colore con cui tingere un piano: la luce del momento, velata dall'orizzonte se è lontano.
#[must_use]
pub fn layer_tint(layer: &Layer, progress: f32, darkness: f32) -> Color {
    let horizon = sky(progress, darkness).horizon;
    blend(light(progress, darkness), horizon, layer.haze)
}

/// Una copia di un piano dello sfondo.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backdrop {
    pub layer: usize,
    pub copy: usize,
}

/// Disegna lo sfondo e lo fa scorrere.
pub struct ParallaxPlugin;

impl Plugin for ParallaxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_backdrop).add_systems(
            PostUpdate,
            (scroll_backdrop, tint_backdrop).before(TransformSystems::Propagate),
        );
    }
}

fn spawn_backdrop(mut commands: Commands, art: Res<Art>) {
    for (index, layer) in BEACH.iter().enumerate() {
        let image = art.layers.get(index).cloned().unwrap_or_default();
        for copy in 0..copies(layer.size.x) {
            commands.spawn((
                Backdrop { layer: index, copy },
                Sprite {
                    image: image.clone(),
                    custom_size: Some(layer.size),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, layer.bottom, layer.z),
            ));
        }
    }
}

fn scroll_backdrop(
    time: Res<Time>,
    camera: Single<&Transform, (With<GameCamera>, Without<Backdrop>)>,
    mut copies: Query<(&Backdrop, &mut Transform)>,
) {
    for (backdrop, mut transform) in &mut copies {
        let layer = BEACH[backdrop.layer];
        transform.translation.x = copy_x(
            camera.translation.x,
            layer.factor,
            layer.size.x,
            backdrop.copy,
            layer.drift * time.elapsed_secs(),
        );
    }
}

fn tint_backdrop(daylight: Res<Daylight>, mut copies: Query<(&Backdrop, &mut Sprite)>) {
    for (backdrop, mut sprite) in &mut copies {
        sprite.color = layer_tint(&BEACH[backdrop.layer], daylight.progress, daylight.darkness);
    }
}

#[cfg(test)]
mod tests;
