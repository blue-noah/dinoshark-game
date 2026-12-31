//! Il riflesso che attraversa il titolo e l'arcobaleno: una striscia obliqua che ridisegna, molto più
//! chiaro, il pezzo di disegno che copre. Il bordo scuro resta scuro, così sembra vernice lucida.

use bevy::asset::RenderAssetUsages;
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::scene::Piece;

/// Ogni quanto passa, quanto ci mette, quant'è larga e quanto è inclinata, in caselle.
const EVERY: f32 = 4.5;
const SWEEP_SECONDS: f32 = 1.3;
const WIDTH: f32 = 1.5;
const SLANT: f32 = 0.35;
/// Da dove parte e dove arriva: oltre i capi dell'arcobaleno più largo.
const REACH: f32 = 8.5;
/// Quante volte più chiaro è il disegno sotto la striscia.
const GLOW: f32 = 3.2;

/// La striscia di luce su un pezzo, figlia del suo sprite.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shine(pub Piece);

/// Dov'è la striscia dopo `seconds` secondi; niente tra un passaggio e l'altro.
#[must_use]
pub fn place(seconds: f32) -> Option<f32> {
    let along = (seconds % EVERY) / SWEEP_SECONDS;
    (along < 1.0).then_some(REACH * (2.0 * along - 1.0))
}

/// La striscia, larga e alta 1: piena in mezzo, trasparente ai lati.
#[must_use]
pub fn band() -> Mesh {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    for (x, alpha) in [(-0.5, 0.0), (0.0, 0.9), (0.5, 0.0)] {
        for y in [-0.5, 0.5] {
            let x = x + SLANT * y;
            positions.push([x, y, 0.0]);
            // Nel disegno l'altezza va all'ingiù; la larghezza la sistema `window`.
            uvs.push([x, 0.5 - y]);
            colors.push([1.0, 1.0, 1.0, alpha]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U16(vec![0, 2, 1, 1, 2, 3, 2, 4, 3, 3, 4, 5]))
}

/// Il disegno `image`, più chiaro.
#[must_use]
pub fn material(image: Handle<Image>) -> ColorMaterial {
    ColorMaterial {
        color: Color::linear_rgb(GLOW, GLOW, GLOW),
        texture: Some(image),
        ..default()
    }
}

/// Quale parte del disegno, largo `width` caselle, sta sotto la striscia che ha il centro a `x`
/// caselle dal suo.
#[must_use]
pub fn window(x: f32, width: f32) -> Affine2 {
    Affine2::from_scale_angle_translation(
        Vec2::new(WIDTH / width, 1.0),
        0.0,
        Vec2::new(0.5 + x / width, 0.0),
    )
}

/// Le strisce di luce, mai anche pezzi della scena.
type Shines<'w, 's> = Query<
    'w,
    's,
    (
        &'static ChildOf,
        &'static MeshMaterial2d<ColorMaterial>,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (With<Shine>, Without<Piece>),
>;

pub(super) fn sweep(
    time: Res<Time>,
    pieces: Query<(&Sprite, &Transform), With<Piece>>,
    mut shines: Shines,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let place = place(time.elapsed_secs());
    for (parent, material, mut transform, mut visibility) in &mut shines {
        let near = pieces
            .get(parent.parent())
            .ok()
            .and_then(|(sprite, piece)| {
                let (size, x) = (
                    sprite.custom_size.unwrap_or_default(),
                    place? - piece.translation.x,
                );
                (x.abs() < f32::midpoint(size.x, WIDTH * (1.0 + SLANT))).then_some((size, x))
            });
        visibility.set_if_neq(if near.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some((size, x)) = near
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            // Appena davanti al suo pezzo, e dietro al prossimo.
            transform.translation = Vec3::new(x, 0.0, 0.05);
            transform.scale = Vec3::new(WIDTH, size.y, 1.0);
            material.uv_transform = window(x, size.x);
        }
    }
}

#[cfg(test)]
mod tests;
