//! Quello che resta da una partita all'altra: le giornate, i conti e le scelte.

use dinoshark_core::{Settings, Tally};

use super::disk::Disk;
use super::paula::Paula;
use crate::options::Choices;
use crate::save::Saved;

pub struct Records {
    disk: Option<Disk>,
    /// Le giornate finite: dicono dove si gioca la prossima (ADR 0096).
    pub days: u32,
    pub total: Tally,
    pub settings: Settings,
    /// Gli abbellimenti scelti nelle impostazioni (ADR 0074).
    pub choices: Choices,
    /// Il suono o gli abbellimenti sono cambiati dopo l'ultimo salvataggio.
    changed: bool,
}

impl Records {
    /// Legge il salvataggio, se c'è.
    pub fn load(disk: Option<Disk>) -> Self {
        let saved = disk.as_ref().and_then(Disk::load).unwrap_or_default();
        Self {
            disk,
            days: saved.days,
            total: saved.total,
            settings: saved.settings,
            choices: saved.choices,
            changed: false,
        }
    }

    pub fn has_disk(&self) -> bool {
        self.disk.is_some()
    }

    /// Spegne o riaccende il suono.
    pub fn toggle_sound(&mut self, paula: Option<&mut Paula>) {
        self.settings.muted = !self.settings.muted;
        self.changed = true;
        if let Some(paula) = paula {
            paula.band.toggle();
        }
    }

    /// Cambia gli abbellimenti.
    pub fn choose(&mut self, choices: Choices) {
        self.changed |= choices != self.choices;
        self.choices = choices;
    }

    /// Scrive tutto su disco, con gli altri processi accesi; `false` se non ci riesce.
    pub fn save(&mut self) -> bool {
        self.changed = false;
        let saved = Saved {
            days: self.days,
            total: self.total,
            settings: self.settings,
            choices: self.choices,
        };
        self.disk.as_ref().is_some_and(|disk| disk.save(&saved))
    }

    /// All'uscita: salva solo se una scelta è cambiata, perché i conti sono già sul disco.
    pub fn finish(&mut self) {
        if self.changed {
            self.save();
        }
    }
}
