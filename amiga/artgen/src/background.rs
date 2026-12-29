//! Lo sfondo a fasce dell'Amiga, dai piani della spiaggia del gioco (ADR 0033).
//!
//! I piani si sovrappongono, dal più lontano al più vicino, con la foschia della distanza. Ogni riga
//! dello schermo scorre poi a una velocità sola, quella del piano che ci si vede di più: le righe
//! dello stesso piano fanno una fascia, e il copper le fa scorrere ognuna per conto suo.

use crate::Colour;

/// Un piano dello sfondo, già rasterizzato alla misura dell'Amiga.
#[derive(Debug, Clone, PartialEq)]
pub struct Plane {
    /// La riga dello schermo della sua cima; può essere sopra lo schermo.
    pub top: i32,
    /// Il disegno, largo quanto lo sfondo, con il canale alfa.
    pub image: crate::Image,
    /// Quanto prende il colore dell'orizzonte, da 0 a 1.
    pub haze: f32,
}

/// Il risultato della sovrapposizione: per ogni punto il colore e il piano che lo dà, o niente
/// dove si vede il cielo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Composite {
    pub width: usize,
    pub height: usize,
    pub points: Vec<Option<(Colour, usize)>>,
}

/// Mescola `from` e `to`: `amount` 0 è `from`, 1 è `to`.
#[must_use]
pub fn blend(from: Colour, to: Colour, amount: f32) -> Colour {
    let mix = |shift: u32| {
        let a = f32::from(u8::try_from(from >> shift & 0xFF).unwrap_or(0));
        let b = f32::from(u8::try_from(to >> shift & 0xFF).unwrap_or(0));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let value = (a + (b - a) * amount).round().clamp(0.0, 255.0) as u32;
        value << shift
    };
    mix(16) | mix(8) | mix(0)
}

/// Sovrappone i piani `planes`, dal primo, il più lontano, all'ultimo, su uno schermo `width` ×
/// `height` il cui cielo nella riga `line` è `sky(line)`. Un punto è del piano più vicino che lo
/// copre per almeno metà; i bordi sfumati si mescolano con quello che c'è sotto.
#[must_use]
pub fn compose(
    planes: &[Plane],
    width: usize,
    height: usize,
    horizon: Colour,
    sky: impl Fn(usize) -> Colour,
) -> Composite {
    let mut points = vec![None; width * height];
    for (index, plane) in planes.iter().enumerate() {
        for row in 0..plane.image.height {
            let Ok(line) = usize::try_from(plane.top + i32::try_from(row).unwrap_or(0)) else {
                continue;
            };
            if line >= height {
                continue;
            }
            for x in 0..width.min(plane.image.width) {
                let [r, g, b, a] = plane.image.pixels[row * plane.image.width + x];
                if a == 0 {
                    continue;
                }
                let colour = blend(
                    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b),
                    horizon,
                    plane.haze,
                );
                let at = line * width + x;
                let below = points[at].map_or_else(|| sky(line), |(colour, _)| colour);
                let alpha = f32::from(a) / 255.0;
                let mixed = blend(below, colour, alpha);
                points[at] = if a >= 128 {
                    Some((mixed, index))
                } else {
                    points[at].map(|(_, owner)| (mixed, owner))
                };
            }
        }
    }
    Composite {
        width,
        height,
        points,
    }
}

/// Le fasce: per ogni riga il piano che ci si vede di più, e le righe di seguito con lo stesso
/// piano insieme. Le righe di solo cielo vanno con la fascia sopra; una fascia più corta di
/// `shortest` righe si unisce a quella prima. Restituisce la prima riga e il piano di ogni fascia.
#[must_use]
pub fn bands(composite: &Composite, planes: usize, shortest: usize) -> Vec<(usize, usize)> {
    let mut owners = Vec::with_capacity(composite.height);
    for line in 0..composite.height {
        let mut counts = vec![0usize; planes];
        for (_, owner) in composite.points[line * composite.width..(line + 1) * composite.width]
            .iter()
            .flatten()
        {
            counts[*owner] += 1;
        }
        let best = (0..planes).max_by_key(|&plane| (counts[plane], plane));
        owners.push(best.filter(|&plane| counts[plane] > 0));
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (line, owner) in owners.into_iter().enumerate() {
        let Some(owner) = owner else { continue };
        match out.last() {
            Some(&(_, last)) if last == owner => {}
            _ => out.push((line, owner)),
        }
    }
    // Le fasce troppo corte vanno con quella prima, poi si riuniscono le uguali vicine.
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (index, &(line, owner)) in out.iter().enumerate() {
        let end = out.get(index + 1).map_or(composite.height, |next| next.0);
        if end - line < shortest && !merged.is_empty() {
            continue;
        }
        match merged.last() {
            Some(&(_, last)) if last == owner => {}
            _ => merged.push((line, owner)),
        }
    }
    if let Some(first) = merged.first_mut() {
        first.0 = 0;
    }
    merged
}

/// I `most` colori che rappresentano meglio `counts`, con il metodo dei k-medi: si parte dai colori
/// più lontani fra loro tra i più usati e si aggiustano finché non cambiano più. Ordinati.
#[must_use]
pub fn quantize(counts: &[(Colour, u64)], most: usize) -> Vec<Colour> {
    let channel = |colour: Colour, shift: u32| f64::from(colour >> shift & 0xFF);
    let mut sorted = counts.to_vec();
    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    if sorted.len() <= most {
        let mut colours: Vec<Colour> = sorted.into_iter().map(|(colour, _)| colour).collect();
        colours.sort_unstable();
        return colours;
    }
    let mut centres: Vec<Colour> = vec![sorted[0].0];
    while centres.len() < most {
        let farthest = sorted
            .iter()
            .max_by_key(|(colour, count)| {
                let near = centres
                    .iter()
                    .map(|centre| crate::distance(*centre, *colour))
                    .min()
                    .unwrap_or(0);
                (
                    u64::try_from(near).unwrap_or(0) * (1 + u64::from(count.ilog2())),
                    *colour,
                )
            })
            .map_or(0, |(colour, _)| *colour);
        centres.push(farthest);
    }
    for _ in 0..32 {
        let mut sums = vec![[0f64; 4]; centres.len()];
        for &(colour, count) in &sorted {
            let index = crate::nearest(&centres, colour);
            #[allow(clippy::cast_precision_loss)]
            let weight = count as f64;
            sums[index][0] += channel(colour, 16) * weight;
            sums[index][1] += channel(colour, 8) * weight;
            sums[index][2] += channel(colour, 0) * weight;
            sums[index][3] += weight;
        }
        let next: Vec<Colour> = sums
            .iter()
            .zip(&centres)
            .map(|(sum, old)| {
                if sum[3] == 0.0 {
                    return *old;
                }
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let mean = |i: usize| (sum[i] / sum[3]).round() as u32;
                mean(0) << 16 | mean(1) << 8 | mean(2)
            })
            .collect();
        if next == centres {
            break;
        }
        centres = next;
    }
    centres.sort_unstable();
    centres.dedup();
    centres
}

/// Il piano `image` ridotto a `tones` toni piatti, con i bordi pieni: ogni punto coperto almeno
/// per metà diventa opaco, gli altri spariscono. Così le sfumature dell'SVG non diventano gradini
/// (banding) e i bordi sfumati non lasciano aloni di colori in mezzo (guida alla pixel art,
/// sezione 6).
pub fn posterize(image: &mut crate::Image, tones: usize) {
    let rgb = |[r, g, b, _]: [u8; 4]| u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b);
    let mut counts: Vec<(Colour, u64)> = image
        .pixels
        .iter()
        .filter(|pixel| pixel[3] >= 128)
        .map(|pixel| (rgb(*pixel), 1))
        .collect();
    counts.sort_unstable();
    counts.dedup_by(|next, kept| {
        let same = next.0 == kept.0;
        if same {
            kept.1 += next.1;
        }
        same
    });
    let palette = quantize(&counts, tones);
    for pixel in &mut image.pixels {
        if pixel[3] < 128 {
            *pixel = [0; 4];
            continue;
        }
        let colour = palette[crate::nearest(&palette, rgb(*pixel))];
        #[allow(clippy::cast_possible_truncation)]
        let channel = |shift: u32| (colour >> shift & 0xFF) as u8;
        *pixel = [channel(16), channel(8), channel(0), 255];
    }
}

/// I bitplane, uno dopo l'altro, di un disegno `width` × `height` dato come indici: il colore
/// `index + 1` di ogni punto, 0 dove non c'è niente. `width` è un multiplo di 8.
#[must_use]
pub fn planar_bytes(
    points: &[Option<usize>],
    width: usize,
    height: usize,
    planes: usize,
) -> Vec<u8> {
    let row_bytes = width / 8;
    let mut out = vec![0u8; row_bytes * height * planes];
    for y in 0..height {
        for x in 0..width {
            let Some(index) = points[y * width + x] else {
                continue;
            };
            let colour = index + 1;
            for plane in 0..planes {
                if colour >> plane & 1 == 1 {
                    out[plane * row_bytes * height + y * row_bytes + x / 8] |= 0x80 >> (x % 8);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
