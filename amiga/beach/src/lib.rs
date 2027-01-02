//! La prima immagine di Dinoshark sull'Amiga 1200 AGA (ADR 0028).
//!
//! Il primo livello della spiaggia in bassa risoluzione PAL, 320 × 256 punti:
//!
//! - **il cielo** è una sfumatura del copper, che cambia il colore di fondo riga per riga;
//! - **lo sfondo** è il secondo playfield: la spiaggia del gioco a fasce, che il copper fa
//!   scorrere ognuna alla sua velocità e con i suoi colori (ADR 0033, 0034);
//! - **la luce** va dal mattino alla notte con la strada verso il letto, e tinge cielo, sfondo,
//!   livello e sprite come nel gioco (ADR 0034);
//! - **il livello** è il primo playfield, disegnato una volta sola in quattro bitplane larghi
//!   quanto tutto il livello, e scorre spostando i puntatori dei bitplane e il ritardo fine di
//!   `BPLCON1`;
//! - **il dinoshark e gli animaletti** sono sprite hardware, con i disegni di `amiga/art`
//!   (ADR 0029), mossi dal core vero (`dinoshark_core`): li comanda il joystick nella porta 2
//!   (ADR 0031) o, finché nessuno lo tocca, un pilota automatico;
//! - **il riepilogo della sera** è un secondo schermo di quattro bitplane al posto del livello, con i
//!   conti che restano su disco (ADR 0057).
//!
//! Tutto ciò che si può calcolare senza l'Amiga sta qui e si prova sul Mac con `cargo test`.
//! L'hardware, cioè la memoria Chip, i registri e le chiamate al sistema, è in `amiga.rs`.

#![cfg_attr(target_arch = "m68k", no_std)]

extern crate alloc;

pub mod art;
pub mod backdrop;
pub mod bank;
pub mod bed;
pub mod cast;
pub mod copper;
pub mod data;
pub mod effects;
pub mod gait;
pub mod gallery;
pub mod glitter;
pub mod heaven;
pub mod ink;
pub mod joystick;
pub mod light;
pub mod lz;
pub mod machine;
pub mod motion;
pub mod options;
pub mod pantry;
pub mod pilot;
pub mod place;
pub mod planes;
pub mod pool;
pub mod save;
pub mod scoreboard;
pub mod sound;
pub mod sprite;
pub mod title;
pub mod view;

#[cfg(target_arch = "m68k")]
mod amiga;

/// Il livello della prima giornata: il primo della spiaggia.
pub const LEVEL: &str = place::Place::Beach.levels()[0];

/// Larghezza e altezza dello schermo, in punti: la bassa risoluzione PAL.
pub const SCREEN_WIDTH: i32 = 320;
pub const SCREEN_HEIGHT: i32 = 256;
/// Il lato di una casella, in punti: 32, con 8 caselle in altezza; nel salto lo schermo sale
/// (ADR 0039).
pub const TILE: i32 = 32;
