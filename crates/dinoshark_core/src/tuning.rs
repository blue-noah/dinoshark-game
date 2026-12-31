//! I parametri che danno la sensazione del movimento (ADR 0004).
//!
//! Le unità sono caselle e secondi, a virgola fissa (ADR 0027); i tempi di permissività sono in
//! passi da 1/60 di secondo.

use crate::fixed::{Fixed, FixedVec2};

/// Parametri del movimento del dinoshark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    /// Velocità massima di corsa, in caselle al secondo.
    pub run_speed: Fixed,
    /// Accelerazione orizzontale a terra, in caselle al secondo quadrato.
    pub ground_acceleration: Fixed,
    /// Accelerazione orizzontale in aria: alta, per correggere il salto.
    pub air_acceleration: Fixed,
    /// Gravità, in caselle al secondo quadrato.
    pub gravity: Fixed,
    /// Moltiplicatore della gravità in cima al salto, se il salto è tenuto premuto.
    pub apex_gravity_multiplier: Fixed,
    /// Sotto questa velocità verticale il dinoshark è "in cima al salto".
    pub apex_speed_threshold: Fixed,
    /// Velocità verticale all'inizio del salto.
    pub jump_speed: Fixed,
    /// Lasciando il tasto mentre sale, la velocità verticale si moltiplica per questo valore.
    pub jump_cut_multiplier: Fixed,
    /// Velocità massima di caduta: sotto le 60 caselle al secondo non si attraversano i blocchi.
    pub max_fall_speed: Fixed,
    /// Passi dopo aver lasciato il bordo in cui il salto riesce ancora (coyote time).
    pub coyote_ticks: u32,
    /// Passi prima di atterrare in cui una pressione del salto viene ricordata (jump buffer).
    pub jump_buffer_ticks: u32,
    /// Caselle sotto il fondo del livello oltre le quali la bolla riporta il dinoshark al sicuro.
    pub pit_depth: i32,
    /// Larghezza e altezza del corpo.
    pub body_size: FixedVec2,
    /// Di quanto il dinoshark arriva oltre il proprio corpo per mangiare: generoso, perché basti
    /// passare vicino a un cibo.
    pub food_reach: Fixed,
    /// Velocità verticale del rimbalzo sulla testa di un animaletto demoniaco, e su quella di un
    /// animaletto normale: più morbido.
    pub bounce_speed: Fixed,
    pub soft_bounce_speed: Fixed,
    /// Velocità massima mentre il dinoshark spinge un animaletto normale.
    pub shove_speed: Fixed,
    /// Più vicino di così al letto il dinoshark cammina piano, a questa velocità.
    pub bed_slow_distance: Fixed,
    pub bed_walk_speed: Fixed,
    /// Velocità orizzontale e verticale con cui un animaletto demoniaco spinge via il dinoshark.
    pub push_speed: Fixed,
    pub push_hop_speed: Fixed,
    /// Passi dopo la spinta in cui il dinoshark non ascolta i comandi.
    pub push_control_ticks: u32,
    /// Passi dopo la spinta in cui il dinoshark non può essere spinto di nuovo.
    pub push_grace_ticks: u32,
    /// Quanto corre un animaletto demoniaco rispetto alla velocità della sua specie.
    pub critter_pace: Fixed,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            run_speed: Fixed::from_int(6),
            ground_acceleration: Fixed::from_int(60),
            air_acceleration: Fixed::from_int(45),
            gravity: Fixed::from_int(40),
            apex_gravity_multiplier: Fixed::HALF,
            apex_speed_threshold: Fixed::from_int(2),
            jump_speed: Fixed::from_int(14),
            jump_cut_multiplier: Fixed::HALF,
            max_fall_speed: Fixed::from_int(15),
            coyote_ticks: 8,
            jump_buffer_ticks: 8,
            pit_depth: 3,
            body_size: FixedVec2::new(Fixed::ratio(3, 4), Fixed::ratio(3, 4)),
            food_reach: Fixed::ratio(1, 4),
            bounce_speed: Fixed::from_int(11),
            soft_bounce_speed: Fixed::from_int(8),
            shove_speed: Fixed::from_int(2),
            bed_slow_distance: Fixed::from_int(3),
            bed_walk_speed: Fixed::ratio(11, 5),
            push_speed: Fixed::from_int(5),
            push_hop_speed: Fixed::from_int(7),
            push_control_ticks: 18,
            push_grace_ticks: 75,
            critter_pace: Fixed::ONE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_the_default_tuning_when_jumping_with_the_button_held_then_the_peak_is_above_two_tiles()
    {
        let tuning = Tuning::default();

        let peak = tuning.jump_speed.squared() / (tuning.gravity * 2);

        assert!(
            peak > Fixed::from_int(2),
            "picco del salto {peak:?} caselle"
        );
    }

    #[test]
    fn given_the_default_tuning_when_falling_at_full_speed_then_one_step_moves_less_than_a_tile() {
        let tuning = Tuning::default();

        assert!(tuning.max_fall_speed.per_tick() < Fixed::ONE);
        assert!(tuning.run_speed.per_tick() < Fixed::ONE);
    }
}
