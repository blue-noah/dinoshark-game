//! Gli animaletti: l'opossum, la rana e l'aquila di Sunny Land di ansimuz, di pubblico dominio
//! (ADR 0041, `amiga/art/sunny-land`), alla loro misura, quadro per quadro.
//!
//! Insieme usano 15 colori, proprio quelli di una coppia di sprite agganciati: tutti gli sprite li
//! condividono, dinoshark compreso. La versione demoniaca di ogni animaletto scambia alcuni dei suoi
//! colori con altri della stessa tavolozza.
//!
//! I numeri dei disegni sono i colori di [`PALETTE`], dall'1.

use crate::{Colour, Image};

/// I colori degli sprite: quelli dei tre fogli di Sunny Land, nell'ordine dei loro compiti.
pub const PALETTE: [Colour; 15] = [
    0x32_2C43, // 1 contorno, di tutti
    0x69_3F55, // 2 viola scuro: opossum e aquila
    0xFF_FFFF, // 3 bianco: occhi e denti
    0x34_5487, // 4 blu dell'opossum
    0x98_CAD6, // 5 azzurro dell'opossum
    0xB0_5692, // 6 rosa dell'opossum: naso, orecchie, coda
    0x1C_4B3A, // 7 verde scuro della rana
    0x25_8533, // 8 verde della rana
    0x79_D63F, // 9 verde chiaro della rana
    0x8A_5E34, // a marrone della pancia della rana
    0xCC_9F61, // b pancia della rana
    0xF7_E3B0, // c luce della pancia della rana
    0x8E_7DA1, // d piume dell'aquila
    0xDD_D8E8, // e luce delle piume
    0xED_AC51, // f becco e zampe dell'aquila
];

/// Un foglio di Sunny Land: i quadri di un animaletto, uno accanto all'altro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sheet {
    /// Il nome della costante.
    pub name: &'static str,
    /// Il file in `amiga/art/sunny-land`.
    pub file: &'static str,
    /// La misura di un quadro.
    pub width: usize,
    pub height: usize,
    /// I quadri.
    pub frames: usize,
    /// I colori che cambiano nella versione demoniaca: `(da, a)`.
    pub demon: &'static [(u8, u8)],
}

/// I tre animaletti.
pub const SHEETS: [Sheet; 3] = [
    Sheet {
        name: "OPOSSUM",
        file: "oposum.png",
        width: 36,
        height: 28,
        frames: 6,
        // Il blu diventa viola scuro, l'azzurro rosa, il rosa giallo.
        demon: &[(4, 2), (5, 6), (6, 15)],
    },
    Sheet {
        name: "FROG",
        file: "frog-jump.png",
        width: 35,
        height: 32,
        frames: 3,
        // I verdi diventano viola: scuro, viola, rosa.
        demon: &[(7, 1), (8, 2), (9, 6)],
    },
    Sheet {
        name: "EAGLE",
        file: "eagle-attack.png",
        width: 40,
        height: 41,
        frames: 4,
        // Le piume diventano blu dell'opossum e rosa.
        demon: &[(2, 4), (13, 6), (14, 5)],
    },
];

/// I quadri del foglio `image` come lo descrive `sheet`: per ogni quadro le righe, `0` trasparente
/// e da `1` i colori di [`PALETTE`].
///
/// # Errors
///
/// Se il foglio è più piccolo dei suoi quadri o usa un colore fuori dalla tavolozza.
pub fn frames(image: &Image, sheet: &Sheet) -> Result<Vec<Vec<Vec<u8>>>, String> {
    if image.width < sheet.width * sheet.frames || image.height < sheet.height {
        return Err(format!("{} è più piccolo dei suoi quadri", sheet.file));
    }
    (0..sheet.frames)
        .map(|frame| {
            (0..sheet.height)
                .map(|y| {
                    (0..sheet.width)
                        .map(|x| colour_index(image, frame * sheet.width + x, y))
                        .collect()
                })
                .collect()
        })
        .collect()
}

/// Il quadro `frame` nella versione demoniaca di `sheet`.
#[must_use]
pub fn demonic(sheet: &Sheet, frame: &[Vec<u8>]) -> Vec<Vec<u8>> {
    frame
        .iter()
        .map(|row| {
            row.iter()
                .map(|colour| {
                    sheet
                        .demon
                        .iter()
                        .find_map(|(from, to)| (from == colour).then_some(*to))
                        .unwrap_or(*colour)
                })
                .collect()
        })
        .collect()
}

/// Il colore del punto `(x, y)` come indice da 1 in [`PALETTE`]; 0 se è trasparente.
fn colour_index(image: &Image, x: usize, y: usize) -> Result<u8, String> {
    let [red, green, blue, alpha] = image.pixels[y * image.width + x];
    if alpha < 128 {
        return Ok(0);
    }
    let colour = Colour::from(red) << 16 | Colour::from(green) << 8 | Colour::from(blue);
    PALETTE
        .iter()
        .position(|other| *other == colour)
        .and_then(|index| u8::try_from(index + 1).ok())
        .ok_or_else(|| format!("il colore {colour:06X} in ({x}, {y}) non è nella tavolozza"))
}

#[cfg(test)]
mod tests;
