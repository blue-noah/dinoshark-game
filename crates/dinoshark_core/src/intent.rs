//! Ciò che il giocatore vuole fare in un passo: l'unico ingresso della simulazione (ADR 0003).

/// Direzione orizzontale scelta dal giocatore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Horizontal {
    Left,
    #[default]
    Still,
    Right,
}

impl Horizontal {
    /// -1 a sinistra, 0 fermo, +1 a destra.
    #[must_use]
    pub fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Still => 0.0,
            Self::Right => 1.0,
        }
    }
}

/// L'intenzione del giocatore per un passo: tastiera, gamepad, touch o un agente la producono.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Intent {
    pub horizontal: Horizontal,
    /// Il tasto di salto è tenuto premuto in questo passo.
    pub jump: bool,
}

impl Intent {
    #[must_use]
    pub fn new(horizontal: Horizontal, jump: bool) -> Self {
        Self { horizontal, jump }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn given_each_direction_when_asking_its_sign_then_left_is_negative_still_is_zero_right_is_positive()
     {
        assert_eq!(Horizontal::Left.sign(), -1.0);
        assert_eq!(Horizontal::Still.sign(), 0.0);
        assert_eq!(Horizontal::Right.sign(), 1.0);
    }

    #[test]
    fn given_no_input_when_building_the_default_intent_then_it_stands_still_without_jumping() {
        assert_eq!(Intent::default(), Intent::new(Horizontal::Still, false));
    }
}
