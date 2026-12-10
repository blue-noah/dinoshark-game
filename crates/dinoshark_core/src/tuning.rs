//! I parametri che danno la sensazione del movimento (ADR 0004).
//!
//! Le unità sono caselle e secondi; i tempi di permissività sono in passi da 1/60 di secondo.

use glam::Vec2;

/// Parametri del movimento del dinoshark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    /// Velocità massima di corsa, in caselle al secondo.
    pub run_speed: f32,
    /// Accelerazione orizzontale a terra, in caselle al secondo quadrato.
    pub ground_acceleration: f32,
    /// Accelerazione orizzontale in aria: alta, per correggere il salto.
    pub air_acceleration: f32,
    /// Gravità, in caselle al secondo quadrato.
    pub gravity: f32,
    /// Moltiplicatore della gravità in cima al salto, se il salto è tenuto premuto.
    pub apex_gravity_multiplier: f32,
    /// Sotto questa velocità verticale il dinoshark è "in cima al salto".
    pub apex_speed_threshold: f32,
    /// Velocità verticale all'inizio del salto.
    pub jump_speed: f32,
    /// Lasciando il tasto mentre sale, la velocità verticale si moltiplica per questo valore.
    pub jump_cut_multiplier: f32,
    /// Velocità massima di caduta: sotto le 60 caselle al secondo non si attraversano i blocchi.
    pub max_fall_speed: f32,
    /// Passi dopo aver lasciato il bordo in cui il salto riesce ancora (coyote time).
    pub coyote_ticks: u32,
    /// Passi prima di atterrare in cui una pressione del salto viene ricordata (jump buffer).
    pub jump_buffer_ticks: u32,
    /// Caselle sotto il fondo del livello oltre le quali la bolla riporta il dinoshark al sicuro.
    pub pit_depth: i32,
    /// Larghezza e altezza del corpo.
    pub body_size: Vec2,
    /// Di quanto il dinoshark arriva oltre il proprio corpo per mangiare: generoso, perché basti
    /// passare vicino a un cibo.
    pub food_reach: f32,
    /// Velocità verticale del rimbalzo sulla testa di un animaletto demoniaco, e su quella di un
    /// animaletto normale: più morbido.
    pub bounce_speed: f32,
    pub soft_bounce_speed: f32,
    /// Velocità massima mentre il dinoshark spinge un animaletto normale.
    pub shove_speed: f32,
    /// Più vicino di così al letto il dinoshark cammina piano, a questa velocità.
    pub bed_slow_distance: f32,
    pub bed_walk_speed: f32,
    /// Velocità orizzontale e verticale con cui un animaletto demoniaco spinge via il dinoshark.
    pub push_speed: f32,
    pub push_hop_speed: f32,
    /// Passi dopo la spinta in cui il dinoshark non ascolta i comandi.
    pub push_control_ticks: u32,
    /// Passi dopo la spinta in cui il dinoshark non può essere spinto di nuovo.
    pub push_grace_ticks: u32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            run_speed: 6.0,
            ground_acceleration: 60.0,
            air_acceleration: 45.0,
            gravity: 40.0,
            apex_gravity_multiplier: 0.5,
            apex_speed_threshold: 2.0,
            jump_speed: 14.0,
            jump_cut_multiplier: 0.5,
            max_fall_speed: 15.0,
            coyote_ticks: 8,
            jump_buffer_ticks: 8,
            pit_depth: 3,
            body_size: Vec2::new(0.75, 0.75),
            food_reach: 0.25,
            bounce_speed: 11.0,
            soft_bounce_speed: 8.0,
            shove_speed: 2.0,
            bed_slow_distance: 3.0,
            bed_walk_speed: 2.2,
            push_speed: 5.0,
            push_hop_speed: 7.0,
            push_control_ticks: 18,
            push_grace_ticks: 75,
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

        let peak = tuning.jump_speed * tuning.jump_speed / (2.0 * tuning.gravity);

        assert!(peak > 2.0, "picco del salto {peak} caselle");
    }

    #[test]
    fn given_the_default_tuning_when_falling_at_full_speed_then_one_step_moves_less_than_a_tile() {
        let tuning = Tuning::default();

        assert!(tuning.max_fall_speed / 60.0 < 1.0);
        assert!(tuning.run_speed / 60.0 < 1.0);
    }
}
