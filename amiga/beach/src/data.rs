//! Il file dei dati, accanto al programma: i disegni che si leggono dal disco quando servono (ADR 0066).
//!
//! Sull'A1200 di serie anche il programma sta in Chip: quello che ci sta dentro toglie memoria per
//! tutta la partita. Qui si dice solo dove sta ogni sezione del file: le letture sono in `amiga.rs`.
//! Ogni sezione comincia a un multiplo di [`BLOCK`], un blocco del dischetto: così il sistema la legge
//! direttamente al suo posto, senza passare dai suoi buffer.

use dinoshark_core::{Food, Species};

use crate::place::Place;
use crate::{backdrop, gallery, pantry, title};

/// I byte di un blocco del disco.
pub const BLOCK: usize = 512;
/// Il file, nella cartella del programma.
pub const FILE: &[u8] = b"PROGDIR:dinoshark.dat\0";

/// Una sezione del file: da che byte comincia e quanti sono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    pub at: usize,
    pub bytes: usize,
}

impl Section {
    /// La sezione lunga `bytes` che viene dopo questa.
    const fn then(self, bytes: usize) -> Self {
        Self {
            at: (self.at + self.bytes).next_multiple_of(BLOCK),
            bytes,
        }
    }

    /// Il pezzo numero `index` di questa sezione, se è divisa in pezzi da `bytes`.
    const fn piece(self, index: usize, bytes: usize) -> Self {
        Self {
            at: self.at + index * bytes,
            bytes,
        }
    }
}

/// La firma, in cima: se non è [`signature`] il file è di un'altra versione del gioco.
pub const HEADER: Section = Section { at: 0, bytes: 8 };
/// La schermata iniziale: l'immagine, i ritagli che la cambiano e i passi delle lettere.
pub const PICTURE: Section = HEADER.then(title::BYTES);
pub const PATCHES: Section = PICTURE.then(title::PATCH_BYTES);
pub const LETTERS: Section = PATCHES.then(title::STEPS_BYTES);
const CRITTERS: Section = LETTERS.then(Species::ALL.len() * gallery::SPECIES_BYTES);
/// Gli sfondi, posto per posto: ognuno comincia all'inizio di un blocco.
const BACKGROUNDS: Section = CRITTERS.then(Place::ALL.len() * backdrop::SOURCE_BYTES);
const _: () = assert!(backdrop::SOURCE_BYTES.is_multiple_of(BLOCK));
/// Il primo quadro di ogni cibo, e poi tutti gli altri, cibo per cibo.
pub const FOODS: Section = BACKGROUNDS.then(pantry::STILL_BYTES);
const MOVING: Section = FOODS.then(pantry::MOVING_BYTES);
/// La fine del file.
#[cfg(not(target_arch = "m68k"))]
const END: usize = MOVING.then(0).at;

/// Gli animaletti di una specie, normali e demoniaci.
#[must_use]
pub fn critters(species: Species) -> Section {
    let index = Species::ALL.iter().position(|other| *other == species);
    CRITTERS.piece(index.unwrap_or(0), gallery::SPECIES_BYTES)
}

/// Lo sfondo di un posto.
#[must_use]
pub fn background(place: Place) -> Section {
    BACKGROUNDS.piece(place.index(), backdrop::SOURCE_BYTES)
}

/// I quadri di un cibo dopo il primo.
#[must_use]
pub fn moving(food: Food) -> Section {
    MOVING.piece(food.index(), pantry::FOOD_BYTES)
}

/// I primi byte del file: il nome del formato e un numero che cambia se cambia la mappa.
#[must_use]
pub fn signature() -> [u8; HEADER.bytes] {
    let places = [
        PICTURE,
        PATCHES,
        LETTERS,
        CRITTERS,
        BACKGROUNDS,
        FOODS,
        MOVING,
    ];
    let mut sum = 0x811C_9DC5_u32;
    for place in places {
        for value in [place.at, place.bytes] {
            sum = (sum ^ u32::try_from(value).unwrap_or(0)).wrapping_mul(0x0100_0193);
        }
    }
    let [a, b, c, d] = sum.to_be_bytes();
    [b'D', b'I', b'N', b'O', a, b, c, d]
}

/// Tutto il file, fatto sul computer con cui si compila.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn pack() -> Vec<u8> {
    let mut file = vec![0; END];
    let mut put = |section: Section, bytes: &[u8]| {
        file[section.at..section.at + section.bytes].copy_from_slice(bytes);
    };
    put(HEADER, &signature());
    put(PICTURE, &title::source::PICTURE[..title::BYTES]);
    put(PATCHES, &title::source::PICTURE[title::BYTES..]);
    put(LETTERS, title::source::STEPS);
    for species in Species::ALL {
        let words = gallery::critters(species);
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_be_bytes()).collect();
        put(critters(species), &bytes);
    }
    for place in Place::ALL {
        put(background(place), backdrop::source(place));
    }
    let (still, moving) = pantry::source();
    let bytes = |words: &[u32]| -> Vec<u8> { words.iter().flat_map(|w| w.to_be_bytes()).collect() };
    put(FOODS, &bytes(&still));
    put(MOVING, &bytes(&moving));
    file
}

#[cfg(test)]
mod tests;
