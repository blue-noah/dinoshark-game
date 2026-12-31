//! Quello che resta da una partita all'altra: i conti e la scelta del suono.

use dinoshark_core::{Settings, Tally};

use super::disk::Disk;
use super::paula::Paula;

pub struct Records {
    disk: Option<Disk>,
    pub total: Tally,
    pub settings: Settings,
    /// Il suono è cambiato dopo l'ultimo salvataggio.
    changed: bool,
}

impl Records {
    /// Legge il salvataggio, se c'è.
    pub fn load(disk: Option<Disk>) -> Self {
        let (total, settings) = disk.as_ref().and_then(Disk::load).unwrap_or_default();
        Self {
            disk,
            total,
            settings,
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

    /// Scrive tutto su disco, con gli altri processi accesi; `false` se non ci riesce.
    pub fn save(&mut self) -> bool {
        self.changed = false;
        self.disk
            .as_ref()
            .is_some_and(|disk| disk.save(&self.total, self.settings))
    }

    /// All'uscita: salva solo se il suono è cambiato, perché i conti sono già sul disco.
    pub fn finish(&mut self) {
        if self.changed {
            self.save();
        }
    }
}
