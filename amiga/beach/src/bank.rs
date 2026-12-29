//! Tutti i quadri degli sprite in memoria Chip, preparati all'avvio (ADR 0041).
//!
//! Sull'A1200 di serie la Chip è lenta: ricopiare a ogni cambio di quadro un animaletto alto 41
//! righe, a 16 parole per riga, porta il lavoro di un quadro oltre lo schermo. Così ogni quadro di
//! ogni disegno sta già in Chip, con le sue parole di controllo, e a ogni quadro dello schermo il
//! copper punta gli sprite sul quadro giusto: si riscrivono solo le parole di controllo.
//!
//! Le parole di controllo dicono dove sta lo sprite, e due animaletti nello stesso quadro della loro
//! animazione possono stare in posti diversi: ogni coppia di sprite ha quindi la sua serie di quadri.
//! La coppia 0 e 1 ha le pose del dinoshark, le altre tre tutti gli animaletti. In fondo c'è uno
//! sprite vuoto, che spegne quelli senza niente da mostrare.

use crate::art::{Creature, Pose};
use crate::gallery::{Gallery, PIECES, ROWS};
use crate::sprite;

/// Le coppie per gli animaletti, dopo quella del dinoshark.
const CRITTER_PAIRS: usize = 3;

/// Le parole di un quadro: i due pezzi, uno dopo l'altro, ognuno alto `rows` righe.
const fn entry(rows: usize) -> usize {
    PIECES * sprite::words(rows)
}

/// Le parole delle pose del dinoshark, nei due versi.
const DINOSHARK_WORDS: usize = Pose::ALL.len() * 2 * entry(ROWS);

/// Le parole di un animaletto: i suoi quadri, normali e demoniaci, nei due versi.
const fn creature_words(creature: Creature) -> usize {
    creature.frames() * 2 * 2 * entry(creature.size().1)
}

/// Le parole di tutti gli animaletti, per una coppia.
const PAIR_WORDS: usize = creature_words(Creature::Opossum)
    + creature_words(Creature::Frog)
    + creature_words(Creature::Eagle);

/// Lo sprite vuoto: le sue parole di controllo a zero.
const BLANK_WORDS: usize = 2 * sprite::ROW_WORDS;

/// Tutte le parole della serie.
pub const WORDS: usize = DINOSHARK_WORDS + CRITTER_PAIRS * PAIR_WORDS + BLANK_WORDS;

/// Dove comincia, in parole, lo sprite vuoto.
pub const BLANK: usize = WORDS - BLANK_WORDS;

/// Dove comincia, in parole, la posa `pose` del dinoshark nel verso dato: prima il pezzo pari, poi
/// il dispari, lungo [`sprite::words`] di [`ROWS`].
#[must_use]
pub fn dinoshark(pose: Pose, facing_right: bool) -> usize {
    let pose = Pose::ALL
        .iter()
        .position(|other| *other == pose)
        .unwrap_or(0);
    (2 * pose + usize::from(!facing_right)) * entry(ROWS)
}

/// Dove comincia, in parole, il quadro `frame` di `creature`, demoniaco o no e nel verso dato, nella
/// serie della coppia di animaletti `pair` (da 0 a 2).
#[must_use]
pub fn critter(
    pair: usize,
    creature: Creature,
    demonic: bool,
    frame: usize,
    facing_right: bool,
) -> usize {
    let before: usize = Creature::ALL
        .iter()
        .take_while(|other| **other != creature)
        .map(|other| creature_words(*other))
        .sum();
    let index = (usize::from(demonic) * creature.frames() + frame % creature.frames()) * 2
        + usize::from(!facing_right);
    DINOSHARK_WORDS + pair * PAIR_WORDS + before + index * entry(creature.size().1)
}

/// Scrive in `words`, lunga [`WORDS`], tutti i quadri, con le parole di controllo a zero.
pub fn fill(words: &mut [u16]) {
    let mut put = |at: usize, pieces: [&[u16]; PIECES]| {
        let mut at = at;
        for piece in pieces {
            let rows = piece.len() / sprite::ROW_WORDS;
            sprite::place(
                &mut words[at..at + sprite::words(rows)],
                piece,
                0,
                -1,
                false,
            );
            at += sprite::words(rows);
        }
    };
    for pose in Pose::ALL {
        for facing_right in [true, false] {
            put(
                dinoshark(pose, facing_right),
                Gallery.dinoshark(pose, facing_right),
            );
        }
    }
    for pair in 0..CRITTER_PAIRS {
        for creature in Creature::ALL {
            for demonic in [false, true] {
                for frame in 0..creature.frames() {
                    for facing_right in [true, false] {
                        put(
                            critter(pair, creature, demonic, frame, facing_right),
                            Gallery.creature(creature, demonic, frame, facing_right),
                        );
                    }
                }
            }
        }
    }
    words[BLANK..].fill(0);
}

/// Sposta lo sprite che comincia alla parola `at` di `words`, alto `rows` righe, nel punto `(x, y)`
/// dello schermo, agganciato o no: riscrive solo le sue parole di controllo.
pub fn move_to(words: &mut [u16], at: usize, rows: usize, (x, y): (i32, i32), attach: bool) {
    sprite::move_to(&mut words[at..at + sprite::words(rows)], rows, x, y, attach);
}

#[cfg(test)]
mod tests;
