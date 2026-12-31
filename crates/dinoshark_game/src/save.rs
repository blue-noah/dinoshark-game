//! Il salvataggio dei progressi (ADR 0020): ogni volta che la progressione cambia, a fine giornata o
//! scegliendo un mondo sulla mappa, si scrive, con i conti dei cibi e degli animaletti (ADR 0055) e la scelta del suono (ADR 0062), dove resta tra una partita e l'altra; all'avvio si
//! rilegge. Sul web nel `localStorage` del browser, sul desktop in un file nella cartella dei dati.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use bevy::prelude::*;
use dinoshark_core::{Progress, Settings, Tally};

use crate::day::{Journey, Totals};
use crate::place::Place;
use crate::sound_switch::Preferences;

/// Dove si salva la progressione.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub enum SaveSlot {
    /// Da nessuna parte: nei test e negli esempi, perché non tocchino il salvataggio vero.
    #[default]
    Nowhere,
    /// Un file sul disco.
    File(PathBuf),
    /// Il `localStorage` del browser.
    #[cfg(target_arch = "wasm32")]
    Browser,
}

impl SaveSlot {
    /// Dove si salva su questo dispositivo: il browser sul web, la cartella dei dati sul desktop.
    #[must_use]
    pub fn for_this_device() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self::Browser
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            data_dir(std::env::consts::OS, |name| std::env::var_os(name))
                .map_or(Self::Nowhere, |dir| Self::File(save_file(&dir)))
        }
    }

    /// Il testo salvato, se c'è.
    #[must_use]
    pub fn read(&self) -> Option<String> {
        match self {
            Self::Nowhere => None,
            Self::File(path) => fs::read_to_string(path).ok(),
            #[cfg(target_arch = "wasm32")]
            Self::Browser => web::read(),
        }
    }

    /// Salva il testo al posto di quello di prima.
    ///
    /// # Errors
    ///
    /// L'errore del disco o del browser se non si riesce a scrivere.
    pub fn write(&self, text: &str) -> io::Result<()> {
        match self {
            Self::Nowhere => Ok(()),
            Self::File(path) => write_file(path, text),
            #[cfg(target_arch = "wasm32")]
            Self::Browser => web::write(text),
        }
    }
}

/// La cartella dei dati dell'utente sul sistema `os`, dalle variabili d'ambiente lette da `var`.
#[must_use]
pub fn data_dir(os: &str, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let path = |name: &str| {
        var(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    match os {
        "windows" => path("APPDATA"),
        "macos" => path("HOME").map(|home| home.join("Library/Application Support")),
        _ => path("XDG_DATA_HOME").or_else(|| path("HOME").map(|home| home.join(".local/share"))),
    }
}

/// Il file del salvataggio dentro la cartella dei dati.
#[must_use]
pub fn save_file(data_dir: &Path) -> PathBuf {
    data_dir.join("Dinoshark").join("progress.txt")
}

/// Scrive un file accanto e poi lo rinomina: se il gioco si chiude a metà, il salvataggio di prima
/// resta intero.
fn write_file(path: &Path, text: &str) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(Path::new("")))?;
    let fresh = path.with_extension("tmp");
    fs::write(&fresh, text)?;
    fs::rename(&fresh, path)
}

/// Rilegge la progressione all'avvio e la salva quando cambia.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SaveSlot>()
            .init_resource::<Preferences>()
            .add_systems(PreStartup, load_progress)
            .add_systems(
                Last,
                save_progress
                    .run_if(resource_changed::<Journey>.or_else(resource_changed::<Preferences>)),
            );
    }
}

/// Riprende da dove si era arrivati, nel posto della giornata a cui si era arrivati.
fn load_progress(
    slot: Res<SaveSlot>,
    mut journey: ResMut<Journey>,
    mut totals: ResMut<Totals>,
    mut place: ResMut<Place>,
    mut preferences: ResMut<Preferences>,
) {
    let Some(text) = slot.read() else {
        return;
    };
    totals.0 = Tally::from_text(&text);
    preferences.0 = Settings::from_text(&text);
    match Progress::from_text(&text) {
        Ok(progress) => {
            journey.0 = progress;
            *place = Place::of_day(progress.days_completed());
        }
        Err(error) => warn!("salvataggio non valido, si riparte da capo: {error}"),
    }
}

fn save_progress(
    slot: Res<SaveSlot>,
    journey: Res<Journey>,
    totals: Res<Totals>,
    preferences: Res<Preferences>,
) {
    // I conti cambiano solo a fine giornata, insieme alla progressione.
    let text = journey.0.to_text() + &totals.0.to_text() + &preferences.0.to_text();
    if let Err(error) = slot.write(&text) {
        warn!("non riesco a salvare i progressi: {error}");
    }
}

/// Il `localStorage` del browser, sotto una chiave sola.
#[cfg(target_arch = "wasm32")]
mod web {
    use std::io;

    const KEY: &str = "dinoshark-progress";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub(super) fn read() -> Option<String> {
        storage()?.get_item(KEY).ok()?
    }

    pub(super) fn write(text: &str) -> io::Result<()> {
        storage()
            .ok_or_else(|| io::Error::other("localStorage non disponibile"))?
            .set_item(KEY, text)
            .map_err(|_| io::Error::other("localStorage pieno o bloccato"))
    }
}

#[cfg(test)]
mod tests;
