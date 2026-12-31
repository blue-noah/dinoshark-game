//! Quali animaletti vanno in quali sprite.
//!
//! Ogni animaletto è una coppia di sprite agganciati, con i 15 colori che tutti gli sprite
//! condividono (ADR 0041). Il dinoshark ha la prima coppia; si vedono insieme fino a tre
//! animaletti, di qualunque tipo.

use dinoshark_core::Species;

use crate::art::CRITTER_FRAMES;

/// Un tipo di animaletto: la specie e se è demoniaco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub species: Species,
    pub demonic: bool,
}

/// Un animaletto da mostrare: il suo tipo, il quadro della sua animazione, l'angolo in alto a
/// sinistra sullo schermo, `x` in quarti di punto, e il verso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub kind: Kind,
    pub frame: usize,
    pub x: i32,
    pub y: i32,
    pub facing_right: bool,
}

impl Shown {
    /// Se mostra lo stesso disegno di `other`: stesso tipo, stesso quadro e stesso verso.
    fn same_drawing(&self, other: &Self) -> bool {
        (self.kind, self.frame, self.facing_right) == (other.kind, other.frame, other.facing_right)
    }
}

/// Le coppie libere per gli animaletti, con il loro sprite pari, e quante sono: il dinoshark ha la
/// coppia 0 e 1.
pub const SPRITES: [usize; SLOTS] = [2, 4, 6];
pub const SLOTS: usize = 3;

/// Mette gli animaletti `critters` negli sprite liberi, nell'ordine in cui arrivano. Se sono troppi si
/// vedono i più vicini al punto `near`, dov'è il dinoshark: chi sta uscendo di lato non toglie il posto a
/// chi gli sta accanto.
///
/// Di ogni quadro c'è una copia sola in Chip, con la sua posizione dentro (vedi [`crate::bank`]): se
/// due animaletti uguali ne vogliono lo stesso, il secondo prende il primo libero dopo.
#[must_use]
pub fn cast(critters: impl IntoIterator<Item = Shown>, near: i32) -> [Option<Shown>; SLOTS] {
    let far = |critter: &Shown| (critter.x - near).abs();
    let mut chosen = [None; SLOTS];
    for critter in critters {
        if let Some(free) = chosen.iter_mut().find(|slot| slot.is_none()) {
            *free = Some(critter);
            continue;
        }
        let farthest = (0..SLOTS).max_by_key(|slot| chosen[*slot].as_ref().map(far));
        if let Some(out) =
            farthest.filter(|slot| chosen[*slot].as_ref().map(far) > Some(far(&critter)))
        {
            chosen[out..].rotate_left(1);
            chosen[SLOTS - 1] = Some(critter);
        }
    }
    let mut slots: [Option<Shown>; SLOTS] = [None; SLOTS];
    for (index, mut critter) in chosen.into_iter().flatten().enumerate() {
        while slots[..index]
            .iter()
            .flatten()
            .any(|other| critter.same_drawing(other))
        {
            critter.frame = (critter.frame + 1) % CRITTER_FRAMES;
        }
        slots[index] = Some(critter);
    }
    slots
}

#[cfg(test)]
mod tests;
