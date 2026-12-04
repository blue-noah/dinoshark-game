use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;

use super::*;
use crate::day::Day;

/// Un'App senza finestra né GPU, con gli asset letti dalla cartella `assets` del workspace.
pub(crate) fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    app
}

#[test]
fn given_the_game_plugin_when_the_prototype_level_is_loaded_then_a_day_starts_on_it() {
    let mut app = headless_app();
    app.add_plugins(GamePlugin);

    let deadline = Instant::now() + Duration::from_secs(10);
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
    let start: Vec2 = level.start();

    assert_eq!(start, Vec2::new(0.5, 1.0));
}
