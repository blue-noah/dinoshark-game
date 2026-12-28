//! La posa del dinoshark a ogni quadro, con le regole del gioco (`anim::pose`): in aria sale o
//! cade, a terra cammina al passo della strada fatta o respira da fermo.

use dinoshark_core::{Dinoshark, Fixed};

use crate::art::Pose;

/// Sotto questa velocità, in caselle al secondo, il dinoshark sta fermo.
const WALK_SPEED: Fixed = Fixed::ratio(3, 10);
/// La strada di un ciclo di quattro passi, in caselle.
const STRIDE: Fixed = Fixed::ratio(7, 5);
/// Quanto dura un respiro, in quadri da 1/50 s: 0,8 secondi.
const BREATH_FRAMES: u32 = 40;

/// La strada fatta e il tempo passato, per scegliere la posa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gait {
    /// La strada fatta nel ciclo di passi in corso, in unità di [`Fixed`].
    walked: u32,
    last_x: Option<Fixed>,
    frames: u32,
}

impl Gait {
    /// La posa per il quadro in cui il dinoshark è `dinoshark`; si chiama una volta per quadro.
    pub fn pose(&mut self, dinoshark: &Dinoshark) -> Pose {
        let x = dinoshark.position.x;
        let stride = STRIDE.raw().unsigned_abs();
        if let Some(last) = self.last_x {
            let moved = (x - last).raw().unsigned_abs() % stride;
            self.walked = (self.walked + moved) % stride;
        }
        self.last_x = Some(x);
        self.frames = self.frames.wrapping_add(1);

        if !dinoshark.grounded {
            return if dinoshark.velocity.y > Fixed::ZERO {
                Pose::Jump
            } else {
                Pose::Fall
            };
        }
        if dinoshark.velocity.x.abs() > WALK_SPEED {
            let step = u64::from(self.walked) * 4 / u64::from(stride);
            return Pose::WALK[usize::try_from(step).unwrap_or(0).min(3)];
        }
        if (self.frames / BREATH_FRAMES).is_multiple_of(2) {
            Pose::Stand
        } else {
            Pose::Breathe
        }
    }
}

#[cfg(test)]
mod tests;
