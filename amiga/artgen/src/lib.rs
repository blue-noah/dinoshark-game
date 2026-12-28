//! Da un disegno SVG rasterizzato a un disegno a caratteri per gli sprite dell'Amiga.
//!
//! `ImageMagick` rasterizza l'SVG a [`SUPERSAMPLE`] volte la misura finale. Ogni punto finale guarda
//! il suo quadrato di punti grandi, porta ognuno al colore dichiarato nell'SVG più vicino e prende
//! quello che compare più spesso: così i bordi restano netti, senza le sfumature dell'antialias,
//! che un'Amiga con pochi colori non saprebbe mostrare.

pub mod background;
pub mod ground;
pub mod light;
pub mod polish;

use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Quante volte più grande, per lato, si rasterizza il disegno.
pub const SUPERSAMPLE: usize = 8;

/// Un colore a 24 bit, `0xRRGGBB`.
pub type Colour = u32;

/// Un'immagine con il canale alfa, una riga dopo l'altra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[u8; 4]>,
}

/// Legge un'immagine PAM (`P7`) a 8 bit, con o senza alfa: quella che scrive `magick ... PAM:-`.
///
/// # Errors
///
/// Se l'intestazione manca, non è a 8 bit o i dati sono troppo corti.
pub fn parse_pam(bytes: &[u8]) -> Result<Image, String> {
    let end = b"ENDHDR\n";
    let header_end = bytes
        .windows(end.len())
        .position(|window| window == end)
        .ok_or("manca ENDHDR")?;
    let header = std::str::from_utf8(&bytes[..header_end]).map_err(|error| error.to_string())?;
    if !header.starts_with("P7\n") {
        return Err("non è un PAM".into());
    }
    let field = |name: &str| -> Result<usize, String> {
        header
            .lines()
            .find_map(|line| line.strip_prefix(name)?.trim().parse().ok())
            .ok_or_else(|| format!("manca {name}"))
    };
    let (width, height, depth) = (field("WIDTH ")?, field("HEIGHT ")?, field("DEPTH ")?);
    if field("MAXVAL ")? != 255 || !(3..=4).contains(&depth) {
        return Err("serve un PAM RGB o RGBA a 8 bit".into());
    }
    let data = &bytes[header_end + end.len()..];
    if data.len() < width * height * depth {
        return Err("dati troppo corti".into());
    }
    let pixels = data
        .chunks_exact(depth)
        .take(width * height)
        .map(|point| {
            [
                point[0],
                point[1],
                point[2],
                point.get(3).copied().unwrap_or(255),
            ]
        })
        .collect();
    Ok(Image {
        width,
        height,
        pixels,
    })
}

/// I colori `#rrggbb` che l'SVG dichiara, in ordine e senza ripetizioni.
#[must_use]
pub fn declared_colours(svg: &str) -> Vec<Colour> {
    let found: BTreeSet<Colour> = svg
        .match_indices('#')
        .filter_map(|(at, _)| {
            let digits = svg.get(at + 1..at + 7)?;
            let after = svg[at + 7..].chars().next();
            let whole = after.is_none_or(|next| !next.is_ascii_hexdigit());
            (whole && digits.chars().all(|digit| digit.is_ascii_hexdigit()))
                .then(|| Colour::from_str_radix(digits, 16).ok())
                .flatten()
        })
        .collect();
    found.into_iter().collect()
}

fn channels(colour: Colour) -> [i32; 3] {
    [16, 8, 0].map(|shift| i32::try_from(colour >> shift & 0xFF).unwrap_or(0))
}

/// Quanto sono lontani due colori: la somma dei quadrati delle differenze, canale per canale.
#[must_use]
pub fn distance(a: Colour, b: Colour) -> i32 {
    channels(a)
        .iter()
        .zip(channels(b))
        .map(|(x, y)| (x - y) * (x - y))
        .sum()
}

/// Il colore di `palette` più vicino a `colour`, come indice.
#[must_use]
pub fn nearest(palette: &[Colour], colour: Colour) -> usize {
    (0..palette.len())
        .min_by_key(|&index| distance(palette[index], colour))
        .unwrap_or(0)
}

/// Il disegno `width` × `height` dall'immagine grande `image`: per ogni punto l'indice in
/// `palette` del colore più presente nel suo quadrato, o `None` se più della metà è trasparente.
#[must_use]
pub fn reduce(
    image: &Image,
    width: usize,
    height: usize,
    palette: &[Colour],
) -> Vec<Option<usize>> {
    let (cell_x, cell_y) = (image.width / width, image.height / height);
    let mut points = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let mut counts = vec![0usize; palette.len()];
            let mut clear = 0;
            for big_y in y * cell_y..(y + 1) * cell_y {
                for big_x in x * cell_x..(x + 1) * cell_x {
                    let [red, green, blue, alpha] = image.pixels[big_y * image.width + big_x];
                    if alpha < 128 {
                        clear += 1;
                    } else {
                        let colour =
                            Colour::from(red) << 16 | Colour::from(green) << 8 | Colour::from(blue);
                        counts[nearest(palette, colour)] += 1;
                    }
                }
            }
            let most = (0..palette.len()).max_by_key(|&index| (counts[index], usize::MAX - index));
            points.push((2 * clear <= cell_x * cell_y).then_some(most).flatten());
        }
    }
    points
}

/// Tiene solo `keep` colori del disegno `points`: quelli che, presi al posto degli altri, cambiano
/// meno i punti, contando per ogni punto quanto è lontano il colore che lo sostituisce. Gli altri
/// punti passano al più vicino dei tenuti. Restituisce i colori tenuti, dal più usato, e il disegno
/// con i nuovi indici.
#[must_use]
pub fn keep_closest(
    points: &[Option<usize>],
    palette: &[Colour],
    keep: usize,
) -> (Vec<Colour>, Vec<Option<usize>>) {
    let mut counts = vec![0u64; palette.len()];
    for index in points.iter().flatten() {
        counts[*index] += 1;
    }
    let used: Vec<usize> = (0..palette.len())
        .filter(|&index| counts[index] > 0)
        .collect();
    let cost = |kept: &[usize]| -> u64 {
        used.iter()
            .map(|&index| {
                let closest = kept
                    .iter()
                    .map(|&other| distance(palette[index], palette[other]))
                    .min()
                    .unwrap_or(0);
                counts[index] * u64::from(closest.unsigned_abs())
            })
            .sum()
    };
    let mut best: Vec<usize> = used.iter().copied().take(keep).collect();
    for mask in 0u32..1 << used.len() {
        if mask.count_ones() as usize != keep.min(used.len()) {
            continue;
        }
        let kept: Vec<usize> = (0..used.len())
            .filter(|bit| mask >> bit & 1 == 1)
            .map(|bit| used[bit])
            .collect();
        if cost(&kept) < cost(&best) {
            best = kept;
        }
    }
    best.sort_by_key(|&index| (u64::MAX - counts[index], index));
    let colours: Vec<Colour> = best.iter().map(|&index| palette[index]).collect();
    let remapped = points
        .iter()
        .map(|point| point.map(|index| nearest(&colours, palette[index])))
        .collect();
    (colours, remapped)
}

/// I simboli dei disegni: `.` è il trasparente, poi uno per colore, fino al 63. Fino al 15 sono le
/// cifre esadecimali.
pub const ALPHABET: &str = ".123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ#@";

/// Il disegno a righe di caratteri: `.` per il trasparente, poi `1`, `2`, ... per i colori, con i
/// simboli di [`ALPHABET`].
#[must_use]
pub fn rows(points: &[Option<usize>], width: usize) -> Vec<String> {
    let symbols: Vec<char> = ALPHABET.chars().collect();
    points
        .chunks(width)
        .map(|row| {
            row.iter()
                .map(|point| {
                    point.map_or('.', |index| symbols.get(index + 1).copied().unwrap_or('?'))
                })
                .collect()
        })
        .collect()
}

/// Riduce i colori `counts`, ognuno con i punti che lo usano, a `most`: toglie ogni volta il
/// colore che costa meno passare al più vicino tra quelli che restano, contando i suoi punti, e gli
/// lascia i suoi punti. Restituisce i colori rimasti, in ordine.
#[must_use]
pub fn merge_colours(counts: &[(Colour, u64)], most: usize) -> Vec<Colour> {
    let mut left: Vec<(Colour, u64)> = counts.to_vec();
    left.sort_unstable();
    left.dedup_by(|a, b| {
        let same = a.0 == b.0;
        if same {
            b.1 += a.1;
        }
        same
    });
    while left.len() > most.max(1) {
        let closest = |index: usize| {
            (0..left.len())
                .filter(|&other| other != index)
                .min_by_key(|&other| (distance(left[index].0, left[other].0), other))
                .unwrap_or(index)
        };
        let cost = |index: usize| {
            left[index].1
                * u64::from(distance(left[index].0, left[closest(index)].0).unsigned_abs())
        };
        let Some(gone) = (0..left.len()).min_by_key(|&index| (cost(index), index)) else {
            break;
        };
        let heir = closest(gone);
        left[heir].1 += left[gone].1;
        left.remove(gone);
    }
    left.into_iter().map(|(colour, _)| colour).collect()
}

/// Una costante Rust con le righe del disegno.
#[must_use]
pub fn drawing_const(name: &str, comment: &str, rows: &[String]) -> String {
    let mut out = format!(
        "/// {comment}\npub const {name}: [&str; {}] = [\n",
        rows.len()
    );
    for row in rows {
        let _ = writeln!(out, "    \"{row}\",");
    }
    out.push_str("];\n");
    out
}

/// Una costante Rust con i colori, a 24 bit.
#[must_use]
pub fn colours_const(name: &str, comment: &str, colours: &[Colour]) -> String {
    let list: Vec<String> = colours
        .iter()
        .map(|colour| format!("0x{:02X}_{:04X}", colour >> 16, colour & 0xFFFF))
        .collect();
    format!(
        "/// {comment}\npub const {name}: [u32; {}] = [{}];\n",
        colours.len(),
        list.join(", ")
    )
}

#[cfg(test)]
mod tests;
