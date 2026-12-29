//! Gli animaletti del gioco, normali e demoniaci, generati con `PixelLab` e ripuliti
//! (ADR 0044, `amiga/art/pixellab/critters`), quadro per quadro.
//!
//! Con il dinoshark usano 15 colori, quelli di una coppia di sprite agganciati: tutti gli sprite li
//! condividono.
//!
//! I numeri dei disegni sono i colori di [`PALETTE`], dall'1.

use crate::{Colour, Image};

/// I colori degli sprite, nell'ordine dei loro compiti.
pub const PALETTE: [Colour; 15] = [
    0x32_2C43, // 1 contorno, di tutti
    0x5B_2A86, // 2 viola dei demoniaci
    0xFF_FFFF, // 3 bianco: occhi, denti, ali
    0x34_5487, // 4 blu: dorso del dinoshark, pinguino
    0x98_CAD6, // 5 azzurro del dinoshark
    0xB0_5692, // 6 rosa: guance, guscio
    0xD8_324A, // 7 rosso: demonietto, corna, sciarpa
    0x7A_2048, // 8 rosso scuro: ali del demonietto
    0xF5_853F, // 9 arancione: granchio, spirale
    0xFF_D23F, // a giallo: occhi dei demoniaci, aureola
    0x8A_5E34, // b marrone: aculei del riccio
    0xDF_AE74, // c ombra della crema
    0x8E_7DA1, // d lavanda: corpo dei demoniaci
    0xDD_D8E8, // e lavanda chiaro
    0xF7_E3B0, // f crema: muso del riccio, angioletto
];

/// Un foglio di disegni: i quadri di un'animazione, uno accanto all'altro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sheet {
    /// Il nome della costante.
    pub name: &'static str,
    /// Il file in `amiga/art/pixellab`.
    pub file: &'static str,
    /// La misura di un quadro.
    pub width: usize,
    pub height: usize,
    /// I quadri.
    pub frames: usize,
}

const fn critter(name: &'static str, file: &'static str) -> Sheet {
    Sheet {
        name,
        file,
        width: 48,
        height: 40,
        frames: 8,
    }
}

/// Le cinque specie, normali e demoniache.
pub const SHEETS: [Sheet; 10] = [
    critter("CRAB", "critters/crab.png"),
    critter("CRAB_DEMON", "critters/crab_demon.png"),
    critter("SNAIL", "critters/snail.png"),
    critter("SNAIL_DEMON", "critters/snail_demon.png"),
    critter("IMP", "critters/imp.png"),
    critter("IMP_DEMON", "critters/imp_demon.png"),
    critter("HEDGEHOG", "critters/hedgehog.png"),
    critter("HEDGEHOG_DEMON", "critters/hedgehog_demon.png"),
    critter("PENGUIN", "critters/penguin.png"),
    critter("PENGUIN_DEMON", "critters/penguin_demon.png"),
];

/// I quadri del foglio `image` come lo descrive `sheet`: per ogni quadro le righe, `0` trasparente
/// e da `1` i colori di [`PALETTE`].
///
/// # Errors
///
/// Se il foglio è più piccolo dei suoi quadri o usa un colore fuori dalla tavolozza.
pub fn frames(image: &Image, sheet: &Sheet) -> Result<Vec<Vec<Vec<u8>>>, String> {
    frames_in(image, sheet, &PALETTE)
}

/// Come [`frames`], con i colori di `palette`.
///
/// # Errors
///
/// Se il foglio è più piccolo dei suoi quadri o ha un colore fuori da `palette`.
pub fn frames_in(
    image: &Image,
    sheet: &Sheet,
    palette: &[Colour],
) -> Result<Vec<Vec<Vec<u8>>>, String> {
    if image.width < sheet.width * sheet.frames || image.height < sheet.height {
        return Err(format!("{} è più piccolo dei suoi quadri", sheet.file));
    }
    (0..sheet.frames)
        .map(|frame| {
            (0..sheet.height)
                .map(|y| {
                    (0..sheet.width)
                        .map(|x| colour_index(image, frame * sheet.width + x, y, palette))
                        .collect()
                })
                .collect()
        })
        .collect()
}

/// Il colore del punto `(x, y)` come indice da 1 in `palette`; 0 se è trasparente.
fn colour_index(image: &Image, x: usize, y: usize, palette: &[Colour]) -> Result<u8, String> {
    let [red, green, blue, alpha] = image.pixels[y * image.width + x];
    if alpha < 128 {
        return Ok(0);
    }
    let colour = Colour::from(red) << 16 | Colour::from(green) << 8 | Colour::from(blue);
    palette
        .iter()
        .position(|other| *other == colour)
        .and_then(|index| u8::try_from(index + 1).ok())
        .ok_or_else(|| format!("il colore {colour:06X} in ({x}, {y}) non è nella tavolozza"))
}

#[cfg(test)]
mod tests;
