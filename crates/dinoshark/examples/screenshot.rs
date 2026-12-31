//! Il gioco vero, in finestra, con la freccia destra tenuta premuta: dopo alcuni secondi salva
//! una schermata e chiude. Serve a guardare il risultato senza giocare. Con `mappa` apre la mappa
//! dei mondi un secondo prima della schermata; con `titolo` mostra la schermata iniziale, e con
//! `inizia` la lascia un secondo prima.
//!
//! `cargo run -p dinoshark --example screenshot -- <secondi> <file.png> [larghezza] [altezza] [mappa|titolo|inizia]`
#![allow(
    clippy::needless_pass_by_value,
    reason = "i sistemi Bevy ricevono le risorse per valore"
)]

use std::time::Duration;

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use dinoshark_game::GamePlugin;
use dinoshark_game::day::{Journey, PlayerIntent};
use dinoshark_game::map::WorldMap;
use dinoshark_game::title::TitleScreen;

#[derive(Resource)]
struct Plan {
    shoot_at: Duration,
    open_map: bool,
    start: bool,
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
    let word = arguments.get(4).map_or("", String::as_str);
    let mut app = App::new();
    if matches!(word, "titolo" | "inizia") {
        app.insert_resource(TitleScreen::opening());
    } else {
        app.add_systems(PreUpdate, walk_right);
    }
    app.add_plugins((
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
        open_map: word == "mappa",
        start: word == "inizia",
        path,
        shot: false,
    })
    .add_systems(Update, (open_map, shoot, leave_title))
    .run();
}

fn walk_right(mut keys: ResMut<ButtonInput<KeyCode>>) {
    keys.press(KeyCode::ArrowRight);
}

fn open_map(
    time: Res<Time>,
    plan: Res<Plan>,
    journey: Res<Journey>,
    intent: Res<PlayerIntent>,
    mut map: ResMut<WorldMap>,
) {
    let map_at = plan.shoot_at.saturating_sub(Duration::from_secs(1));
    if plan.open_map && !map.open && time.elapsed() >= map_at {
        // Con l'intenzione del momento, come fa il gioco: la freccia tenuta non sposta il dinoshark.
        map.open_on(journey.0.world(), intent.0);
    }
}

/// Preme il salto un secondo prima della schermata.
fn leave_title(time: Res<Time>, plan: Res<Plan>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if plan.start && time.elapsed() + Duration::from_secs(1) >= plan.shoot_at {
        keys.press(KeyCode::Space);
    }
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
