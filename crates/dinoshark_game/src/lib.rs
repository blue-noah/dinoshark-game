//! Shell Bevy del gioco (ADR 0002): un plugin per funzionalità, nessuna regola di gioco.
#![allow(
    clippy::needless_pass_by_value,
    reason = "i sistemi Bevy ricevono Res, Query e Commands per valore"
)]

use bevy::prelude::*;

pub mod anim;
pub mod art;
pub mod bedtime;
pub mod bridge;
pub mod bubble;
pub mod critter;
pub mod day;
pub mod day_music;
pub mod daylight;
pub mod drawing;
pub mod feedback;
pub mod food;
pub mod frame;
pub mod ground;
pub mod input;
pub mod keys;
pub mod level_asset;
pub mod living;
pub mod map;
pub mod numbers;
pub mod ornament;
pub mod palette;
pub mod parallax;
pub mod place;
pub mod quit;
pub mod ready;
pub mod recap;
pub mod save;
pub mod shadow;
pub mod shake;
pub mod sky;
pub mod sound;
pub mod sound_switch;
#[cfg(not(target_arch = "wasm32"))]
pub mod svg_asset;
pub mod swallow;
pub mod title;
pub mod touch;
pub mod view;
pub mod water;
pub mod weather;
pub mod window;

/// Durata di un passo della simulazione, in secondi, per le animazioni dello shell: il core conta
/// in passi interi (ADR 0003, ADR 0027).
#[allow(clippy::cast_precision_loss)]
pub const TICK_SECONDS: f32 = 1.0 / dinoshark_core::TICKS_PER_SECOND as f32;

/// Raccoglie tutti i plugin del gioco. Il binario lo aggiunge sopra a `DefaultPlugins`.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            drawing::DrawingPlugin,
            art::ArtPlugin,
            level_asset::LevelAssetPlugin,
            day::DayPlugin,
            save::SavePlugin,
            input::InputPlugin,
            view::ViewPlugin,
            daylight::DaylightPlugin,
            sky::SkyPlugin,
            parallax::ParallaxPlugin,
            (numbers::NumbersPlugin, recap::RecapPlugin),
        ))
        .add_plugins((
            anim::AnimPlugin,
            bridge::BridgePlugin,
            critter::CritterPlugin,
            (food::FoodPlugin, ground::GroundPlugin, ready::ReadyPlugin),
            shake::ShakePlugin,
            bedtime::BedtimePlugin,
            shadow::ShadowPlugin,
            frame::FramePlugin,
            swallow::SwallowPlugin,
            (living::LivingPlugin, ornament::OrnamentPlugin),
            weather::WeatherPlugin,
            (
                feedback::FeedbackPlugin,
                bubble::BubblePlugin,
                water::WaterPlugin,
            ),
            touch::TouchControlsPlugin,
            map::WorldMapPlugin,
            window::WindowModePlugin,
        ))
        .add_plugins((
            sound::SoundPlugin,
            day_music::DayMusicPlugin,
            sound_switch::SoundSwitchPlugin,
            title::TitlePlugin,
        ));
        // Nel browser si chiude la scheda: uscire lascerebbe la pagina ferma.
        #[cfg(not(target_arch = "wasm32"))]
        app.add_plugins(quit::QuitPlugin);
    }
}

#[cfg(test)]
mod tests;
