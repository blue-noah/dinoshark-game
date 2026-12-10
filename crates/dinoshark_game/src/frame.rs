//! La cornice: il gioco occupa un po' meno dello schermo, dentro un bordo con gli angoli
//! arrotondati, anche a schermo intero. I pezzi della cornice sono figli della telecamera, come i
//! comandi touch, e si adattano alla finestra a ogni fotogramma.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::art::Art;
use crate::palette::FRAME;
use crate::view::{VIEW_HEIGHT, spawn_camera};

/// Lo spessore della cornice, come parte del lato più corto della finestra, e i suoi limiti in
/// punti.
const MARGIN_SHARE: f32 = 0.025;
const MIN_MARGIN: f32 = 6.0;
const MAX_MARGIN: f32 = 28.0;
/// Il raggio degli angoli, rispetto allo spessore.
const RADIUS_SHARE: f32 = 1.6;
/// Sotto i comandi touch, sopra tutto il resto.
const FRAME_Z: f32 = 450.0;

/// Un pezzo della cornice: i quattro lati e i quattro angoli.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Top,
    Bottom,
    Left,
    Right,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Piece {
    pub const ALL: [Self; 8] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// Gli angoli usano il disegno dell'angolo, girato; i lati sono rettangoli pieni.
    #[must_use]
    pub fn is_corner(self) -> bool {
        !matches!(self, Self::Top | Self::Bottom | Self::Left | Self::Right)
    }

    /// Come girare il disegno dell'angolo in alto a sinistra: in orizzontale e in verticale.
    #[must_use]
    pub fn flips(self) -> (bool, bool) {
        (
            matches!(self, Self::TopRight | Self::BottomRight),
            matches!(self, Self::BottomLeft | Self::BottomRight),
        )
    }
}

/// Lo spessore della cornice per una finestra grande `size` punti.
#[must_use]
pub fn margin(size: Vec2) -> f32 {
    (size.min_element() * MARGIN_SHARE).clamp(MIN_MARGIN, MAX_MARGIN)
}

/// Dove sta un pezzo e quanto è grande, in punti, rispetto al centro della finestra, y in su.
#[must_use]
pub fn placement(piece: Piece, size: Vec2) -> (Vec2, Vec2) {
    let thickness = margin(size);
    let radius = thickness * RADIUS_SHARE;
    let half = size / 2.0;
    let corner = half - Vec2::splat(thickness + radius / 2.0);
    match piece {
        Piece::Top => (
            Vec2::new(0.0, half.y - thickness / 2.0),
            Vec2::new(size.x, thickness),
        ),
        Piece::Bottom => (
            Vec2::new(0.0, thickness / 2.0 - half.y),
            Vec2::new(size.x, thickness),
        ),
        Piece::Left => (
            Vec2::new(thickness / 2.0 - half.x, 0.0),
            Vec2::new(thickness, size.y),
        ),
        Piece::Right => (
            Vec2::new(half.x - thickness / 2.0, 0.0),
            Vec2::new(thickness, size.y),
        ),
        Piece::TopLeft => (Vec2::new(-corner.x, corner.y), Vec2::splat(radius)),
        Piece::TopRight => (corner, Vec2::splat(radius)),
        Piece::BottomLeft => (-corner, Vec2::splat(radius)),
        Piece::BottomRight => (Vec2::new(corner.x, -corner.y), Vec2::splat(radius)),
    }
}

pub struct FramePlugin;

impl Plugin for FramePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_frame.after(spawn_camera))
            .add_systems(Update, fit_frame);
    }
}

fn spawn_frame(mut commands: Commands, art: Res<Art>, camera: Single<Entity, With<Camera2d>>) {
    for piece in Piece::ALL {
        let (flip_x, flip_y) = piece.flips();
        commands.spawn((
            piece,
            Sprite {
                image: if piece.is_corner() {
                    art.frame_corner.clone()
                } else {
                    Handle::default()
                },
                color: FRAME,
                flip_x,
                flip_y,
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, FRAME_Z),
            ChildOf(*camera),
        ));
    }
}

/// La cornice segue la finestra: da punti a caselle, come vede la telecamera.
fn fit_frame(
    window: Single<&Window, With<PrimaryWindow>>,
    mut pieces: Query<(&Piece, &mut Sprite, &mut Transform)>,
) {
    let size = window.size();
    let tiles_per_point = VIEW_HEIGHT / size.y;
    for (piece, mut sprite, mut transform) in &mut pieces {
        let (center, extent) = placement(*piece, size);
        transform.translation = (center * tiles_per_point).extend(FRAME_Z);
        sprite.custom_size = Some(extent * tiles_per_point);
    }
}

#[cfg(test)]
mod tests;
