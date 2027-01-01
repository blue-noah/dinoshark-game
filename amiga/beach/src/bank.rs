//! Tutti i quadri degli sprite in memoria Chip, preparati all'avvio (ADR 0041).
//!
//! Sull'A1200 di serie la Chip è lenta: ricopiare a ogni cambio di quadro un animaletto alto 40
//! righe, a 16 parole per riga, porta il lavoro di un quadro oltre lo schermo. Così ogni quadro di
//! ogni disegno sta già in Chip, con le sue parole di controllo, e a ogni quadro dello schermo il
//! copper punta gli sprite sul quadro giusto: si riscrivono solo le parole di controllo.
//!
//! Le parole di controllo dicono dove sta lo sprite, quindi due animaletti non possono mostrare
//! insieme lo stesso quadro: [`crate::cast::cast`] ne dà uno diverso a ciascuno, e di ogni quadro
//! basta una copia. In cima c'è uno sprite vuoto, che spegne quelli senza niente da mostrare; poi le
//! pose del dinoshark; poi solo gli animaletti che vivono nel livello (ADR 0044) e, dove servono, gli
//! effetti (ADR 0065).

use alloc::vec::Vec;
use core::ops::Range;

use dinoshark_core::Species;

use crate::art::{CRITTER_FRAMES, CRITTER_ROWS, CRITTER_WIDTH, Pose};
use crate::cast::Kind;
use crate::effects::Effect;
use crate::gallery::{self, DINOSHARK_WIDTH, Gallery, PIECES, ROWS, mirrored};
use crate::sprite;
use crate::view::FINE;

/// Le parole di un quadro: i due pezzi, uno dopo l'altro, ognuno alto `rows` righe.
const fn entry(rows: usize) -> usize {
    PIECES * sprite::words(rows)
}

/// Dove comincia, in parole, lo sprite vuoto: le sue parole di controllo a zero.
pub const BLANK: usize = 0;
const BLANK_WORDS: usize = 2 * sprite::ROW_WORDS;

/// Le parole delle pose del dinoshark, nei due versi, dopo lo sprite vuoto.
const DINOSHARK_WORDS: usize = Pose::ALL.len() * 2 * entry(ROWS);

/// Dove comincia ogni effetto, contando dal primo, e dove finisce l'ultimo.
const EFFECTS_AT: [usize; Effect::ALL.len() + 1] = {
    let mut places = [0; Effect::ALL.len() + 1];
    let mut index = 0;
    while index < Effect::ALL.len() {
        let effect = Effect::ALL[index];
        places[index + 1] = places[index] + effect.frames() * entry(effect.rows());
        index += 1;
    }
    places
};
/// Dove cominciano gli animaletti.
const CRITTERS_AT: usize = BLANK_WORDS + DINOSHARK_WORDS;

/// Le parole di un quadro di un effetto.
#[must_use]
pub const fn effect_words(effect: Effect) -> usize {
    entry(effect.rows())
}

/// I quadri di tutti gli effetti, in ordine.
fn effects() -> impl Iterator<Item = (Effect, usize)> {
    Effect::ALL
        .into_iter()
        .flat_map(|effect| (0..effect.frames()).map(move |frame| (effect, frame)))
}

/// Le parole di una specie: i suoi quadri, normali e demoniaci, nei due versi.
const SPECIES_WORDS: usize = CRITTER_FRAMES * 2 * 2 * entry(CRITTER_ROWS);

/// Dove comincia, in parole, la posa `pose` del dinoshark nel verso dato: prima il pezzo pari, poi
/// il dispari, lungo [`sprite::words`] di [`ROWS`].
#[must_use]
pub fn dinoshark(pose: Pose, facing_right: bool) -> usize {
    let pose = Pose::ALL
        .iter()
        .position(|other| *other == pose)
        .unwrap_or(0);
    BLANK_WORDS + (2 * pose + usize::from(!facing_right)) * entry(ROWS)
}

/// Com'è fatta la serie di un livello: le specie che ci vivono, in ordine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bank {
    species: Vec<Species>,
    /// Se in fondo ci sono anche gli effetti: la schermata iniziale non ne ha bisogno.
    effects: bool,
}

impl Bank {
    /// La serie per le specie `living`, anche ripetute.
    #[must_use]
    pub fn new(living: impl IntoIterator<Item = Species>) -> Self {
        let mut species = Vec::new();
        for one in living {
            if !species.contains(&one) {
                species.push(one);
            }
        }
        Self {
            species,
            effects: false,
        }
    }

    /// La stessa serie, con in fondo gli effetti.
    #[must_use]
    pub fn with_effects(self) -> Self {
        Self {
            effects: true,
            ..self
        }
    }

    /// Dove cominciano gli effetti.
    fn effects_at(&self) -> usize {
        CRITTERS_AT + self.species.len() * SPECIES_WORDS
    }

    /// Dove comincia, in parole, il quadro `frame` di un effetto; lo sprite vuoto se qui non ci sono.
    #[must_use]
    pub fn effect(&self, effect: Effect, frame: usize) -> usize {
        if !self.effects {
            return BLANK;
        }
        self.effects_at()
            + EFFECTS_AT[effect as usize]
            + frame % effect.frames() * entry(effect.rows())
    }

    /// Le parole di tutta la serie.
    #[must_use]
    pub fn words(&self) -> usize {
        self.effects_at() + usize::from(self.effects) * EFFECTS_AT[Effect::ALL.len()]
    }

    /// Dove comincia, in parole, il quadro `frame` di un animaletto nel verso dato; lo
    /// sprite vuoto se la sua specie non è nel livello.
    #[must_use]
    pub fn critter(&self, kind: Kind, frame: usize, facing_right: bool) -> usize {
        let Some(species) = self.species.iter().position(|other| *other == kind.species) else {
            return BLANK;
        };
        let index = (usize::from(kind.demonic) * CRITTER_FRAMES + frame % CRITTER_FRAMES) * 2
            + usize::from(!facing_right);
        CRITTERS_AT + species * SPECIES_WORDS + index * entry(CRITTER_ROWS)
    }

    /// Le specie della serie.
    #[must_use]
    pub fn species(&self) -> &[Species] {
        &self.species
    }

    /// Dove leggere i quadri della specie numero `index`, come sono nel file dei dati: in fondo al suo
    /// posto. Da lì [`Bank::spread`] li allarga senza altra memoria.
    #[must_use]
    pub fn raw(index: usize) -> Range<usize> {
        let end = CRITTERS_AT + (index + 1) * SPECIES_WORDS;
        end - gallery::SPECIES_WORDS..end
    }

    /// Scrive il pezzo `part` di [`FIXED_PARTS`]: gli effetti e le pose del dinoshark, che stanno nel
    /// programma. Lo sprite vuoto e gli effetti si danno per già a zero.
    pub fn fill_part(&self, words: &mut [u16], part: usize) {
        let Some(part) = part.checked_sub(1) else {
            let all = effects().filter(|_| self.effects);
            for (one, frame) in all {
                let at = self.effect(one, frame);
                one.write(&mut words[at..at + effect_words(one)], frame);
            }
            return;
        };
        let Some(pose) = Pose::ALL.get(part) else {
            return;
        };
        let mut at = dinoshark(*pose, true);
        for piece in Gallery.dinoshark(*pose) {
            let length = sprite::words(ROWS);
            sprite::place(&mut words[at..at + length], piece, OFF.0, OFF.1, false);
            at += length;
        }
        turn(words, dinoshark(*pose, true), ROWS, DINOSHARK_WIDTH);
    }

    /// Mette a posto il pezzo `part` di [`SPECIES_PARTS`] della specie numero `index`, letta in
    /// [`Bank::raw`]: un quadro, nei due versi. I pezzi vanno in ordine, perché ognuno può coprire
    /// quelli già usati.
    pub fn spread(words: &mut [u16], index: usize, part: usize) {
        let from = Self::raw(index).start + part * gallery::CRITTER_WORDS;
        let to = CRITTERS_AT + index * SPECIES_WORDS + 2 * part * entry(CRITTER_ROWS);
        let (data, length) = (gallery::CRITTER_WORDS / PIECES, sprite::words(CRITTER_ROWS));
        for piece in 0..PIECES {
            let (from, to) = (from + piece * data, to + piece * length);
            words.copy_within(from..from + data, to + sprite::CONTROL_WORDS);
            words[to + sprite::CONTROL_WORDS + data..to + length].fill(0);
            move_to(words, to, CRITTER_ROWS, OFF, false);
        }
        turn(words, to, CRITTER_ROWS, CRITTER_WIDTH);
    }
}

/// In quanti pezzi si scrive quello che sta nel programma: gli effetti, e una posa per volta.
pub const FIXED_PARTS: usize = 1 + Pose::ALL.len();
/// In quanti pezzi si mette a posto una specie: un quadro per volta.
pub const SPECIES_PARTS: usize = 2 * CRITTER_FRAMES;
/// Un punto fuori dallo schermo: lì uno sprite è spento.
const OFF: (i32, i32) = (FINE * crate::SCREEN_WIDTH, 0);

/// Copia il quadro che comincia alla parola `at`, alto `rows` righe e largo `width` punti, in quello
/// dopo, girato a sinistra.
fn turn(words: &mut [u16], at: usize, rows: usize, width: usize) {
    let to = at + entry(rows);
    words.copy_within(at..to, to);
    let length = sprite::words(rows);
    for piece in 0..PIECES {
        let data = to + piece * length + sprite::CONTROL_WORDS;
        let data = &mut words[data..data + rows * sprite::ROW_WORDS];
        for plane in data.as_chunks_mut::<4>().0 {
            *plane = mirrored(*plane, width);
        }
    }
}

/// Sposta lo sprite che comincia alla parola `at` di `words`, alto `rows` righe, nel punto `(x, y)`
/// dello schermo, `x` in quarti di punto, agganciato o no: riscrive solo le sue parole di controllo.
pub fn move_to(words: &mut [u16], at: usize, rows: usize, (x, y): (i32, i32), attach: bool) {
    sprite::move_to(&mut words[at..at + sprite::words(rows)], rows, x, y, attach);
}

/// Le parole di un disegno coperte da quelle di controllo, da rimettere, e dove stavano: vedi [`crop`].
pub type Covered = (usize, [u16; sprite::CONTROL_WORDS]);

/// Come [`move_to`], anche per chi comincia troppo in alto per il chipset: allora lo sprite parte da una
/// riga più giù, e le parole di controllo vanno al posto della riga prima, che non si vede. Restituisce
/// dove comincia adesso, e che cosa ha coperto.
pub fn crop(
    words: &mut [u16],
    at: usize,
    rows: usize,
    (x, y): (i32, i32),
    attach: bool,
) -> (usize, Option<Covered>) {
    let skip = usize::try_from(-sprite::ABOVE - y).unwrap_or(0);
    if skip == 0 || skip >= rows {
        move_to(words, at, rows, (x, y), attach);
        return (at, None);
    }
    let start = at + skip * sprite::ROW_WORDS;
    let mut covered = [0; sprite::CONTROL_WORDS];
    covered.copy_from_slice(&words[start..start + sprite::CONTROL_WORDS]);
    move_to(words, start, rows - skip, (x, -sprite::ABOVE), attach);
    (start, Some((start, covered)))
}

/// Rimette nel disegno quello che [`crop`] aveva coperto.
pub fn uncover(words: &mut [u16], (at, covered): Covered) {
    words[at..at + covered.len()].copy_from_slice(&covered);
}

#[cfg(test)]
mod tests;
