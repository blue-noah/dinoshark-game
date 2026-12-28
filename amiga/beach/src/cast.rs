//! Quali animaletti vanno in quali sprite.
//!
//! Gli animaletti hanno cinque sprite, a tre colori, ognuno con i suoi: a ogni quadro il copper dà
//! a ogni sprite i colori del suo animaletto. Si vedono insieme fino a cinque animaletti, di
//! qualunque tipo.

use dinoshark_core::Species;

/// Un tipo di animaletto: la specie e se è demoniaco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub species: Species,
    pub demonic: bool,
}

/// Un animaletto da mostrare: il suo tipo, l'angolo in alto a sinistra sullo schermo e il verso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    pub facing_right: bool,
}

/// Gli sprite liberi per gli animaletti, e quanti sono.
///
/// Il dinoshark usa la coppia agganciata 0 e 1, con i colori del banco degli sprite dispari. Gli
/// sprite pari prendono i colori da un altro banco: così il 2, il 4 e il 6 hanno ognuno i suoi tre
/// colori, come il 5 e il 7. Il 3 resta spento, perché i suoi colori sono quelli del dinoshark.
pub const SPRITES: [usize; SLOTS] = [2, 4, 5, 6, 7];
pub const SLOTS: usize = 5;

/// Mette gli animaletti `critters` negli sprite liberi, nell'ordine in cui arrivano; quelli in più
/// non si vedono.
#[must_use]
pub fn cast(critters: impl IntoIterator<Item = Shown>) -> [Option<Shown>; SLOTS] {
    let mut slots = [None; SLOTS];
    for (slot, critter) in slots.iter_mut().zip(critters) {
        *slot = Some(critter);
    }
    slots
}

#[cfg(test)]
mod tests;
