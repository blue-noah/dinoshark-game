//! Il gioco vero, in finestra, con la freccia destra tenuta premuta: dopo alcuni secondi salva
//! una schermata e chiude. Serve a guardare il risultato senza giocare. Con `mappa` apre la mappa
//! dei mondi un secondo prima della schermata; con `titolo` mostra la schermata iniziale, e con
//! `inizia` la lascia un secondo prima; con `torna` ci torna dal gioco, e con `esci` chiede se uscire. Con `buca`
//! le buche sono aperte, e il dinoshark ci cade.
//!
//! `cargo run -p dinoshark --example screenshot -- <secondi> <file.png> [larghezza] [altezza] [mappa|titolo|inizia|torna|esci|buca]`
#![allow(
    clippy::needless_pass_by_value,
    reason = "i sistemi Bevy ricevono le risorse per valore"
)]

use std::time::Duration;

use bevy::app::AppExit;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PrimaryWindow, WindowLevel};
use dinoshark_game::GamePlugin;
use dinoshark_game::day::{Challenge, Journey, PlayerIntent};
use dinoshark_game::map::WorldMap;
use dinoshark_game::quit::Question;
use dinoshark_game::title::TitleScreen;

#[derive(Resource)]
struct Plan {
    shoot_at: Duration,
    /// Che cosa mostrare: la parola della riga di comando.
    word: String,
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
    if word == "buca" {
        // A difficoltà normale: nella più facile sono chiuse dai ponti.
        app.insert_resource(Challenge(TitleScreen::default().difficulty.next()));
    }
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dinoshark".into(),
                resolution: (width, height).into(),
                // Coperta da altre finestre verrebbe nera.
                window_level: WindowLevel::AlwaysOnTop,
                ..default()
            }),
            ..default()
        }),
        GamePlugin,
    ))
    .insert_resource(Plan {
        shoot_at: Duration::from_secs_f32(seconds),
        word: word.to_owned(),
        path,
        shot: false,
    })
    .add_systems(
        Update,
        (open_map, shoot, leave_title, come_back, ask_to_quit),
    )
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
    if plan.word == "mappa" && !map.open && time.elapsed() >= map_at {
        // Con l'intenzione del momento, come fa il gioco: la freccia tenuta non sposta il dinoshark.
        map.open_on(journey.0.world(), intent.0);
    }
}

/// Preme il salto un secondo prima della schermata.
fn leave_title(time: Res<Time>, plan: Res<Plan>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if plan.word == "inizia" && time.elapsed() + Duration::from_secs(1) >= plan.shoot_at {
        keys.press(KeyCode::Space);
    }
}

/// Preme Esc tre secondi prima della schermata: i disegni del titolo si caricano di nuovo. Lo manda
/// come fa la tastiera, perché conta solo nel fotogramma in cui arriva.
fn come_back(
    time: Res<Time>,
    plan: Res<Plan>,
    window: Single<Entity, With<PrimaryWindow>>,
    mut keyboard: MessageWriter<KeyboardInput>,
    mut done: Local<bool>,
) {
    if plan.word == "torna" && !*done && time.elapsed() + Duration::from_secs(3) >= plan.shoot_at {
        *done = true;
        keyboard.write(KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: Key::Escape,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: *window,
        });
    }
}

/// Apre la domanda un secondo prima della schermata.
fn ask_to_quit(time: Res<Time>, plan: Res<Plan>, mut question: ResMut<Question>) {
    if plan.word == "esci"
        && !question.0
        && time.elapsed() + Duration::from_secs(1) >= plan.shoot_at
    {
        question.0 = true;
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
