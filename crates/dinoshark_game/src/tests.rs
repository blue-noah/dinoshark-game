use std::sync::Mutex;
use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::log::tracing;
use bevy::log::tracing_subscriber;
use bevy::log::tracing_subscriber::fmt::MakeWriter;

use super::*;
use crate::day::Day;

/// Un'App senza finestra né GPU, con gli asset letti dalla cartella `assets` del workspace.
pub(crate) fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    app
}

/// Fa girare i sistemi della schedule su un solo thread, quello del test: così scrivono nel log
/// raccolto da [`logged`].
pub(crate) fn single_threaded(app: &mut App, schedule: impl ScheduleLabel) {
    app.edit_schedule(schedule, |schedule| {
        schedule.set_executor(SingleThreadedExecutor::new());
    });
}

/// Fa girare `run` e restituisce quello che ha scritto nel log del thread del test.
pub(crate) fn logged(run: impl FnOnce()) -> String {
    let written: &'static Mutex<Vec<u8>> = Box::leak(Box::default());
    let subscriber = tracing_subscriber::fmt()
        .with_writer(|| written.make_writer())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    String::from_utf8(written.lock().unwrap().clone()).unwrap()
}

#[test]
fn given_the_game_plugin_when_the_prototype_level_is_loaded_then_a_day_starts_on_it() {
    let mut app = headless_app();
    app.add_plugins(GamePlugin);

    let deadline = Instant::now() + Duration::from_mins(1);
    while app.world().get_resource::<Day>().is_none() && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    let day = app.world().resource::<Day>();
    assert_eq!(day.simulation.level().width(), 72);
    assert_eq!(day.simulation.tick(), 0);
}

#[test]
fn given_a_position_from_the_core_when_bevy_uses_it_then_no_conversion_is_needed() {
    let level = dinoshark_core::Level::from_ascii("S\n#").unwrap();

    // Compila solo se core e Bevy usano lo stesso glam (ADR 0002).
    let start: Vec2 = level.start().to_vec2();

    assert_eq!(start, Vec2::new(0.5, 1.0));
}

#[test]
fn given_the_core_steps_when_measuring_one_in_seconds_then_sixty_make_a_second() {
    assert!((TICK_SECONDS * 60.0 - 1.0).abs() < 1e-6, "{TICK_SECONDS}");
}
