//! La luce della giornata del gioco (`daylight.rs`), calcolata qui perché l'Amiga, senza virgola
//! mobile, la trovi pronta: per ogni momento i tre colori del cielo e quello della luce (ADR 0034).
//!
//! I colori sono gli stessi del gioco, in oklch, e si mescolano in Oklab come lì.

use crate::Colour;

/// Un colore in Oklab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

/// Il colore oklch del gioco: luminosità, croma e tinta in gradi.
#[must_use]
pub fn oklch(l: f32, c: f32, h: f32) -> Oklab {
    let h = h.to_radians();
    Oklab {
        l,
        a: c * h.cos(),
        b: c * h.sin(),
    }
}

/// Mescola in Oklab: `amount` 0 è `from`, 1 è `to`.
#[must_use]
pub fn mix(from: Oklab, to: Oklab, amount: f32) -> Oklab {
    Oklab {
        l: from.l + (to.l - from.l) * amount,
        a: from.a + (to.a - from.a) * amount,
        b: from.b + (to.b - from.b) * amount,
    }
}

/// Il colore sRGB a 24 bit, con i canali fuori misura tagliati.
#[must_use]
pub fn srgb(colour: Oklab) -> Colour {
    let l = (colour.l + 0.396_337_78 * colour.a + 0.215_803_76 * colour.b).powi(3);
    let m = (colour.l - 0.105_561_346 * colour.a - 0.063_854_17 * colour.b).powi(3);
    let s = (colour.l - 0.089_484_18 * colour.a - 1.291_485_5 * colour.b).powi(3);
    let linear = [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ];
    linear.into_iter().fold(0, |out, channel| {
        let channel = channel.clamp(0.0, 1.0);
        let encoded = if channel <= 0.003_130_8 {
            12.92 * channel
        } else {
            1.055 * channel.powf(1.0 / 2.4) - 0.055
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = (encoded * 255.0).round() as u32;
        out << 8 | byte
    })
}

/// I colori di un momento della giornata: il cielo in cima, a metà e all'orizzonte, e la luce
/// che illumina le cose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Daylight {
    pub zenith: Oklab,
    pub middle: Oklab,
    pub horizon: Oklab,
    pub light: Oklab,
}

/// I colori di quello che sta in cielo in un momento: il sole o la luna, il loro alone o la loro ombra,
/// e le stelle (ADR 0071).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Heaven {
    pub disc: Oklab,
    pub rim: Oklab,
    pub star: Oklab,
}

/// Il sole del gioco, `SUN`: bianco caldo di giorno, arancione e poi rosso quando tramonta.
fn sun(progress: f32) -> Oklab {
    along(
        [
            (0.0, oklch(0.95, 0.06, 70.0)),
            (0.5, oklch(0.98, 0.05, 95.0)),
            (0.85, oklch(0.85, 0.16, 60.0)),
            (1.0, oklch(0.7, 0.19, 32.0)),
        ],
        progress,
    )
}

/// I raggi del sole: la stessa luce, più carica, così si staccano dal cielo e dal disco.
fn rays(progress: f32) -> Oklab {
    along(
        [
            (0.0, oklch(0.84, 0.13, 65.0)),
            (0.5, oklch(0.86, 0.15, 85.0)),
            (0.85, oklch(0.73, 0.18, 48.0)),
            (1.0, oklch(0.6, 0.2, 28.0)),
        ],
        progress,
    )
}

/// Il colore di `keys` con la giornata a `progress`.
fn along(keys: [(f32, Oklab); 4], progress: f32) -> Oklab {
    let next = keys
        .iter()
        .position(|(at, _)| *at > progress)
        .unwrap_or(keys.len() - 1)
        .max(1);
    let ((from_at, from), (to_at, to)) = (keys[next - 1], keys[next]);
    mix(
        from,
        to,
        ((progress - from_at) / (to_at - from_at)).clamp(0.0, 1.0),
    )
}

/// Il passo della notte da cui in cielo c'è la luna: prima finisce di tramontare il sole.
pub const MOONRISE: usize = 4;

/// I colori del cielo per ogni momento di [`moments`]. Luna e stelle nascono del colore del cielo che
/// hanno dietro, e si accendono fino alla notte piena.
#[must_use]
pub fn heavens() -> Vec<Heaven> {
    moments()
        .into_iter()
        .enumerate()
        .map(|(index, moment)| {
            let behind = mix(moment.zenith, moment.middle, 0.4);
            let night = index.saturating_sub(DAY_STEPS);
            if night < MOONRISE {
                #[allow(clippy::cast_precision_loss)]
                let progress = index.min(DAY_STEPS) as f32 / DAY_STEPS as f32;
                return Heaven {
                    disc: sun(progress),
                    rim: rays(progress),
                    star: behind,
                };
            }
            #[allow(clippy::cast_precision_loss)]
            let lit = (night - MOONRISE) as f32 / (NIGHT_STEPS - MOONRISE) as f32;
            Heaven {
                disc: mix(behind, oklch(0.94, 0.06, 95.0), lit),
                rim: mix(behind, oklch(0.8, 0.07, 85.0), lit),
                star: mix(behind, oklch(0.9, 0.04, 95.0), lit),
            }
        })
        .collect()
}

fn mix_daylight(from: Daylight, to: Daylight, amount: f32) -> Daylight {
    Daylight {
        zenith: mix(from.zenith, to.zenith, amount),
        middle: mix(from.middle, to.middle, amount),
        horizon: mix(from.horizon, to.horizon, amount),
        light: mix(from.light, to.light, amount),
    }
}

/// I momenti della giornata del gioco, `SKY` e `LIGHT` di `daylight.rs`: il mattino, il giorno, il
/// pomeriggio, il tramonto, la sera.
fn keys() -> [(f32, Daylight); 5] {
    let day = |zenith, middle, horizon, light| Daylight {
        zenith,
        middle,
        horizon,
        light,
    };
    [
        (
            0.0,
            day(
                oklch(0.66, 0.1, 250.0),
                oklch(0.8, 0.08, 310.0),
                oklch(0.88, 0.08, 15.0),
                oklch(0.97, 0.03, 350.0),
            ),
        ),
        (
            0.3,
            day(
                oklch(0.6, 0.13, 245.0),
                oklch(0.78, 0.09, 232.0),
                oklch(0.93, 0.04, 210.0),
                oklch(1.0, 0.0, 0.0),
            ),
        ),
        (
            0.65,
            day(
                oklch(0.58, 0.12, 255.0),
                oklch(0.8, 0.07, 230.0),
                oklch(0.92, 0.09, 85.0),
                oklch(0.98, 0.04, 85.0),
            ),
        ),
        (
            0.88,
            day(
                oklch(0.45, 0.12, 285.0),
                oklch(0.68, 0.14, 15.0),
                oklch(0.83, 0.15, 60.0),
                oklch(0.9, 0.09, 55.0),
            ),
        ),
        (
            1.0,
            day(
                oklch(0.33, 0.1, 285.0),
                oklch(0.5, 0.13, 330.0),
                oklch(0.68, 0.15, 35.0),
                oklch(0.78, 0.08, 20.0),
            ),
        ),
    ]
}

/// La notte del gioco, `NIGHT_SKY` e `NIGHT_LIGHT`.
fn night() -> Daylight {
    Daylight {
        zenith: oklch(0.17, 0.05, 270.0),
        middle: oklch(0.23, 0.07, 272.0),
        horizon: oklch(0.32, 0.08, 285.0),
        light: oklch(0.55, 0.07, 270.0),
    }
}

/// La luce al punto `progress` della giornata, da 0 a 1, scurita dalla notte di `darkness`.
#[must_use]
pub fn daylight(progress: f32, darkness: f32) -> Daylight {
    let keys = keys();
    let next = keys
        .iter()
        .position(|(at, _)| *at > progress)
        .unwrap_or(keys.len() - 1)
        .max(1);
    let (from_at, from) = keys[next - 1];
    let (to_at, to) = keys[next];
    let amount = ((progress - from_at) / (to_at - from_at)).clamp(0.0, 1.0);
    mix_daylight(mix_daylight(from, to, amount), night(), darkness)
}

/// I passi della giornata sull'Amiga: la strada verso il letto in [`DAY_STEPS`] parti, poi la
/// notte che scende in [`NIGHT_STEPS`].
pub const DAY_STEPS: usize = 32;
pub const NIGHT_STEPS: usize = 8;

/// Tutti i momenti, dal mattino alla notte piena: [`DAY_STEPS`] + 1 di giorno, poi la notte.
#[must_use]
pub fn moments() -> Vec<Daylight> {
    #[allow(clippy::cast_precision_loss)]
    let day = (0..=DAY_STEPS).map(|step| daylight(step as f32 / DAY_STEPS as f32, 0.0));
    #[allow(clippy::cast_precision_loss)]
    let night = (1..=NIGHT_STEPS).map(|step| daylight(1.0, step as f32 / NIGHT_STEPS as f32));
    day.chain(night).collect()
}

#[cfg(test)]
mod tests;
