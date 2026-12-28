//! La partita di riferimento del core di Dinoshark, giocata anche su un Amiga (ADR 0026).
//!
//! Il core gira così com'è, con i suoi `f32`: sul 68020 e sul 68030 senza FPU ogni operazione passa
//! dalle funzioni in software di `compiler_builtins`. La sonda risponde a due domande:
//!
//! - **Uguale?** L'impronta della partita deve essere la stessa del Mac. Somme, prodotti e quozienti
//!   in virgola mobile sono arrotondati allo stesso modo ovunque, quindi deve coincidere al bit.
//! - **Quanto veloce?** I passi della simulazione che l'Amiga fa in un secondo. Il gioco ne chiede 60.
//!
//! Sul Mac, `cargo test` gioca la stessa partita e controlla l'impronta attesa. Sull'Amiga il
//! risultato esce dal codice di uscita (0 se l'impronta coincide, 10 se no, 20 se il livello non si
//! legge) e, negli emulatori con la trappola uaelib come Copperline, in righe sulla console.

#![cfg_attr(target_arch = "m68k", no_std)]

extern crate alloc;

use alloc::vec::Vec;

use dinoshark_core::{Event, Horizontal, Intent, Level, Simulation, Tuning};

/// Il livello della partita: il primo della spiaggia.
pub const LEVEL: &str = include_str!("../../../assets/levels/spiaggia-1.txt");
/// I passi della partita: 20 secondi di gioco a 60 passi al secondo.
pub const TICKS: u32 = 1_200;
/// Il seme dei tasti premuti a caso.
pub const SEED: u32 = 11;
/// Ogni quanti passi il giocatore finto cambia tasti.
pub const HOLD_TICKS: u32 = 12;
/// L'impronta della partita giocata dal core sul Mac: l'Amiga deve ritrovarla.
pub const EXPECTED: u32 = 0x0A3D_6497;

/// FNV-1a a 32 bit: lo stesso numero su ogni macchina, perché ogni valore entra come byte in
/// little-endian, qualunque sia l'ordine dei byte del processore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint(u32);

impl Fingerprint {
    const OFFSET: u32 = 0x811C_9DC5;
    const PRIME: u32 = 0x0100_0193;

    /// Un'impronta vuota.
    #[must_use]
    pub const fn new() -> Self {
        Self(Self::OFFSET)
    }

    /// Aggiunge un numero all'impronta.
    pub fn mix(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u32::from(byte)).wrapping_mul(Self::PRIME);
        }
    }

    /// Aggiunge un `f32` bit per bit: due partite uguali hanno gli stessi bit, non solo valori vicini.
    pub fn mix_f32(&mut self, value: f32) {
        self.mix(value.to_bits());
    }

    /// Il valore dell'impronta.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

impl Default for Fingerprint {
    fn default() -> Self {
        Self::new()
    }
}

/// Xorshift a 32 bit: il caso della partita, sempre uguale a partire dallo stesso seme.
#[derive(Debug, Clone, Copy)]
pub struct Xorshift(u32);

impl Xorshift {
    /// Un generatore dal seme dato, che non deve essere zero.
    #[must_use]
    pub const fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// Il prossimo numero.
    pub fn draw(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// I tasti del giocatore finto: più spesso a destra, così la partita attraversa il livello.
    pub fn intent(&mut self) -> Intent {
        let roll = self.draw();
        let horizontal = match roll % 8 {
            0 => Horizontal::Left,
            1 | 2 => Horizontal::Still,
            _ => Horizontal::Right,
        };
        Intent::new(horizontal, (roll >> 8) % 3 == 0)
    }
}

/// Un evento come numeri per l'impronta: il suo tipo e ciò che porta con sé.
fn event_code(event: Event) -> [u32; 3] {
    match event {
        Event::Jumped => [1, 0, 0],
        Event::Landed => [2, 0, 0],
        Event::FellInPit => [3, 0, 0],
        Event::ReachedBed => [4, 0, 0],
        Event::Ate(food) => [5, food as u32, 0],
        Event::Bumped(tile) => [6, tile.x.cast_unsigned(), tile.y.cast_unsigned()],
        Event::Purified(index) => [7, as_u32(index), 0],
        Event::Bounced => [8, 0, 0],
        Event::Pushed => [9, 0, 0],
    }
}

/// Un indice come numero a 32 bit: sull'Amiga `usize` è già di 32 bit, sul Mac è di 64.
#[allow(clippy::cast_possible_truncation)]
const fn as_u32(index: usize) -> u32 {
    index as u32
}

/// Com'è finita una partita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// L'impronta di tutta la partita, passo per passo.
    pub fingerprint: u32,
    /// Gli eventi accaduti.
    pub events: u32,
}

/// Gioca `ticks` passi sul livello dato, con i tasti del giocatore finto.
///
/// # Errors
///
/// Il livello non si legge.
pub fn play(level: &str, ticks: u32) -> Result<Outcome, dinoshark_core::LevelError> {
    let mut simulation = Simulation::new(Level::from_ascii(level)?, Tuning::default());
    let mut player = Xorshift::new(SEED);
    let mut intent = player.intent();
    let mut fingerprint = Fingerprint::new();
    let mut events = 0;
    for tick in 0..ticks {
        if tick % HOLD_TICKS == 0 {
            intent = player.intent();
        }
        let happened: Vec<Event> = simulation.step(intent);
        for event in happened {
            events += 1;
            for value in event_code(event) {
                fingerprint.mix(value);
            }
        }
        let dinoshark = simulation.dinoshark();
        for value in [dinoshark.position, dinoshark.velocity] {
            fingerprint.mix_f32(value.x);
            fingerprint.mix_f32(value.y);
        }
        fingerprint.mix(u32::from(dinoshark.grounded));
        for critter in simulation.critters() {
            fingerprint.mix_f32(critter.position.x);
            fingerprint.mix_f32(critter.position.y);
        }
    }
    Ok(Outcome {
        fingerprint: fingerprint.value(),
        events,
    })
}

#[cfg(target_arch = "m68k")]
mod amiga;

#[cfg(test)]
mod tests;
