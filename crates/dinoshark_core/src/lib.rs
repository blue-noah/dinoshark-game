//! Regole del gioco come funzioni pure su dati (ADR 0002).
//!
//! Niente I/O, niente orologio, niente caso non controllato, niente Bevy. E niente sistema
//! operativo: solo `core` e `alloc`, così le stesse regole girano anche sull'Amiga (ADR 0026).
//! I test usano `std`.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod controller;
pub mod critter;
pub mod difficulty;
pub mod fixed;
pub mod food;
pub mod intent;
pub mod level;
pub mod orchard;
pub mod progress;
pub mod settings;
pub mod simulation;
pub mod tally;
pub mod tuning;

pub use controller::{Dinoshark, Event};
pub use critter::{Critter, Species};
pub use difficulty::Difficulty;
pub use fixed::{Fixed, FixedVec2, TICKS_PER_SECOND};
pub use food::{Food, Rainbow};
pub use intent::{Horizontal, Intent};
pub use level::{FOOD_SYMBOL, Level, LevelError, Pit, Tile};
pub use orchard::Orchard;
pub use progress::{DAYS_PER_WORLD, Progress, RAINBOW_WORLD, SaveError};
pub use settings::Settings;
pub use simulation::Simulation;
pub use tally::Tally;
pub use tuning::Tuning;

#[cfg(test)]
mod architecture_tests {
    /// Dipendenze ammesse nel core: solo librerie pure (ADR 0002, ADR 0006).
    const ALLOWED_DEPENDENCIES: &[&str] = &["glam"];

    #[test]
    fn given_the_core_manifest_when_reading_its_dependencies_then_only_allowed_ones_are_present() {
        let manifest: toml::Table = include_str!("../Cargo.toml")
            .parse()
            .expect("Cargo.toml del core valido");

        let dependencies: Vec<&str> = manifest
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .map_or_default(|table| table.keys().map(String::as_str).collect());

        let forbidden: Vec<&str> = dependencies
            .into_iter()
            .filter(|name| !ALLOWED_DEPENDENCIES.contains(name))
            .collect();
        assert!(
            forbidden.is_empty(),
            "dipendenze non ammesse nel core: {forbidden:?}"
        );
    }
}
