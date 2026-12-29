//! Ciò che serve a ogni programma di Dinoshark sull'Amiga (ADR 0026).
//!
//! Niente libnix e niente librerie del compilatore C: la memoria è un'arena nella sezione BSS, il
//! panico scrive una riga e si ferma, le righe escono dalla porta di debug degli emulatori e il
//! tempo si legge dal contatore TOD del CIA-A. Su un'altra macchina il crate è vuoto.

#![no_std]

#[cfg(target_arch = "m68k")]
mod amiga;

#[cfg(target_arch = "m68k")]
pub use amiga::{arena_used, frames, print};
