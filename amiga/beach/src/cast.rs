//! Quali animaletti vanno in quali sprite.
//!
//! Ogni animaletto è una coppia di sprite agganciati, con i 15 colori che tutti gli sprite
//! condividono (ADR 0041). Il dinoshark ha la prima coppia; si vedono insieme fino a tre
//! animaletti, di qualunque tipo.

use dinoshark_core::Species;

/// Un tipo di animaletto: la specie e se è demoniaco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub species: Species,
    pub demonic: bool,
}

/// Un animaletto da mostrare: il suo tipo, il quadro della sua animazione, l'angolo in alto a
/// sinistra sullo schermo e il verso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub kind: Kind,
    pub frame: usize,
    pub x: i32,
    pub y: i32,
    pub facing_right: bool,
}

/// Le coppie libere per gli animaletti, con il loro sprite pari, e quante sono: il dinoshark ha la
/// coppia 0 e 1.
pub const SPRITES: [usize; SLOTS] = [2, 4, 6];
pub const SLOTS: usize = 3;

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
