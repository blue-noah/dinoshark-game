//! Il file dei dati, accanto al programma: i disegni che si leggono dal disco quando servono (ADR 0066).
//!
//! Sull'A1200 di serie anche il programma sta in Chip: quello che ci sta dentro toglie memoria per
//! tutta la partita. Qui si dice solo com'è fatto il file: le letture sono in `amiga/loader.rs`.
//! In cima c'è un indice; ogni sezione è compressa da sola (ADR 0098), così si legge solo quella che serve.
//! Ogni sezione comincia a un multiplo di [`BLOCK`], un blocco del dischetto: così il sistema la legge
//! direttamente al suo posto, senza passare dai suoi buffer.

use dinoshark_core::{Food, Species};

#[cfg(not(target_arch = "m68k"))]
use crate::lz;
use crate::place::Place;
use crate::{backdrop, gallery, pantry, title};

/// I byte di un blocco del disco.
pub const BLOCK: usize = 512;
/// Si legge sempre un numero di byte multiplo di questo, a un indirizzo multiplo di questo: se no il sistema
/// passa dai suoi buffer.
pub const ALIGN: usize = 4;
/// Il file, nella cartella del programma.
pub const FILE: &[u8] = b"PROGDIR:dinoshark.dat\0";

/// Una sezione del file: che numero ha e quanti byte sono, una volta scompattati.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    index: usize,
    pub bytes: usize,
}

impl Section {
    /// La sezione di `bytes` byte che viene dopo `count` come questa.
    const fn then(self, count: usize, bytes: usize) -> Self {
        Self {
            index: self.index + count,
            bytes,
        }
    }

    /// La sezione numero `index` di quelle uguali che cominciano da questa.
    const fn nth(self, index: usize) -> Self {
        self.then(index, self.bytes)
    }
}

/// La schermata iniziale: l'immagine, i ritagli che la cambiano e i passi delle lettere.
pub const PICTURE: Section = Section {
    index: 0,
    bytes: title::BYTES,
};
pub const PATCHES: Section = PICTURE.then(1, title::PATCH_BYTES);
pub const LETTERS: Section = PATCHES.then(1, title::STEPS_BYTES);
/// Gli animaletti, una sezione per specie; gli sfondi, una per posto.
const CRITTERS: Section = LETTERS.then(1, gallery::SPECIES_BYTES);
const BACKGROUNDS: Section = CRITTERS.then(Species::ALL.len(), backdrop::SOURCE_BYTES);
/// Il primo quadro di ogni cibo, e poi tutti gli altri, una sezione per cibo.
pub const FOODS: Section = BACKGROUNDS.then(Place::ALL.len(), pantry::STILL_BYTES);
const MOVING: Section = FOODS.then(1, pantry::FOOD_BYTES);
/// Quante sono.
const SECTIONS: usize = MOVING.then(Food::ALL.len(), 0).index;

/// La firma, in cima: se non è [`signature`] il file è di un'altra versione del gioco.
const SIGNATURE_BYTES: usize = 8;
/// Dopo la firma, per ogni sezione, il byte in cui comincia e quanti ne occupa compressa.
const PLACE_BYTES: usize = 8;
/// L'inizio del file: la firma e l'indice. Non è compresso.
pub const HEADER_BYTES: usize = SIGNATURE_BYTES + SECTIONS * PLACE_BYTES;

/// Dove sta una sezione nel file, e quanto è lunga compressa (vedi [`crate::lz`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored {
    pub at: usize,
    pub packed: usize,
}

/// Legge in `header`, l'inizio del file, dove sta `section`.
#[must_use]
pub fn stored(header: &[u8], section: Section) -> Option<Stored> {
    let start = SIGNATURE_BYTES + section.index * PLACE_BYTES;
    let number = |at: usize| {
        let bytes = header.get(at..)?.first_chunk::<4>()?;
        usize::try_from(u32::from_be_bytes(*bytes)).ok()
    };
    let (at, packed) = (number(start)?, number(start + 4)?);
    (packed <= section.bytes).then_some(Stored { at, packed })
}

/// Gli animaletti di una specie, normali e demoniaci.
#[must_use]
pub fn critters(species: Species) -> Section {
    let index = Species::ALL.iter().position(|other| *other == species);
    CRITTERS.nth(index.unwrap_or(0))
}

/// Lo sfondo di un posto.
#[must_use]
pub fn background(place: Place) -> Section {
    BACKGROUNDS.nth(place.index())
}

/// I quadri di un cibo dopo il primo.
#[must_use]
pub fn moving(food: Food) -> Section {
    MOVING.nth(food.index())
}

/// I primi byte del file: il nome del formato e un numero che cambia se cambiano le sezioni.
#[must_use]
pub fn signature() -> [u8; SIGNATURE_BYTES] {
    /// Il formato del file: compresso.
    const FORMAT: usize = 2;
    let sections = [
        PICTURE,
        PATCHES,
        LETTERS,
        CRITTERS,
        BACKGROUNDS,
        FOODS,
        MOVING,
    ];
    let sizes = sections.iter().flat_map(|it| [it.index, it.bytes]);
    let sum = sizes
        .chain([SECTIONS, FORMAT])
        .fold(0x811C_9DC5_u32, |sum, value| {
            (sum ^ u32::try_from(value).unwrap_or(0)).wrapping_mul(0x0100_0193)
        });
    let [a, b, c, d] = sum.to_be_bytes();
    [b'D', b'I', b'N', b'O', a, b, c, d]
}

/// Tutte le sezioni, in ordine, con i loro byte.
#[cfg(not(target_arch = "m68k"))]
fn sections() -> Vec<(Section, Vec<u8>)> {
    let bytes = |words: &[u32]| -> Vec<u8> { words.iter().flat_map(|w| w.to_be_bytes()).collect() };
    let (still, moving) = pantry::source();
    let mut all = vec![
        (PICTURE, title::source::PICTURE[..title::BYTES].to_vec()),
        (PATCHES, title::source::PICTURE[title::BYTES..].to_vec()),
        (LETTERS, title::source::STEPS.to_vec()),
    ];
    for species in Species::ALL {
        let words = gallery::critters(species);
        let bytes = words.iter().flat_map(|word| word.to_be_bytes()).collect();
        all.push((critters(species), bytes));
    }
    for place in Place::ALL {
        all.push((background(place), backdrop::source(place).to_vec()));
    }
    all.push((FOODS, bytes(&still)));
    let moving = bytes(&moving);
    for (food, bytes) in Food::ALL.into_iter().zip(moving.chunks(pantry::FOOD_BYTES)) {
        all.push((self::moving(food), bytes.to_vec()));
    }
    all
}

/// Tutto il file, fatto sul computer con cui si compila.
#[cfg(not(target_arch = "m68k"))]
#[must_use]
pub fn pack() -> Vec<u8> {
    let mut file = signature().to_vec();
    file.resize(HEADER_BYTES.next_multiple_of(BLOCK), 0);
    for (section, bytes) in sections() {
        let packed = lz::pack(&bytes);
        // I primi byte allineano la lettura: l'ultimo finisce alla fine della memoria della sezione.
        let skip = packed.len().next_multiple_of(ALIGN) - packed.len();
        let start = SIGNATURE_BYTES + section.index * PLACE_BYTES;
        for (index, value) in [file.len(), packed.len()].into_iter().enumerate() {
            let value = u32::try_from(value).unwrap_or(0).to_be_bytes();
            file[start + 4 * index..start + 4 * index + 4].copy_from_slice(&value);
        }
        file.resize(file.len() + skip, 0);
        file.extend(packed);
        file.resize(file.len().next_multiple_of(BLOCK), 0);
    }
    file
}

#[cfg(test)]
mod tests;
