//! La luce della giornata: il cielo, il sole e il colore della luce cambiano con la strada fatta
//! verso il letto, dal rosa del mattino all'arancione del tramonto, fino alla notte.

use bevy::prelude::*;

use crate::day::{Day, NIGHT_TICKS};

/// L'altezza dell'orizzonte nel mondo, in caselle: dove il mare incontra il cielo.
pub const HORIZON_Y: f32 = 4.2;

/// I tre colori del cielo, dall'alto all'orizzonte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyColors {
    pub zenith: Color,
    pub middle: Color,
    pub horizon: Color,
}

const fn sky_colors(zenith: Color, middle: Color, horizon: Color) -> SkyColors {
    SkyColors {
        zenith,
        middle,
        horizon,
    }
}

/// Il cielo lungo la giornata: mattino rosa e azzurro, giorno, pomeriggio dorato, tramonto, sera.
const SKY: [(f32, SkyColors); 5] = [
    (
        0.0,
        sky_colors(
            Color::oklch(0.66, 0.1, 250.0),
            Color::oklch(0.8, 0.08, 310.0),
            Color::oklch(0.88, 0.08, 15.0),
        ),
    ),
    (
        0.3,
        sky_colors(
            Color::oklch(0.6, 0.13, 245.0),
            Color::oklch(0.78, 0.09, 232.0),
            Color::oklch(0.93, 0.04, 210.0),
        ),
    ),
    (
        0.65,
        sky_colors(
            Color::oklch(0.58, 0.12, 255.0),
            Color::oklch(0.8, 0.07, 230.0),
            Color::oklch(0.92, 0.09, 85.0),
        ),
    ),
    (
        0.88,
        sky_colors(
            Color::oklch(0.45, 0.12, 285.0),
            Color::oklch(0.68, 0.14, 15.0),
            Color::oklch(0.83, 0.15, 60.0),
        ),
    ),
    (
        1.0,
        sky_colors(
            Color::oklch(0.33, 0.1, 285.0),
            Color::oklch(0.5, 0.13, 330.0),
            Color::oklch(0.68, 0.15, 35.0),
        ),
    ),
];

const NIGHT_SKY: SkyColors = sky_colors(
    Color::oklch(0.17, 0.05, 270.0),
    Color::oklch(0.23, 0.07, 272.0),
    Color::oklch(0.32, 0.08, 285.0),
);

/// Il colore della luce che illumina le cose.
const LIGHT: [(f32, Color); 5] = [
    (0.0, Color::oklch(0.97, 0.03, 350.0)),
    (0.3, Color::oklch(1.0, 0.0, 0.0)),
    (0.65, Color::oklch(0.98, 0.04, 85.0)),
    (0.88, Color::oklch(0.9, 0.09, 55.0)),
    (1.0, Color::oklch(0.78, 0.08, 20.0)),
];

const NIGHT_LIGHT: Color = Color::oklch(0.55, 0.07, 270.0);

/// Il sole: bianco caldo di giorno, arancione e poi rosso quando tramonta.
const SUN: [(f32, Color); 4] = [
    (0.0, Color::oklch(0.95, 0.06, 70.0)),
    (0.5, Color::oklch(0.98, 0.05, 95.0)),
    (0.85, Color::oklch(0.85, 0.16, 60.0)),
    (1.0, Color::oklch(0.7, 0.19, 32.0)),
];

/// Quanto sale il sole sopra l'orizzonte, in caselle.
const SUN_ARC: f32 = 4.6;

/// Il valore in `progress` tra i fotogrammi chiave, che sono in ordine.
fn keyframe<T: Copy>(keys: &[(f32, T)], progress: f32, mix: impl Fn(T, T, f32) -> T) -> T {
    let next = keys
        .iter()
        .position(|(at, _)| *at > progress)
        .unwrap_or(keys.len() - 1)
        .max(1);
    let (from_at, from) = keys[next - 1];
    let (to_at, to) = keys[next];
    let amount = ((progress - from_at) / (to_at - from_at)).clamp(0.0, 1.0);
    mix(from, to, amount)
}

/// Mescola in Oklab: la sfumatura va dritta da un colore all'altro, senza passare per tinte
/// estranee come farebbe girando sulla ruota dei colori.
fn mix_colors(from: Color, to: Color, amount: f32) -> Color {
    Oklaba::from(from).mix(&Oklaba::from(to), amount).into()
}

/// Mescola due colori in Oklab.
#[must_use]
pub fn blend(from: Color, to: Color, amount: f32) -> Color {
    mix_colors(from, to, amount)
}

fn mix_skies(from: SkyColors, to: SkyColors, amount: f32) -> SkyColors {
    SkyColors {
        zenith: mix_colors(from.zenith, to.zenith, amount),
        middle: mix_colors(from.middle, to.middle, amount),
        horizon: mix_colors(from.horizon, to.horizon, amount),
    }
}

/// Il cielo a questo punto della giornata, scurito dalla notte (`darkness` da 0 a 1).
#[must_use]
pub fn sky(progress: f32, darkness: f32) -> SkyColors {
    mix_skies(keyframe(&SKY, progress, mix_skies), NIGHT_SKY, darkness)
}

/// Il colore del cielo a un punto della sua altezza: `from_top` è 0 in cima alla vista e
/// `horizon` è dove sta l'orizzonte, sempre come frazione dell'altezza.
#[must_use]
pub fn sky_at(colors: SkyColors, from_top: f32, horizon: f32) -> Color {
    let middle = horizon * 0.6;
    if from_top < middle {
        mix_colors(colors.zenith, colors.middle, from_top / middle)
    } else {
        let amount = ((from_top - middle) / (horizon - middle)).min(1.0);
        mix_colors(colors.middle, colors.horizon, amount)
    }
}

/// Il colore della luce che illumina terreno, cibi e dinoshark.
#[must_use]
pub fn light(progress: f32, darkness: f32) -> Color {
    mix_colors(
        keyframe(&LIGHT, progress, mix_colors),
        NIGHT_LIGHT,
        darkness,
    )
}

/// Il colore del sole.
#[must_use]
pub fn sun_color(progress: f32) -> Color {
    keyframe(&SUN, progress, mix_colors)
}

/// Dove sta il sole: `x` rispetto al centro della vista, `y` nel mondo. Sale nel mattino e
/// tramonta davanti al dinoshark, sull'orizzonte, quando arriva a letto.
#[must_use]
pub fn sun_position(progress: f32) -> Vec2 {
    let height = (std::f32::consts::PI * (0.3 + 0.7 * progress)).sin();
    Vec2::new(-4.0 + 9.0 * progress, HORIZON_Y + SUN_ARC * height)
}

/// Quanto brilla il riflesso del sole sul mare: niente fino a metà giornata, pieno al tramonto.
#[must_use]
pub fn sun_glitter(progress: f32, darkness: f32) -> f32 {
    ((progress - 0.5) * 2.0).clamp(0.0, 1.0) * (1.0 - darkness)
}

/// Quanto è tramonto: niente fino al pomeriggio, pieno quando il sole è basso, via con la notte.
#[must_use]
pub fn sunset(progress: f32, darkness: f32) -> f32 {
    let amount = ((progress - 0.6) / 0.28).clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount) * (1.0 - darkness)
}

/// Quanto è buio: 0 di giorno, 1 a metà della notte.
#[must_use]
pub fn darkness(night_ticks: u32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let half_night = (NIGHT_TICKS / 2) as f32;
    #[allow(clippy::cast_precision_loss)]
    let night = night_ticks as f32;
    (night / half_night).min(1.0)
}

/// L'ora del giorno che si vede: segue la giornata senza scatti in avanti.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Daylight {
    pub progress: f32,
    pub darkness: f32,
}

/// Quanto in fretta la luce raggiunge la giornata, al secondo.
const FOLLOW_RATE: f32 = 2.0;

impl Daylight {
    /// Avvicina la luce alla giornata. Una nuova giornata riporta subito il mattino.
    #[must_use]
    pub fn follow(self, progress: f32, darkness: f32, seconds: f32) -> Self {
        let blend = 1.0 - (-FOLLOW_RATE * seconds).exp();
        let progress = if progress < self.progress {
            progress
        } else {
            self.progress + (progress - self.progress) * blend
        };
        Self { progress, darkness }
    }
}

/// Fa seguire alla luce la giornata in corso.
pub struct DaylightPlugin;

impl Plugin for DaylightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Daylight>()
            .add_systems(Update, follow_the_day.run_if(resource_exists::<Day>));
    }
}

fn follow_the_day(day: Res<Day>, time: Res<Time>, mut daylight: ResMut<Daylight>) {
    *daylight = daylight.follow(
        day.simulation.day_progress().to_f32(),
        darkness(day.night_ticks),
        time.delta_secs(),
    );
}

#[cfg(test)]
mod tests;
