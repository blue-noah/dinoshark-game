//! L'inizio di una giornata: il livello si legge una volta, dal banco lontano.

use dinoshark_core::{Difficulty, Level, Simulation};

/// Una giornata da cominciare: il testo del livello, già con i ponti di questa difficoltà, e dove metterla.
pub struct Morning<'a> {
    pub text: &'a [u8],
    pub difficulty: Difficulty,
    pub day: &'a mut Option<Simulation>,
}

/// Mette una giornata nuova al posto della vecchia. Da chiamare con [`super::far`]: il testo e la giornata
/// devono stare nella RAM, perché questo banco copre la pagina 2 della ROM.
pub extern "C" fn load(morning: &mut Morning) {
    // Prima si libera la vecchia: nella memoria ce ne sta una.
    *morning.day = None;
    let level = core::str::from_utf8(morning.text)
        .ok()
        .and_then(|text| Level::from_ascii(text).ok());
    let tuning = morning.difficulty.tuning();
    *morning.day = level.map(|level| Simulation::new(level, tuning));
}
