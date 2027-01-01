//! Dai disegni in `amiga/art` a disegni a caratteri e bitplane per l'Amiga.

pub mod background;
pub mod creatures;
pub mod dinoshark;
pub mod dither;
pub mod ground;
pub mod light;
pub mod lint;

use std::fmt::Write as _;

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
