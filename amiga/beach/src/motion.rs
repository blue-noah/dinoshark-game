//! Il movimento tra un passo del gioco e l'altro (ADR 0068).
//!
//! Il gioco fa 60 passi al secondo e lo schermo 50 quadri: un quadro su cinque ne vede due insieme, e
//! mostrando le posizioni come sono tutto avanzerebbe a strappi. Qui ci si ricorda dov'erano tutti prima
//! dell'ultimo passo, e si mostra il punto a cui sarebbero nel momento esatto del quadro.

use alloc::vec::Vec;

use dinoshark_core::{Fixed, FixedVec2, Simulation};

/// Quante parti di un passo si distinguono: ogni quadro dura un passo e un quinto.
pub const PARTS: i32 = 5;
/// Chi in un passo fa più di mezza casella non si è mosso: è stato rimesso altrove, e non lo si vede
/// per strada.
const LEAP: Fixed = Fixed::HALF;

/// Dov'erano il dinoshark e gli animaletti prima dell'ultimo passo.
#[derive(Debug, Clone, Default)]
pub struct Motion {
    dinoshark: FixedVec2,
    critters: Vec<FixedVec2>,
}

impl Motion {
    /// Il movimento di un livello con `critters` animaletti: la memoria si prende una volta sola.
    #[must_use]
    pub fn new(critters: usize) -> Self {
        Self {
            dinoshark: FixedVec2::ZERO,
            critters: Vec::with_capacity(critters),
        }
    }

    /// Ricorda dove sono tutti adesso, prima di un passo o quando il gioco è fermo.
    pub fn remember(&mut self, simulation: &Simulation) {
        self.dinoshark = simulation.dinoshark().position;
        self.critters.clear();
        let places = simulation.critters().iter().map(|critter| critter.position);
        self.critters.extend(places);
    }

    /// Dov'è il dinoshark `part` quinti di passo dopo il passo ricordato.
    #[must_use]
    pub fn dinoshark(&self, simulation: &Simulation, part: i32) -> FixedVec2 {
        between(self.dinoshark, simulation.dinoshark().position, part)
    }

    /// Dov'è l'animaletto numero `index`, che adesso è in `now`.
    #[must_use]
    pub fn critter(&self, index: usize, now: FixedVec2, part: i32) -> FixedVec2 {
        let before = self.critters.get(index).copied().unwrap_or(now);
        between(before, now, part)
    }
}

/// Il punto a `part` quinti della strada tra `before` e `now`.
fn between(before: FixedVec2, now: FixedVec2, part: i32) -> FixedVec2 {
    let way = now - before;
    if way.x.abs() > LEAP || way.y.abs() > LEAP {
        return now;
    }
    let along = |way: Fixed| Fixed::from_raw(way.raw() * part / PARTS);
    before + FixedVec2::new(along(way.x), along(way.y))
}

#[cfg(test)]
mod tests;
