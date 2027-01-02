//! Il salvataggio dei conti e del suono (ADR 0057, ADR 0064): lo stesso testo del gioco, con la stessa
//! prima riga. Il file sta accanto al programma; leggerlo e scriverlo è compito di `amiga.rs`.

use alloc::format;
use alloc::string::String;

use dinoshark_core::{Settings, Tally};

use crate::options::Choices;

const HEADER: &str = "dinoshark 1";
/// Il file, la copia nuova finché non prende il suo posto, e quanto se ne legge al massimo.
pub const FILE: &[u8] = b"PROGDIR:dinoshark.save\0";
pub const NEW_FILE: &[u8] = b"PROGDIR:dinoshark.new\0";
pub const MOST_BYTES: usize = 2048;

/// La riga con le giornate finite, come nel gioco per computer.
const DAYS_ROW: &str = "days";

/// Quello che resta da una partita all'altra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Saved {
    /// Le giornate finite: dicono in che posto si riparte (ADR 0096).
    pub days: u32,
    pub total: Tally,
    pub settings: Settings,
    pub choices: Choices,
}

/// Il testo da scrivere.
#[must_use]
pub fn text(saved: &Saved) -> String {
    let mut text = format!("{HEADER}\n{DAYS_ROW} {}\n", saved.days);
    text.push_str(&saved.total.to_text());
    text.push_str(&saved.settings.to_text());
    text.push_str(&saved.choices.to_text());
    text
}

/// I conti e le scelte in un file; `None` se non è un salvataggio o se è troncato, cioè senza l'ultimo a capo.
/// In quelli di prima le giornate non c'erano: si riparte dalla spiaggia.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Saved> {
    let text = core::str::from_utf8(bytes).ok()?;
    let rest = text.strip_prefix(HEADER)?;
    let days = |line: &str| line.strip_prefix(DAYS_ROW)?.trim().parse().ok();
    (rest.starts_with('\n') && rest.ends_with('\n') && rest.contains("\ncritters ")).then(|| {
        Saved {
            days: rest.lines().find_map(days).unwrap_or(0),
            total: Tally::from_text(rest),
            settings: Settings::from_text(rest),
            choices: Choices::from_text(rest),
        }
    })
}

#[cfg(test)]
mod tests;
