//! La luce della giornata sull'Amiga (ADR 0034): il cielo, e i colori del livello, dello sfondo e
//! degli sprite tinti dalla luce del momento, come nel gioco.
//!
//! I momenti li calcola `artgen` in Oklab; qui si mescolano e si moltiplicano solo numeri interi,
//! che il 68020 senza virgola mobile fa in fretta.

use dinoshark_core::Fixed;

use crate::SCREEN_HEIGHT;
use crate::art::{Backcloth, MOMENTS, Moment};

/// I passi della strada verso il letto: i primi `DAY_STEPS + 1` momenti, poi la notte.
pub const DAY_STEPS: usize = 32;
/// Il primo momento, come indice in [`MOMENTS`], con i colori della luna e non più del sole: `MOONRISE`
/// di `artgen`.
pub const MOONRISE: usize = DAY_STEPS + 4;
/// I quadri dopo la fine della giornata in cui la notte scende tutta: metà del sonno, come nel gioco.
pub const NIGHT_FALL: u32 = 75;

/// Il rosso e il blu di un colore.
const SIDES: u32 = 0xFF_00FF;

/// Mescola `from` e `to` canale per canale: `amount` 0 è `from`, 256 è `to`.
#[must_use]
pub fn mix(from: u32, to: u32, amount: u32) -> u32 {
    // Rosso e blu insieme: tra i due c'è un byte libero, e i prodotti ci stanno.
    let amount = amount.min(256);
    let rest = 256 - amount;
    let sides = (from & SIDES) * rest + (to & SIDES) * amount + 0x80_0080;
    let middle = (from >> 8 & 0xFF) * rest + (to >> 8 & 0xFF) * amount + 0x80;
    sides >> 8 & SIDES | middle & 0xFF00
}

/// Il colore `colour` illuminato dalla luce `light`: canale per canale, come fa il gioco quando
/// tinge un disegno.
#[must_use]
pub fn tint(colour: u32, light: u32) -> u32 {
    let red = (colour >> 16 & 0xFF) * ((light >> 16 & 0xFF) + 1);
    let green = (colour >> 8 & 0xFF) * ((light >> 8 & 0xFF) + 1);
    let blue = (colour & 0xFF) * ((light & 0xFF) + 1);
    (red & 0xFF00) << 8 | green & 0xFF00 | blue >> 8
}

/// I tre tratti del cielo: da quello in cima a quello di metà, poi fino all'orizzonte, e sotto
/// resta quello dell'orizzonte. Ognuno è la riga dove comincia, dove finisce e i due colori.
fn stretches(cloth: &Backcloth, moment: Moment) -> [(i32, i32, u32, u32); 3] {
    let (middle, horizon) = (cloth.middle, cloth.horizon);
    [
        (0, middle, moment.zenith, moment.middle),
        (middle, horizon, moment.middle, moment.horizon),
        (horizon, SCREEN_HEIGHT, moment.horizon, moment.horizon),
    ]
}

/// Ogni canale di una sfumatura di `lines` righe da `from` a `to`, a 16 bit dopo la virgola:
/// dove parte e quanto cresce a ogni riga.
fn steps(from: u32, to: u32, lines: i32) -> [(i32, i32); 3] {
    [16, 8, 0].map(|shift| {
        let start = (from >> shift & 0xFF).cast_signed();
        let end = (to >> shift & 0xFF).cast_signed();
        (start << 16, ((end - start) << 16) / lines.max(1))
    })
}

/// Il colore dei tre canali a 16 bit dopo la virgola, arrotondati.
fn colour(channels: [(i32, i32); 3]) -> u32 {
    channels.into_iter().fold(0, |out, (value, _)| {
        out << 8 | ((value + 0x8000) >> 16).clamp(0, 255).cast_unsigned()
    })
}

/// Il cielo di `cloth` nella riga `line` dello schermo, da 0 in cima.
#[must_use]
pub fn sky(cloth: &Backcloth, moment: Moment, line: i32) -> u32 {
    let (from, to, start, end) = stretches(cloth, moment)
        .into_iter()
        .find(|(_, to, _, _)| line < *to)
        .unwrap_or((cloth.horizon, SCREEN_HEIGHT, moment.horizon, moment.horizon));
    let channels =
        steps(start, end, to - from).map(|(value, step)| (value + (line - from) * step, step));
    colour(channels)
}

/// Il cielo delle righe `lines` dello schermo, dall'alto: come [`sky`], ma dà a `put` i colori già nelle
/// due metà da 12 bit dei registri. Dopo la prima riga di ogni tratto fa solo somme: le righe sono tante, e
/// scritto così il 68020 lo fa molto più in fretta che con una catena di iteratori.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn sky_lines(
    cloth: &Backcloth,
    moment: Moment,
    lines: core::ops::Range<i32>,
    mut put: impl FnMut(u16, u16),
) {
    for (from, to, start, end) in stretches(cloth, moment) {
        let first = from.max(lines.start);
        let last = to.min(lines.end);
        if first >= last {
            continue;
        }
        // Mezzo in più, e poi si taglia: è l'arrotondamento. Tra i due colori il canale non esce mai da 0-255.
        let [red, green, blue] = steps(start, end, to - from)
            .map(|(value, step)| (value + (first - from) * step + 0x8000, step));
        let (mut r, mut g, mut b) = (red.0, green.0, blue.0);
        for _ in first..last {
            put(
                (r >> 12 & 0xF00 | g >> 16 & 0xF0 | b >> 20 & 0xF) as u16,
                (r >> 8 & 0xF00 | g >> 12 & 0xF0 | b >> 16 & 0xF) as u16,
            );
            r += red.1;
            g += green.1;
            b += blue.1;
        }
    }
}

/// La luce di un piano che prende `haze` 256esimi del colore dell'orizzonte: più è lontano, più è
/// velato.
#[must_use]
pub fn hazy(moment: Moment, haze: u32) -> u32 {
    mix(moment.light, moment.horizon, haze)
}

/// Il momento, come indice in [`MOMENTS`], con la strada verso il letto a `progress`, da 0 a 1, e
/// `night` quadri dopo la fine della giornata.
#[must_use]
pub fn moment(progress: Fixed, night: u32) -> usize {
    let nights = MOMENTS.len() - 1 - DAY_STEPS;
    if night > 0 {
        let night = usize::try_from(night).unwrap_or(usize::MAX);
        let fall = usize::try_from(NIGHT_FALL).unwrap_or(1);
        let step = night.saturating_mul(nights).div_ceil(fall);
        return DAY_STEPS + step.min(nights);
    }
    let steps = i32::try_from(DAY_STEPS).unwrap_or(0);
    let raw = progress.raw().clamp(0, Fixed::ONE.raw());
    let step = (raw * steps + Fixed::ONE.raw() / 2) / Fixed::ONE.raw();
    usize::try_from(step).unwrap_or(0).min(DAY_STEPS)
}

/// I passi dell'alba, dalla notte al mattino.
pub const DAWN_STEPS: u32 = 8;
/// Il passo dell'alba in cui la luna lascia il posto al sole.
pub const SUNRISE: u32 = 4;

/// Il passo `step` dell'alba: 0 è la notte fonda, [`DAWN_STEPS`] il mattino.
#[must_use]
pub fn dawn(step: u32) -> Moment {
    let (night, morning) = (MOMENTS[MOMENTS.len() - 1], MOMENTS[0]);
    let amount = 256 * step / DAWN_STEPS;
    let moment = Moment {
        zenith: mix(night.zenith, morning.zenith, amount),
        middle: mix(night.middle, morning.middle, amount),
        horizon: mix(night.horizon, morning.horizon, amount),
        light: mix(night.light, morning.light, amount),
        ..night
    };
    // Fino a metà si spengono luna e stelle, poi si accende il sole: in mezzo hanno il colore del cielo.
    let behind = mix(moment.zenith, moment.middle, 102);
    let (seen, shown) = if step <= SUNRISE {
        (night, 256 - 256 * step / SUNRISE)
    } else {
        (morning, 256 * (step - SUNRISE) / (DAWN_STEPS - SUNRISE))
    };
    Moment {
        disc: mix(behind, seen.disc, shown),
        rim: mix(behind, seen.rim, shown),
        star: mix(behind, seen.star, shown),
        ..moment
    }
}

#[cfg(test)]
mod tests;
