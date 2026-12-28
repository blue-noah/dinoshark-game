//! Quali animaletti vanno in quali sprite.
//!
//! Gli animaletti hanno gli sprite da 4 a 7, a tre colori: due coppie, 4 e 5 poi 6 e 7, e ogni coppia
//! ha i suoi tre colori. A ogni quadro il copper dà a ogni coppia i colori di un tipo di animaletto,
//! una specie demoniaca o tornata normale: così si vedono insieme due tipi, fino a due animaletti
//! ciascuno.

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

/// Una coppia di sprite: il tipo che mostra e gli animaletti nei suoi due sprite.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pair {
    pub kind: Option<Kind>,
    pub shown: [Option<Shown>; 2],
}

/// Mette gli animaletti `critters` nelle due coppie, nell'ordine in cui arrivano: ognuno va nella
/// coppia del suo tipo se c'è posto, altrimenti in una coppia libera; se non c'è, non si vede.
#[must_use]
pub fn cast(critters: impl IntoIterator<Item = Shown>) -> [Pair; 2] {
    let mut pairs = [Pair::default(); 2];
    for critter in critters {
        let has_room = |pair: &Pair| pair.shown.iter().any(Option::is_none);
        let same = pairs
            .iter()
            .position(|pair| pair.kind == Some(critter.kind) && has_room(pair));
        let Some(index) = same.or_else(|| pairs.iter().position(|pair| pair.kind.is_none())) else {
            continue;
        };
        let pair = &mut pairs[index];
        pair.kind = Some(critter.kind);
        if let Some(slot) = pair.shown.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(critter);
        }
    }
    pairs
}

#[cfg(test)]
mod tests;
