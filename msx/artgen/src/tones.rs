//! Più toni ai personaggi e ai cibi (ADR 0079): i disegni vengono dall'Amiga, dove dividono in tanti gli stessi 15
//! colori. Ogni tinta piatta diventa una scala dalla luce, in alto a sinistra, all'ombra; i contorni restano.

use std::collections::BTreeMap;

use dinoshark_amiga_artgen::background::quantize;
use dinoshark_amiga_artgen::{distance, nearest};
use dinoshark_amiga_beach::light::mix;

use crate::shade::blend;

/// Un disegno in colori veri, con niente dov'è trasparente.
pub type Painted = Vec<Vec<Option<u32>>>;
/// I colori di un gruppo di sprite: 16, e il primo è trasparente.
pub const SET: usize = 15;

/// Una tinta con almeno questi punti per quadro ha cinque toni, o tre.
const WIDE: usize = 60;
const SMALL: usize = 14;

/// Quanto pesa ogni cosa nella luce di un punto, in centesimi: la metà, la posizione nella figura, di lato e in
/// altezza, e il bordo vicino.
const MIDDLE: i32 = 50;
const ACROSS: i32 = 16;
const DOWN: i32 = 34;
const LIT_EDGE: i32 = -22;
const DARK_EDGE: i32 = 25;

/// I quadri di un'animazione con i toni in più, al più `most` per tinta. `colours` sono quelli dei numeri nei
/// disegni, dall'1.
#[must_use]
pub fn paint(frames: &[Vec<Vec<u8>>], colours: &[u32; SET], most: usize) -> Vec<Painted> {
    let mut areas = BTreeMap::<u8, usize>::new();
    for code in frames.iter().flatten().flatten() {
        *areas.entry(*code).or_default() += 1;
    }
    let scales: Vec<Vec<u32>> = (1..)
        .zip(colours)
        .map(|(code, colour)| {
            let area = areas.get(&code).map_or(0, |points| points / frames.len());
            scale(*colour, area, most)
        })
        .collect();
    frames.iter().map(|frame| light(frame, &scales)).collect()
}

fn channels(colour: u32) -> [i32; 3] {
    [16, 8, 0].map(|shift| (colour >> shift & 0xFF).cast_signed())
}

/// Se è il colore dei contorni.
fn is_outline(colour: u32) -> bool {
    channels(colour).iter().sum::<i32>() < 200
}

/// I toni di `colour`, dalla luce all'ombra, per una tinta di `area` punti. La luce è calda e l'ombra fredda,
/// ognuna a modo suo per ogni tinta.
fn scale(colour: u32, area: usize, most: usize) -> Vec<u32> {
    let [red, green, blue] = channels(colour);
    let tones = match area {
        WIDE.. => 5,
        SMALL.. => 3,
        _ => 1,
    }
    .min(most);
    if tones == 1 || is_outline(colour) {
        return vec![colour];
    }
    let (lit, dim) = if red.min(green).min(blue) > 200 {
        (0xFF_FFFF, 0xA4_BCE4)
    } else if red > 220 && green > 180 {
        (0xFF_FAC0, 0xD8_6818)
    } else if green < 80 && red * 2 > blue * 3 {
        (0xFF_8060, 0x58_1048)
    } else if green > red && green > blue {
        (0xC8_F878, 0x1C_5048)
    } else if blue > green && red > green {
        (0xE4_A4FF, 0x34_1464)
    } else if blue > red && red + green + blue < 360 {
        (0x6C_A4E8, 0x18_2458)
    } else if blue > red {
        (0xE0_FAFF, 0x30_5C9C)
    } else {
        (0xFF_E890, 0x98_2048)
    };
    let (first, last) = (mix(colour, lit, 120), mix(colour, dim, 110));
    let half = tones / 2;
    (0..tones)
        .map(|tone| {
            if tone <= half {
                blend(first, colour, tone, half + 1)
            } else {
                blend(colour, last, tone - half, half + 1)
            }
        })
        .collect()
}

fn light(frame: &[Vec<u8>], scales: &[Vec<u32>]) -> Painted {
    let colour = |code: u8| {
        let scale = scales.get(usize::from(code).checked_sub(1)?)?;
        scale.get(scale.len() / 2).copied()
    };
    let body = |x: i32, y: i32| {
        let row = usize::try_from(y).ok().and_then(|y| frame.get(y));
        let code = row.and_then(|row| row.get(usize::try_from(x).ok()?));
        code.and_then(|code| colour(*code))
            .is_some_and(|colour| !is_outline(colour))
    };
    let points: Vec<(i32, i32)> = (0..)
        .zip(frame)
        .flat_map(|(y, row)| (0..).zip(row).map(move |(x, _)| (x, y)))
        .filter(|(x, y)| body(*x, *y))
        .collect();
    let many = i32::try_from(points.len()).unwrap_or(1).max(1);
    let span = |of: fn(&(i32, i32)) -> i32| {
        let low = points.iter().map(of).min().unwrap_or(0);
        let high = points.iter().map(of).max().unwrap_or(0);
        (
            points.iter().map(of).sum::<i32>() / many,
            (high - low) / 2 + 1,
        )
    };
    let ((middle_x, wide), (middle_y, high)) = (span(|point| point.0), span(|point| point.1));
    (0..)
        .zip(frame)
        .map(|(y, row)| {
            (0..)
                .zip(row)
                .map(|(x, code)| {
                    let scale = scales.get(usize::from(*code).checked_sub(1)?)?;
                    let edge =
                        |dx: i32, dy: i32| (1..3).any(|far| !body(x + dx * far, y + dy * far));
                    let mut dark =
                        MIDDLE + ACROSS * (x - middle_x) / wide + DOWN * (y - middle_y) / high;
                    dark += if edge(0, -1) || edge(-1, 0) {
                        LIT_EDGE
                    } else {
                        0
                    };
                    dark += if edge(0, 1) || edge(1, 0) {
                        DARK_EDGE
                    } else {
                        0
                    };
                    let tones = i32::try_from(scale.len()).unwrap_or(1);
                    let tone = (dark * tones / 100).clamp(0, tones - 1);
                    scale.get(usize::try_from(tone).unwrap_or(0)).copied()
                })
                .collect()
        })
        .collect()
}

/// Quante volte ogni colore compare in `drawings`.
fn counts<'a>(drawings: impl IntoIterator<Item = &'a Painted>) -> Vec<(u32, u64)> {
    let mut counts = BTreeMap::<u32, u64>::new();
    for colour in drawings.into_iter().flatten().flatten().flatten() {
        *counts.entry(*colour).or_default() += 1;
    }
    counts.into_iter().collect()
}

/// I `most` colori che bastano a `drawings`.
#[must_use]
pub fn palette<'a>(drawings: impl IntoIterator<Item = &'a Painted>, most: usize) -> Vec<u32> {
    quantize(&counts(drawings), most)
}

/// I numeri dei colori di `drawing` nel gruppo `palette`, che comincia dal posto `first`; 0 dov'è trasparente.
#[must_use]
pub fn codes(drawing: &Painted, palette: &[u32], first: usize) -> Vec<Vec<u8>> {
    let code = |colour: &Option<u32>| {
        colour.map_or(0, |colour| {
            u8::try_from(nearest(palette, colour) + first).unwrap_or(0)
        })
    };
    drawing
        .iter()
        .map(|row| row.iter().map(code).collect())
        .collect()
}

fn error(drawings: &[Painted], palette: &[u32]) -> i64 {
    let far = |(colour, points): (u32, u64)| {
        let near = palette.get(nearest(palette, colour)).copied();
        let far = near.map_or(0, |near| distance(near, colour));
        i64::from(far) * i64::try_from(points).unwrap_or(0)
    };
    counts(drawings).into_iter().map(far).sum()
}

/// Divide le animazioni `items` in due gruppi di colori: restituisce i colori dei gruppi e quale usa ognuna. Si
/// parte dalle due che si somigliano meno, e ognuna va dove perde meno finché nessuna si sposta.
#[must_use]
pub fn split(items: &[Vec<Painted>]) -> ([Vec<u32>; 2], Vec<usize>) {
    let own: Vec<Vec<u32>> = items.iter().map(|item| palette(item, SET)).collect();
    let apart = |a: usize, b: usize| error(&items[a], &own[b]) + error(&items[b], &own[a]);
    let pairs = (0..items.len()).flat_map(|a| (0..a).map(move |b| (b, a)));
    let (first, second) = pairs.max_by_key(|(a, b)| apart(*a, *b)).unwrap_or((0, 0));
    let mut palettes = [first, second].map(|one| own.get(one).cloned().unwrap_or_default());
    let mut places = Vec::new();
    for _ in 0..32 {
        let next: Vec<usize> = items
            .iter()
            .map(|item| usize::from(error(item, &palettes[1]) < error(item, &palettes[0])))
            .collect();
        if next == places {
            break;
        }
        places = next;
        palettes = [0, 1].map(|group| {
            let mine = items
                .iter()
                .zip(&places)
                .filter(|(_, place)| **place == group);
            palette(mine.flat_map(|(item, _)| item), SET)
        });
    }
    (palettes, places)
}
