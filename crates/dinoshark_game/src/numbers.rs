//! I numeri a figure (ADR 0055): cifre disegnate una accanto all'altra, e la riga con i due conti
//! dall'inizio del gioco, il cesto dei cibi e il cuore degli animaletti, che si vede nel riepilogo
//! della sera e sulla mappa dei mondi.

use bevy::prelude::*;
use dinoshark_core::Tally;

use crate::art::Art;

/// Quanto è larga ogni cifra rispetto alla sua altezza, come in `tools/scoreboard.py`.
const DIGIT_WIDTHS: [f32; 10] = [0.72, 0.56, 0.72, 0.72, 0.74, 0.72, 0.72, 0.68, 0.72, 0.72];
/// Di quanto due cifre vicine si sovrappongono: i contorni si toccano.
const OVERLAP: f32 = 0.12;

/// Un numero disegnato, dal bordo sinistro verso destra e centrato in altezza.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Transform, Visibility)]
pub struct Number {
    pub value: u32,
    /// L'altezza delle cifre, in caselle.
    pub height: f32,
}

/// Le cifre di un numero, da sinistra, ognuna con il suo centro: le misure sono in altezze.
#[must_use]
pub fn digits(value: u32) -> Vec<(usize, f32)> {
    let mut left = 0.0;
    value
        .to_string()
        .bytes()
        .map(|byte| {
            let digit = usize::from(byte - b'0');
            let center = left + DIGIT_WIDTHS[digit] / 2.0;
            left += DIGIT_WIDTHS[digit] - OVERLAP;
            (digit, center)
        })
        .collect()
}

/// Quanto è largo un numero, in altezze.
#[must_use]
pub fn width(value: u32) -> f32 {
    let widths = digits(value)
        .into_iter()
        .map(|(digit, _)| DIGIT_WIDTHS[digit] - OVERLAP);
    widths.sum::<f32>() + OVERLAP
}

/// Quanto sono larghi il cesto e il cuore rispetto all'altezza.
pub const ICON_RATIO: f32 = 160.0 / 144.0;
/// L'altezza dei numeri della riga e gli spazi, rispetto alle figure.
const NUMBER_SHARE: f32 = 0.8;
const ICON_GAP: f32 = 0.08;
const PAIR_GAP: f32 = 0.7;

/// La riga dei conti: dove stanno le figure, dove cominciano i numeri e quanto sono alti.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TotalsLine {
    pub basket: Vec2,
    pub foods: Vec2,
    pub heart: Vec2,
    pub critters: Vec2,
    pub icon: f32,
    pub number: f32,
    pub width: f32,
}

impl TotalsLine {
    /// La riga centrata in `center`, la più grande che sta in `room`, per i conti di `totals`.
    #[must_use]
    pub fn new(center: Vec2, room: Vec2, totals: &Tally) -> Self {
        let pair = |value: u32| ICON_RATIO + ICON_GAP + NUMBER_SHARE * width(value);
        let foods = pair(totals.all_foods());
        let all = foods + PAIR_GAP + pair(totals.all_critters());
        let icon = room.y.min(room.x / all);
        let at = |x: f32| center + Vec2::new((x - all / 2.0) * icon, 0.0);
        let second = foods + PAIR_GAP;
        Self {
            basket: at(ICON_RATIO / 2.0),
            foods: at(ICON_RATIO + ICON_GAP),
            heart: at(second + ICON_RATIO / 2.0),
            critters: at(second + ICON_RATIO + ICON_GAP),
            icon,
            number: icon * NUMBER_SHARE,
            width: all * icon,
        }
    }
}

/// I sistemi che scrivono i numeri: le cifre si rifanno dopo, nello stesso frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WriteNumbers;

/// Disegna i numeri.
pub struct NumbersPlugin;

impl Plugin for NumbersPlugin {
    fn build(&self, app: &mut App) {
        // Non in PostUpdate: lì Bevy prepara gli sprite appena nati, e una cifra tolta in quel
        // momento manderebbe tutto in errore.
        app.add_systems(
            Update,
            draw_numbers
                .run_if(resource_exists::<Art>)
                .after(WriteNumbers),
        );
    }
}

/// Rifà le cifre dei numeri cambiati.
fn draw_numbers(
    mut commands: Commands,
    art: Res<Art>,
    numbers: Query<(Entity, &Number), Changed<Number>>,
) {
    for (entity, number) in &numbers {
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parent| {
                let mut z = 0.0;
                for (digit, center) in digits(number.value) {
                    z += 0.01;
                    parent.spawn((
                        Sprite {
                            image: art.digits.get(digit).cloned().unwrap_or_default(),
                            custom_size: Some(Vec2::new(DIGIT_WIDTHS[digit], 1.0) * number.height),
                            ..default()
                        },
                        Transform::from_xyz(center * number.height, 0.0, z),
                    ));
                }
            });
    }
}

#[cfg(test)]
mod tests;
