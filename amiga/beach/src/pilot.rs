//! Il pilota automatico: al posto delle dita, corre verso il letto e salta quando serve.
//!
//! Corre a destra, e torna indietro solo se ha scavalcato il letto. Da terra salta, con il tasto tenuto per un salto alto, se una casella
//! più avanti c'è un muro, una buca o un animaletto demoniaco, se ne sta spingendo uno buono o se non va avanti; poi lascia il tasto per almeno un
//! passo, perché il salto riparte solo da una nuova pressione.

use dinoshark_core::{Fixed, Horizontal, Intent, Simulation, Tile};

/// Quanti passi tiene premuto il salto: abbastanza per il salto più alto.
const HOLD_TICKS: u32 = 18;
/// Quanto avanti guarda, in caselle, dal centro del dinoshark.
const LOOK_AHEAD: Fixed = Fixed::ONE;
/// Fin dove un animaletto davanti fa saltare, in caselle: uno demoniaco, e uno buono che si sta spingendo.
/// Spinto fino all'orlo di una buca, quello buono toglierebbe la rincorsa.
const CRITTER_REACH: Fixed = Fixed::from_int(2);
const FRIEND_REACH: Fixed = Fixed::ONE;

#[derive(Debug, Clone, Copy, Default)]
pub struct Pilot {
    /// I passi ancora da tenere il salto.
    holding: u32,
    /// Il salto era premuto nel passo prima.
    pressed: bool,
    /// Dov'era nel passo prima.
    before: Option<Fixed>,
}

impl Pilot {
    /// Che cosa fare in questo passo.
    pub fn intent(&mut self, simulation: &Simulation) -> Intent {
        let here = simulation.dinoshark().position.x;
        let bed = simulation.level().bed();
        let past_the_bed = bed.is_some_and(|bed| here > bed.x);
        let stuck = self.before.replace(here) == Some(here);
        let jump = if self.holding > 0 {
            self.holding -= 1;
            true
        } else if !(self.pressed || past_the_bed)
            && simulation.dinoshark().grounded
            && (stuck || obstacle_ahead(simulation))
        {
            self.holding = HOLD_TICKS - 1;
            true
        } else {
            false
        };
        self.pressed = jump;
        let way = if past_the_bed {
            Horizontal::Left
        } else {
            Horizontal::Right
        };
        Intent::new(way, jump)
    }
}

/// Davanti al dinoshark c'è un muro, una buca o un animaletto demoniaco.
fn obstacle_ahead(simulation: &Simulation) -> bool {
    let dinoshark = simulation.dinoshark();
    let level = simulation.level();
    let column = (dinoshark.position.x + LOOK_AHEAD).floor();
    let row = dinoshark.position.y.floor();
    let wall = level.is_solid(column, row);
    let floor = matches!(level.tile(column, row - 1), Tile::Solid | Tile::Bridge);
    let critter = simulation.critters().iter().any(|critter| {
        let ahead = critter.position.x - dinoshark.position.x;
        let level_with = (critter.position.y - dinoshark.position.y).abs() < Fixed::ONE;
        let reach = if critter.demonic {
            CRITTER_REACH
        } else {
            FRIEND_REACH
        };
        ahead > Fixed::ZERO && ahead < reach && level_with
    });
    wall || !floor || critter
}

#[cfg(test)]
mod tests;
