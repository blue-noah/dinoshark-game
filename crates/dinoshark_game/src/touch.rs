//! I pulsanti sullo schermo per iPhone e iPad: compaiono al primo tocco, ognuno sotto la sua zona
//! (vedi [`Pad`]), e si illuminano quando un dito la preme.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::art::Art;
use crate::input::{Pad, pressed_pads};
use crate::view::{VIEW_HEIGHT, spawn_camera};

/// Lato di un pulsante, in caselle.
pub const PAD_SIZE: f32 = 1.5;
/// Davanti a tutto, rispetto alla telecamera.
const PAD_Z: f32 = 500.0;
/// Quanto si vede un pulsante non premuto, e uno premuto.
pub const IDLE_ALPHA: f32 = 0.45;
pub const PRESSED_ALPHA: f32 = 0.9;

/// Un pulsante sullo schermo.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchPad(pub Pad);

/// Dove sta il pulsante di una zona, rispetto al centro di una vista grande `view`: in basso, al
/// centro della sua zona; quello del salto più vicino al pollice destro.
#[must_use]
pub fn pad_position(pad: Pad, view: Vec2) -> Vec2 {
    let x = match pad {
        Pad::Left => 0.125,
        Pad::Right => 0.375,
        Pad::Jump => 0.8,
    };
    Vec2::new((x - 0.5) * view.x, -view.y / 2.0 + PAD_SIZE * 0.75)
}

/// Mostra i pulsanti sullo schermo.
pub struct TouchPadPlugin;

impl Plugin for TouchPadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_pads.after(spawn_camera))
            .add_systems(Update, show_pads.run_if(resource_exists::<Touches>));
    }
}

fn spawn_pads(mut commands: Commands, art: Res<Art>, camera: Single<Entity, With<Camera2d>>) {
    commands.entity(*camera).with_children(|camera| {
        for pad in Pad::ALL {
            let image = if pad == Pad::Jump {
                art.touch_jump.clone()
            } else {
                art.touch_arrow.clone()
            };
            camera.spawn((
                TouchPad(pad),
                Sprite {
                    image,
                    custom_size: Some(Vec2::splat(PAD_SIZE)),
                    flip_x: pad == Pad::Left,
                    color: Color::WHITE.with_alpha(IDLE_ALPHA),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, PAD_Z),
                Visibility::Hidden,
            ));
        }
    });
}

/// Al primo tocco i pulsanti compaiono e restano; ognuno si mette sotto la sua zona e si illumina
/// quando è premuto.
fn show_pads(
    touches: Res<Touches>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut pads: Query<(&TouchPad, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let pressed = pressed_pads(
        touches.iter().map(|touch| touch.position().x),
        window.width(),
    );
    let view = Vec2::new(VIEW_HEIGHT * window.width() / window.height(), VIEW_HEIGHT);
    for (pad, mut sprite, mut transform, mut visibility) in &mut pads {
        if !pressed.is_empty() {
            *visibility = Visibility::Inherited;
        }
        let alpha = if pressed.contains(&pad.0) {
            PRESSED_ALPHA
        } else {
            IDLE_ALPHA
        };
        sprite.color = Color::WHITE.with_alpha(alpha);
        transform.translation = pad_position(pad.0, view).extend(PAD_Z);
    }
}

#[cfg(test)]
mod tests;
