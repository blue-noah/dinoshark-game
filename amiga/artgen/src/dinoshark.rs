//! Il dinoshark dell'Amiga, generato con `PixelLab` e ripulito a mano secondo
//! `docs/guida-pixel-art.md` (ADR 0042, `amiga/art/pixellab`).
//!
//! Sta in un foglio solo, una posa accanto all'altra, già nei colori degli sprite
//! ([`crate::creatures::PALETTE`]): si legge come i fogli degli animaletti.

use crate::creatures::Sheet;

/// Il foglio del dinoshark, in `amiga/art/pixellab`: un quadro per ogni posa di [`POSES`].
pub const SHEET: Sheet = Sheet {
    name: "DINOSHARK",
    file: "dinoshark.png",
    width: 48,
    height: 32,
    frames: POSES.len(),
    demon: &[],
};

/// I nomi delle pose, nell'ordine del foglio: ferma, il respiro, gli otto passi, il salto e la
/// caduta.
pub const POSES: [&str; 12] = [
    "STAND", "BREATHE", "WALK_0", "WALK_1", "WALK_2", "WALK_3", "WALK_4", "WALK_5", "WALK_6",
    "WALK_7", "JUMP", "FALL",
];

#[cfg(test)]
mod tests;
