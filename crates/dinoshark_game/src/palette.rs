//! I colori dell'arcobaleno come colori Bevy, in OKLCH: stessa luminosità, tinte ben separate.

use bevy::prelude::*;
use dinoshark_core::Rainbow;

/// Una placca della cresta ancora spenta.
pub const PLATE_OFF: Color = Color::oklch(0.8, 0.0, 0.0);
/// La cornice intorno al gioco: un viola notte, che fa risaltare i colori della spiaggia.
pub const FRAME: Color = Color::oklch(0.33, 0.08, 285.0);
/// Il velo della mappa dei mondi: la notte della cornice, che lascia solo intuire il gioco sotto,
/// così il dinoshark della mappa non si confonde con quello del gioco.
pub const VEIL: Color = Color::oklcha(0.33, 0.08, 285.0, 0.96);

/// Il velo del riepilogo della sera: sotto si intravede ancora la notte.
pub const RECAP_VEIL: Color = Color::oklcha(0.2, 0.07, 285.0, 0.72);

/// Il colore Bevy di un colore dell'arcobaleno.
#[must_use]
pub fn rainbow(color: Rainbow) -> Color {
    let hue = match color {
        Rainbow::Red => 25.0,
        Rainbow::Orange => 60.0,
        Rainbow::Yellow => 95.0,
        Rainbow::Green => 145.0,
        Rainbow::Blue => 250.0,
        Rainbow::Violet => 310.0,
    };
    Color::oklch(0.72, 0.17, hue)
}

/// Il velo della schermata iniziale: l'azzurro della pagina web che si carica.
pub const TITLE_VEIL: Color = Color::srgb(0.498, 0.714, 0.902);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_the_rainbow_when_painting_it_then_every_color_is_different_and_none_is_grey() {
        let colors: Vec<Color> = Rainbow::ALL.into_iter().map(rainbow).collect();

        for (index, color) in colors.iter().enumerate() {
            assert_ne!(*color, PLATE_OFF);
            assert!(!colors[index + 1..].contains(color), "{color:?} ripetuto");
        }
    }
}
