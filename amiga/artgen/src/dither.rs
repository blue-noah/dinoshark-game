//! I toni in mezzo tra i colori dello sfondo, mescolando i punti (ADR 0078).
//!
//! Ogni fascia dello sfondo ha 15 colori, e il copper non può cambiarli dentro una forma. Dove il disegno ha
//! una tinta piatta, due colori vicini si alternano in un quadrato di 4 × 4 punti, secondo quanto si è
//! andati dall'uno all'altro.

use std::collections::BTreeMap;

use crate::{Colour, Image};

/// L'ordine dei punti nel quadrato, in sedicesimi.
const ORDER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Il colore del punto `(x, y)` di una sfumatura tra `colours`, a `at` da 0, il primo, a 1, l'ultimo.
#[must_use]
pub fn shade(colours: &[Colour], at: f32, (x, y): (usize, usize)) -> Colour {
    let last = colours.len().saturating_sub(1);
    let order = (f32::from(ORDER[y % 4][x % 4]) + 0.5) / 16.0;
    #[allow(clippy::cast_precision_loss)]
    let place = at.clamp(0.0, 1.0) * last as f32 + order;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let index = place as usize;
    colours.get(index.min(last)).copied().unwrap_or(0)
}

/// I colori delle nuvole nei disegni: il corpo, e la parte bassa in ombra.
const CLOUD: Colour = 0xF7_EED9;
const CLOUD_LOW: Colour = 0xE4_D9D2;
/// La luce e l'ombra che si aggiungono.
const CLOUD_LIT: Colour = 0xFF_FFF6;
const CLOUD_MIDDLE: Colour = 0xED_E3D6;
const CLOUD_DIM: Colour = 0xD3_CCD6;
/// A quanti punti dal bordo in alto il corpo è tutto in ombra, e dove comincia e finisce quella in basso.
const CLOUD_DEPTH: usize = 52;

/// Le nuvole di `image`: la luce gira intorno al bordo in alto, e in basso si spegne.
pub fn clouds(image: &mut Image) {
    let before = image.clone();
    let inside = |x: usize, y: usize| {
        colour(&before, x, y)
            .is_some_and(|one| [CLOUD, CLOUD_LOW, CLOUD_MIDDLE, 0xCD_BDC7].contains(&one))
    };
    repaint(image, |x, y, one| match one {
        CLOUD => {
            let depth = depth(&inside, before.width, (x, y), CLOUD_DEPTH);
            Some(shade(
                &[CLOUD_LIT, CLOUD, CLOUD_MIDDLE],
                ratio(depth, CLOUD_DEPTH),
                (x, y),
            ))
        }
        CLOUD_LOW => {
            let depth = depth(&inside, before.width, (x, y), CLOUD_DEPTH);
            let at = ratio(depth.saturating_sub(8), CLOUD_DEPTH - 8);
            Some(shade(&[CLOUD_LOW, CLOUD_DIM], at, (x, y)))
        }
        _ => None,
    });
}

/// Le colline vicine e quelle lontane, e il colore che prendono nella foschia, in fondo.
const HILLS: [(Colour, Colour); 3] = [
    (0x9B_B5B6, 0xB2_C9C8),
    (0xAE_CCC6, 0xCA_DDD1),
    (0xAF_CDC6, 0xCA_DDD1),
];
/// Le righe tra cui entra la foschia.
const HAZE_LINES: [usize; 2] = [122, 156];

/// Le colline di `image` si perdono nella foschia verso l'acqua.
pub fn hills(image: &mut Image) {
    let [first, last] = HAZE_LINES;
    repaint(image, |x, y, one| {
        let (near, far) = HILLS.into_iter().find(|(near, _)| *near == one)?;
        let at = ratio(y.saturating_sub(first), last - first);
        Some(shade(&[near, far], at, (x, y)))
    });
}

/// I colori di base del mare con la riga in cui ognuno è puro: in mezzo si mescolano.
const SEA: [(usize, Colour); 9] = [
    (157, 0xB9_E3D6),
    (158, 0xAA_DDD3),
    (160, 0x9B_D7D0),
    (164, 0x8C_D1CD),
    (170, 0x79_C9C9),
    (176, 0x67_C0C6),
    (182, 0x5A_B7C1),
    (190, 0x5A_B7C1),
    (206, 0x45_A3B1),
];

/// L'acqua di `image`, dove è del colore di base della sua riga: onde e riflessi restano.
pub fn sea(image: &mut Image, base: &BTreeMap<usize, Colour>) {
    repaint(image, |x, y, one| {
        let (_, water) = base.range(..=y).next_back()?;
        if *water != one {
            return None;
        }
        let after = SEA.iter().position(|(line, _)| *line > y)?;
        let (from, start) = SEA[after.checked_sub(1)?];
        let (to, end) = SEA[after];
        Some(shade(&[start, end], ratio(y - from, to - from), (x, y)))
    });
}

/// Il colore più comune di ogni riga di `image`, dove ce n'è.
#[must_use]
pub fn base_colours(image: &Image) -> BTreeMap<usize, Colour> {
    (0..image.height)
        .filter_map(|y| {
            let mut counts = BTreeMap::<Colour, usize>::new();
            for one in (0..image.width).filter_map(|x| colour(image, x, y)) {
                *counts.entry(one).or_default() += 1;
            }
            let most = counts.into_iter().max_by_key(|(_, points)| *points)?;
            Some((y, most.0))
        })
        .collect()
}

/// La sabbia alla luce, sulla cresta, e quella più giù.
const SAND: Colour = 0xF5_D99A;
const LOW_SAND: Colour = 0xF1_C87F;
const SAND_DEPTH: usize = 22;

/// La sabbia di `image` è più calda scendendo dalla cresta delle dune.
pub fn sand(image: &mut Image, water: &[Colour]) {
    let before = image.clone();
    let inside =
        |x: usize, y: usize| colour(&before, x, y).is_some_and(|one| !water.contains(&one));
    repaint(image, |x, y, one| {
        if one != SAND {
            return None;
        }
        let depth = depth(&inside, before.width, (x, y), SAND_DEPTH);
        Some(shade(&[SAND, LOW_SAND], ratio(depth, SAND_DEPTH), (x, y)))
    });
}

/// Toglie da `counts` i colori di meno di `least` punti: ognuno occuperebbe un posto intero della tavolozza, e
/// quei pochi punti prendono il colore più vicino.
#[must_use]
pub fn common(counts: Vec<(Colour, u64)>, least: u64) -> Vec<(Colour, u64)> {
    counts
        .into_iter()
        .filter(|(_, points)| *points >= least)
        .collect()
}

fn colour(image: &Image, x: usize, y: usize) -> Option<Colour> {
    let [red, green, blue, alpha] = image.pixels[y * image.width + x % image.width];
    (alpha >= 128).then(|| Colour::from(red) << 16 | Colour::from(green) << 8 | Colour::from(blue))
}

/// Cambia i punti di `image` per cui `paint` dà un colore.
fn repaint(image: &mut Image, paint: impl Fn(usize, usize, Colour) -> Option<Colour>) {
    for y in 0..image.height {
        for x in 0..image.width {
            if let Some(new) = colour(image, x, y).and_then(|one| paint(x, y, one)) {
                let [_, red, green, blue] = new.to_be_bytes();
                image.pixels[y * image.width + x] = [red, green, blue, 255];
            }
        }
    }
}

/// Quanto `(x, y)` è lontano dal bordo in alto della forma `inside`, larga `width` e ripetuta, fino a `most`.
fn depth(
    inside: &impl Fn(usize, usize) -> bool,
    width: usize,
    (x, y): (usize, usize),
    most: usize,
) -> usize {
    let mut nearest = most;
    for across in 0..most {
        for side in [x + across, x + width - across] {
            for up in 0..=y {
                let far = (across * across + up * up).isqrt();
                if far >= nearest {
                    break;
                }
                if !inside(side, y - up) {
                    nearest = far;
                    break;
                }
            }
        }
    }
    nearest
}

fn ratio(at: usize, whole: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let ratio = at as f32 / whole.max(1) as f32;
    ratio
}

#[cfg(test)]
mod tests;
