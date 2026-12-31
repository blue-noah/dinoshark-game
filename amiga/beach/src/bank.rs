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

use dinoshark_core::Species;

use crate::art::{CRITTER_FRAMES, CRITTER_ROWS, CRITTER_WIDTH, Pose};
use crate::cast::Kind;
use crate::effects::Effect;
use crate::gallery::{DINOSHARK_WIDTH, Gallery, PIECES, ROWS, mirrored};
use crate::sprite;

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

    /// Scrive in `words`, lunga [`Bank::words`], tutti i quadri, spenti.
    pub fn fill(&self, words: &mut [u16]) {
        words[BLANK..BLANK_WORDS].fill(0);
        words[self.effects_at()..].fill(0);
        for part in 0..self.parts() {
            self.fill_part(words, part);
        }
    }

    /// In quanti pezzi si scrive la serie: uno per disegno e per verso, e uno per tutti gli effetti.
    #[must_use]
    pub fn parts(&self) -> usize {
        1 + Pose::ALL.len() * 2 + self.species.len() * CRITTER_FRAMES * 2 * 2
    }

    /// Scrive il pezzo `part` della serie; lo sprite vuoto e gli effetti si danno per già a zero.
    pub fn fill_part(&self, words: &mut [u16], part: usize) {
        let Some(part) = part.checked_sub(1) else {
            let all = effects().filter(|_| self.effects);
            for (one, frame) in all {
                let at = self.effect(one, frame);
                one.write(&mut words[at..at + effect_words(one)], frame);
            }
            return;
        };
        let facing_right = part % 2 == 0;
        let drawing = part / 2;
        if let Some(pose) = Pose::ALL.get(drawing) {
            let at = dinoshark(*pose, facing_right);
            let turned = (!facing_right).then_some(DINOSHARK_WIDTH);
            put(words, at, Gallery.dinoshark(*pose), turned);
            return;
        }
        let drawing = drawing - Pose::ALL.len();
        let (frame, demonic) = (drawing % CRITTER_FRAMES, drawing / CRITTER_FRAMES % 2 == 1);
        if let Some(species) = self.species.get(drawing / (2 * CRITTER_FRAMES)) {
            let kind = Kind {
                species: *species,
                demonic,
            };
            let at = self.critter(kind, frame, facing_right);
            let turned = (!facing_right).then_some(CRITTER_WIDTH);
            put(words, at, Gallery.critter(kind, frame), turned);
        }
    }
}

/// Scrive in `words`, dalla parola `at`, i due pezzi di un quadro, spenti. Se `turned` dice quanto è largo
/// il disegno, li gira a sinistra.
fn put(words: &mut [u16], at: usize, pieces: [&[u16]; PIECES], turned: Option<usize>) {
    let mut at = at;
    for piece in pieces {
        let length = sprite::words(piece.len() / sprite::ROW_WORDS);
        sprite::place(
            &mut words[at..at + length],
            piece,
            crate::SCREEN_WIDTH,
            0,
            false,
        );
        if let Some(width) = turned {
            let data = &mut words[at + sprite::CONTROL_WORDS..at + length - sprite::CONTROL_WORDS];
            for plane in data.as_chunks_mut::<4>().0 {
                *plane = mirrored(*plane, width);
            }
        }
        at += length;
    }
}

/// Sposta lo sprite che comincia alla parola `at` di `words`, alto `rows` righe, nel punto `(x, y)`
/// dello schermo, agganciato o no: riscrive solo le sue parole di controllo.
pub fn move_to(words: &mut [u16], at: usize, rows: usize, (x, y): (i32, i32), attach: bool) {
    sprite::move_to(&mut words[at..at + sprite::words(rows)], rows, x, y, attach);
}

#[cfg(test)]
mod tests;
