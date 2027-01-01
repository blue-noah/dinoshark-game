//! La partita di riferimento del core di Dinoshark, giocata anche su un Amiga (ADR 0026).
//!
//! Il core fa i conti a virgola fissa (ADR 0027): solo interi, che il 68020 sa fare da sé. La sonda
//! risponde a due domande:
//!
//! - **Uguale?** L'impronta della partita deve essere la stessa del Mac. I conti fra interi danno lo
//!   stesso risultato ovunque, quindi deve coincidere al bit.
//! - **Quanto veloce?** I passi della simulazione che l'Amiga fa in un secondo. Il gioco ne chiede 60.
//!
//! Sul Mac, `cargo test` gioca la stessa partita e controlla l'impronta attesa. Sull'Amiga il
//! risultato esce dal codice di uscita (0 se l'impronta coincide, 10 se no, 20 se il livello non si
//! legge) e, negli emulatori con la trappola uaelib come Copperline, in righe sulla console.

#![cfg_attr(target_arch = "m68k", no_std)]

extern crate alloc;

mod reference;
pub use reference::*;

#[cfg(target_arch = "m68k")]
mod amiga;

#[cfg(test)]
mod tests;
