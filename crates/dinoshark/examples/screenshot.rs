//! Il gioco vero, in finestra, con la freccia destra tenuta premuta: dopo alcuni secondi salva
//! una schermata e chiude. Serve a guardare il risultato senza giocare.
//!
//! `cargo run -p dinoshark --example screenshot -- <secondi> <file.png> [larghezza] [altezza]`
#![allow(
    clippy::needless_pass_by_value,
    reason = "i sistemi Bevy ricevono le risorse per valore"
)]

use std::time::Duration;

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use dinoshark_game::GamePlugin;

#[derive(Resource)]
struct Plan {
    shoot_at: Duration,
    path: String,
    shot: bool,
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let seconds: f32 = arguments
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4.0);
    let path = arguments.get(1).cloned().unwrap_or("schermata.png".into());
    let width: u32 = arguments
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1920);
    let height: u32 = arguments
        .get(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1080);
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Dinoshark".into(),
                    resolution: (width, height).into(),
                    ..default()
                }),
                ..default()
            }),
            GamePlugin,
        ))
        .insert_resource(Plan {
            shoot_at: Duration::from_secs_f32(seconds),
            path,
            shot: false,
        })
        .add_systems(PreUpdate, walk_right)
        .add_systems(Update, shoot)
        .run();
}

fn walk_right(mut keys: ResMut<ButtonInput<KeyCode>>) {
    keys.press(KeyCode::ArrowRight);
}

fn shoot(mut commands: Commands, time: Res<Time>, mut plan: ResMut<Plan>) {
    if time.elapsed() >= plan.shoot_at + Duration::from_secs(2) {
        commands.write_message(AppExit::Success);
    } else if time.elapsed() >= plan.shoot_at && !plan.shot {
        plan.shot = true;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(plan.path.clone()));
    }
}
