//! Il salvataggio dei conti e del suono (ADR 0057, ADR 0064): lo stesso testo del gioco, con la stessa
//! prima riga. Il file sta accanto al programma; leggerlo e scriverlo è compito di `amiga.rs`.

use alloc::string::String;

use dinoshark_core::{Settings, Tally};

use crate::options::Choices;

const HEADER: &str = "dinoshark 1";
/// Il file, la copia nuova finché non prende il suo posto, e quanto se ne legge al massimo.
pub const FILE: &[u8] = b"PROGDIR:dinoshark.save\0";
pub const NEW_FILE: &[u8] = b"PROGDIR:dinoshark.new\0";
pub const MOST_BYTES: usize = 2048;

/// Il testo da scrivere.
#[must_use]
pub fn text(tally: &Tally, settings: Settings, choices: Choices) -> String {
    let mut text = String::from(HEADER);
    text.push('\n');
    text.push_str(&tally.to_text());
    text.push_str(&settings.to_text());
    text.push_str(&choices.to_text());
    text
}

/// I conti e le scelte in un file; `None` se non è un salvataggio o se è troncato, cioè senza l'ultimo a capo.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<(Tally, Settings, Choices)> {
    let text = core::str::from_utf8(bytes).ok()?;
    let rest = text.strip_prefix(HEADER)?;
    (rest.starts_with('\n') && rest.ends_with('\n') && rest.contains("\ncritters ")).then(|| {
        (
            Tally::from_text(rest),
            Settings::from_text(rest),
            Choices::from_text(rest),
        )
    })
}

#[cfg(test)]
mod tests;
