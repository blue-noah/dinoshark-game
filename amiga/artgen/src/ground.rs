//! Le caselle di terra della spiaggia, disegnate a mano secondo `docs/guida-pixel-art.md` (ADR
//! 0035): una texture di terra che si ripete senza cuciture, e i bordi composti per ogni
//! combinazione di lati liberi.
//!
//! - **Sopra:** l'erba con la luce in cima e gocce scure sulla terra. I ciuffi sporgono nella
//!   casella sopra, per [`TUFTS`] righe: la casella è alta `24 + TUFTS`.
//! - **Sotto:** la terra in ombra, perché la luce viene dall'alto.
//! - **Ai lati:** solo il contorno; niente ombre tutt'intorno (pillow shading).
//! - **Gli angoli liberi** sono tondi, con tratti regolari.
//! - **Il contorno** della terra è prugna scuro; quello dell'erba è il suo verde più scuro.
//!
//! I numeri dei disegni sono i colori di [`PALETTE`], dall'1.

use crate::Colour;

/// La misura della casella.
pub const TILE: usize = 24;
/// Le righe dei ciuffi sopra la casella.
pub const TUFTS: usize = 6;
/// Le varianti di ogni casella: si alternano per non far vedere la ripetizione.
pub const VARIANTS: usize = 2;

/// La tavolozza dello scenario, a rampe con il cambio di tinta, scelta a mano (guida, sezione 5).
/// Ogni colore ha un compito; i cibi, il ponte e il letto si riducono su questi.
pub const PALETTE: [Colour; 15] = [
    0x2B_1B2F, // 1 contorno, prugna scuro
    0x5E_3326, // 2 terra in ombra
    0x8C_4F2E, // 3 terra
    0xB5_743D, // 4 terra chiara, sassi
    0xE2_A866, // 5 luce sui sassi, sabbia, legno
    0x1E_5A3C, // 6 erba in ombra, contorno dell'erba
    0x3C_9137, // 7 erba
    0x86_C53C, // 8 erba alla luce
    0xF0_8CB4, // 9 rosa
    0xC8_283C, // a rosso
    0xF0_7A28, // b arancione
    0xFF_D23F, // c giallo
    0x3F_6FD8, // d blu
    0x8A_3CBF, // e viola
    0xFF_F2D8, // f crema, la luce più chiara
];

const OUTLINE: u8 = 1;
const DIRT_SHADE: u8 = 2;
const DIRT: u8 = 3;
const DIRT_LIGHT: u8 = 4;
const DIRT_GLINT: u8 = 5;
const GRASS_SHADE: u8 = 6;
const GRASS: u8 = 7;
const GRASS_LIGHT: u8 = 8;

/// Le due texture di terra, 24 × 24: sassi con la luce dall'alto e qualche macchia scura. Si
/// ripetono in tutte e due le direzioni.
const TEXTURES: [[&str; TILE]; VARIANTS] = [
    [
        "333333333333333333333333",
        "333333333333333333333333",
        "333355333333333333333333",
        "333544433333333333333333",
        "333444433333333333333323",
        "333322333333333543333323",
        "333333333333333443333333",
        "333333333333333223333333",
        "333333333333333333333333",
        "333333333333333333333333",
        "333333333332233333333333",
        "322333333333333333333333",
        "333333333333333333333333",
        "333333333333333333355433",
        "333333333333333333444443",
        "333333333333333333322233",
        "333333354333333333333333",
        "333333344333333333333333",
        "333333322333333333333333",
        "333333333333333333333333",
        "533333333333332233333335",
        "443333333333333333333354",
        "443333333333333333333344",
        "233333223333333333333332",
    ],
    [
        "333333333333333333333333",
        "223333333333333333333333",
        "333333333333543333333333",
        "333333333333443333332233",
        "333333333333223333333333",
        "333333333333333333333333",
        "335543333333333333333333",
        "344444333333333333333333",
        "332223333333333333333333",
        "333333333333333335533333",
        "333333333333333354443333",
        "333333333333333344443333",
        "333333333333333332233333",
        "333333333223333333333333",
        "333333333333333333333333",
        "333333333333333333333333",
        "333333333333333333333333",
        "333354333333333333333333",
        "333344333333333333333333",
        "333322333333323333333333",
        "333333333333323333335433",
        "333333333333333333334433",
        "333333333223333333332233",
        "333333333333333333333333",
    ],
];

/// Quanto salgono i ciuffi sopra la casella, colonna per colonna.
const TUFT_HEIGHTS: [[usize; TILE]; VARIANTS] = [
    [
        0, 0, 1, 2, 4, 2, 1, 0, 0, 0, 0, 1, 0, 0, 0, 1, 3, 5, 3, 1, 1, 0, 0, 0,
    ],
    [
        0, 1, 0, 0, 0, 1, 2, 3, 1, 0, 0, 0, 0, 1, 2, 4, 2, 1, 0, 0, 1, 0, 0, 0,
    ],
];
/// Fin dove scende l'erba nella casella, colonna per colonna: le gocce sulla terra.
const GRASS_DEPTHS: [[usize; TILE]; VARIANTS] = [
    [
        6, 6, 7, 7, 6, 6, 6, 8, 8, 7, 6, 6, 6, 7, 6, 6, 6, 7, 7, 9, 8, 6, 6, 6,
    ],
    [
        6, 6, 6, 7, 8, 8, 7, 6, 6, 6, 7, 6, 6, 6, 7, 7, 6, 6, 6, 8, 7, 6, 6, 6,
    ],
];
/// I punti tolti in ogni riga, dall'angolo verso l'interno, dove due lati vicini sono liberi: la
/// curva del contorno fa tratti 2, 1, 1.
const CORNER: [usize; 4] = [4, 2, 1, 1];
/// Le colonne senza ciuffi vicino a un angolo tondo.
const CORNER_CLEAR: usize = 4;
/// Le righe in ombra sul fondo di una casella con il lato di sotto libero.
const BOTTOM_SHADE: usize = 3;

/// I lati liberi, come in `art.rs` della spiaggia: 1 sopra, 2 a destra, 4 sotto, 8 a sinistra.
pub const OPEN_TOP: usize = 1;
pub const OPEN_RIGHT: usize = 2;
pub const OPEN_BOTTOM: usize = 4;
pub const OPEN_LEFT: usize = 8;

/// La casella di terra con i lati liberi `open`, nella variante `variant`: [`TUFTS`] righe di
/// ciuffi, poi le 24 della casella. Ogni punto è un colore di [`PALETTE`], dall'1, o 0, vuoto.
#[must_use]
pub fn ground(open: usize, variant: usize) -> Vec<Vec<u8>> {
    let has = |side: usize| open & side != 0;
    let (top, right, bottom, left) = (
        has(OPEN_TOP),
        has(OPEN_RIGHT),
        has(OPEN_BOTTOM),
        has(OPEN_LEFT),
    );
    let variant = variant % VARIANTS;
    let height = TILE + TUFTS;
    let mut inside = vec![vec![false; TILE]; height];
    for (y, row) in inside.iter_mut().enumerate() {
        for (x, point) in row.iter_mut().enumerate() {
            let near_corner = (left && x < CORNER_CLEAR) || (right && x >= TILE - CORNER_CLEAR);
            *point = if y >= TUFTS {
                true
            } else {
                top && !near_corner && TUFTS - y <= TUFT_HEIGHTS[variant][x]
            };
        }
    }
    let mut cut = |corner_x: usize, corner_y: usize, inward_x: isize, inward_y: isize| {
        for (step, &width) in CORNER.iter().enumerate() {
            for across in 0..width {
                let x = corner_x.saturating_add_signed(inward_x * across.cast_signed());
                let y = corner_y.saturating_add_signed(inward_y * step.cast_signed());
                inside[TUFTS + y][x] = false;
            }
        }
    };
    if top && left {
        cut(0, 0, 1, 1);
    }
    if top && right {
        cut(TILE - 1, 0, -1, 1);
    }
    if bottom && left {
        cut(0, TILE - 1, 1, -1);
    }
    if bottom && right {
        cut(TILE - 1, TILE - 1, -1, -1);
    }
    // Fuori dalla casella c'è altra terra, se quel lato non è libero.
    let outside = |x: isize, y: isize| -> bool {
        if x < 0 {
            return left;
        }
        if x >= TILE.cast_signed() {
            return right;
        }
        if y >= height.cast_signed() {
            return bottom;
        }
        if y < 0 {
            return true;
        }
        let (x, y) = (x.cast_unsigned(), y.cast_unsigned());
        if y < TUFTS && !top {
            return false;
        }
        !inside[y][x]
    };
    let texture = TEXTURES[variant];
    let mut out = vec![vec![0; TILE]; height];
    for x in 0..TILE {
        let surface = (0..height).find(|&y| inside[y][x]).unwrap_or(height);
        for y in 0..height {
            if !inside[y][x] {
                continue;
            }
            let (sx, sy) = (x.cast_signed(), y.cast_signed());
            let edge = outside(sx - 1, sy)
                || outside(sx + 1, sy)
                || outside(sx, sy - 1)
                || outside(sx, sy + 1);
            let row = y.saturating_sub(TUFTS);
            let depth = GRASS_DEPTHS[variant][x];
            out[y][x] = if top && (y < TUFTS || row < depth) {
                grass(edge, y, y - surface, row, depth)
            } else if edge {
                OUTLINE
            } else {
                dirt(
                    texture[row % TILE].as_bytes()[x],
                    top && row == depth,
                    bottom,
                    row,
                )
            };
        }
    }
    tidy(&mut out);
    out
}

/// Toglie i punti soli d'erba (guida, sezione 9): un punto chiaro senza vicini del suo colore
/// diventa erba, un punto d'erba solo diventa erba in ombra.
fn tidy(points: &mut [Vec<u8>]) {
    for (lone, into) in [(GRASS_LIGHT, GRASS), (GRASS, GRASS_SHADE)] {
        let before = points.to_vec();
        for y in 0..before.len() {
            for x in 0..TILE {
                if before[y][x] != lone {
                    continue;
                }
                let same = |dx: isize, dy: isize| {
                    let (nx, ny) = (x.checked_add_signed(dx), y.checked_add_signed(dy));
                    matches!((nx, ny), (Some(nx), Some(ny)) if ny < before.len() && nx < TILE && before[ny][nx] == lone)
                };
                if !(same(-1, 0) || same(1, 0) || same(0, -1) || same(0, 1)) {
                    points[y][x] = into;
                }
            }
        }
    }
}

/// Un punto d'erba: il contorno verde scuro, la luce sulla superficie e sulle punte dei ciuffi, il
/// verde, e le gocce scure in fondo.
fn grass(edge: bool, y: usize, below_surface: usize, row: usize, depth: usize) -> u8 {
    if edge {
        GRASS_SHADE
    } else if y < TUFTS || (below_surface == 1 && row < 3) {
        GRASS_LIGHT
    } else if row + 2 >= depth {
        GRASS_SHADE
    } else {
        GRASS
    }
}

/// Un punto di terra dalla texture: in ombra sotto le gocce d'erba e, se il lato di sotto è
/// libero, nelle ultime righe.
fn dirt(symbol: u8, under_grass: bool, bottom: bool, row: usize) -> u8 {
    let colour = symbol - b'0';
    if under_grass {
        return DIRT_SHADE;
    }
    if bottom && row + BOTTOM_SHADE >= TILE {
        return match colour {
            DIRT | DIRT_LIGHT | DIRT_GLINT => DIRT_SHADE,
            other => other,
        };
    }
    if bottom && row + BOTTOM_SHADE + 1 == TILE && colour == DIRT_GLINT {
        return DIRT_LIGHT;
    }
    colour
}

#[cfg(test)]
mod tests;
