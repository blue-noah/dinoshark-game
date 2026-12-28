//! Il pilota automatico: al posto delle dita, corre verso il letto e salta quando serve.
//!
//! Corre sempre a destra. Da terra salta, con il tasto tenuto per un salto alto, se una casella
//! più avanti c'è un muro, una buca o un animaletto demoniaco; poi lascia il tasto per almeno un
//! passo, perché il salto riparte solo da una nuova pressione.

use dinoshark_core::{Fixed, Horizontal, Intent, Simulation, Tile};

/// Quanti passi tiene premuto il salto: abbastanza per il salto più alto.
const HOLD_TICKS: u32 = 18;
/// Quanto avanti guarda, in caselle, dal centro del dinoshark.
const LOOK_AHEAD: Fixed = Fixed::ONE;
/// Fin dove un animaletto demoniaco davanti fa saltare, in caselle.
const CRITTER_REACH: Fixed = Fixed::from_int(2);

#[derive(Debug, Clone, Copy, Default)]
pub struct Pilot {
    /// I passi ancora da tenere il salto.
    holding: u32,
    /// Il salto era premuto nel passo prima.
    pressed: bool,
}

impl Pilot {
    /// Che cosa fare in questo passo.
    pub fn intent(&mut self, simulation: &Simulation) -> Intent {
        let jump = if self.holding > 0 {
            self.holding -= 1;
            true
        } else if !self.pressed && simulation.dinoshark().grounded && obstacle_ahead(simulation) {
            self.holding = HOLD_TICKS - 1;
            true
        } else {
            false
        };
        self.pressed = jump;
        Intent::new(Horizontal::Right, jump)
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
        critter.demonic && ahead > Fixed::ZERO && ahead < CRITTER_REACH && level_with
    });
    wall || !floor || critter
}

#[cfg(test)]
mod tests;
