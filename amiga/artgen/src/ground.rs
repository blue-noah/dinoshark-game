//! Le caselle di terra, dal foglio di Sunny Land di ansimuz, di pubblico dominio (ADR 0039,
//! `amiga/art/sunny-land`).
//!
//! Una casella del gioco è larga 32 punti; il foglio ha caselle da 16. Ogni casella del gioco è
//! quindi fatta di 2 × 2 caselle del foglio, alla loro risoluzione: niente si ingrandisce. Il
//! foglio ha nove caselle per la terra con l'erba, una griglia 3 × 3 di bordi: in alto l'erba, ai
//! lati e in basso il bordo della terra, in mezzo la terra piena. Ogni quarto della casella prende
//! quella giusta per i lati liberi che tocca.
//!
//! I numeri dei disegni sono i colori di [`PALETTE`], dall'1.

use crate::{Colour, Image};

/// La misura della casella del gioco.
pub const TILE: usize = 32;
/// La misura di una casella del foglio: ogni casella del gioco ne ha 2 × 2.
pub const PIECE: usize = 16;
/// Le righe dei ciuffi sopra la casella: con Sunny Land l'erba sta tutta nella casella.
pub const TUFTS: usize = 0;
/// Le varianti di ogni casella: si alternano per non far vedere la ripetizione.
pub const VARIANTS: usize = 2;

/// La tavolozza dello scenario, a rampe (guida, sezione 5). La terra e l'erba sono i colori di
/// Sunny Land; gli altri servono ai cibi, al ponte e al letto, che si riducono su questi.
pub const PALETTE: [Colour; 15] = [
    0x32_2C43, // 1 contorno, il viola più scuro di Sunny Land
    0x69_3F55, // 2 terra in ombra, il fondo della terra
    0x96_4B4C, // 3 terra
    0xB3_6950, // 4 terra chiara, sassi
    0xDE_9A60, // 5 luce sui sassi, sabbia, legno
    0x3A_8F40, // 6 erba in ombra
    0x53_B339, // 7 erba
    0xB4_DE5B, // 8 erba alla luce
    0xF0_8CB4, // 9 rosa
    0xC8_283C, // a rosso
    0xF0_7A28, // b arancione
    0xFF_D23F, // c giallo
    0x3F_6FD8, // d blu
    0x8A_3CBF, // e viola
    0xFF_F2D8, // f crema, la luce più chiara
];

/// I colori del foglio che sono quasi uguali a uno della tavolozza: il verde chiaro dell'erba c'è in
/// due versioni che differiscono di un'unità di blu.
const ALIASES: [(Colour, Colour); 1] = [(0xB4_DE5C, 0xB4_DE5B)];

/// I lati liberi di una casella: ognuno è un bit.
pub const OPEN_TOP: usize = 1;
pub const OPEN_RIGHT: usize = 2;
pub const OPEN_BOTTOM: usize = 4;
pub const OPEN_LEFT: usize = 8;

/// Le colonne e le righe del foglio, in caselle da 16, della griglia 3 × 3 della terra con l'erba:
/// il primo è il bordo sinistro o alto, il secondo il mezzo, il terzo il bordo destro o basso.
const EDGE_COLUMNS: [usize; 3] = [1, 3, 5];
const EDGE_ROWS: [usize; 3] = [1, 3, 5];
/// I sassi nella terra piena, per la seconda variante: la casella del foglio a colonna 7, riga 7.
const STONES: (usize, usize) = (7, 7);

/// L'erba e l'erba alla luce in [`PALETTE`]: la prima riga di una casella con il lato in alto libero
/// è di un tono più scura, un contorno colorato che la stacca dallo sfondo (ADR 0069).
const GRASS: u8 = 7;
const LIT_GRASS: u8 = 8;
/// La terra in ombra, il bordo di sotto.
const SHADE: u8 = 2;

/// Gli angoli tondi: quanti punti mancano di lato in ogni riga, dal bordo verso l'interno (ADR 0088).
const TOP_CORNER: [usize; 7] = [7, 5, 3, 2, 2, 1, 1];
const BOTTOM_CORNER: [usize; 8] = [9, 7, 5, 4, 3, 2, 1, 1];
/// Fino a quale riga scende l'erba girando intorno all'angolo, per ogni colonna dal lato.
const DRAPE: [usize; 8] = [12, 14, 13, 10, 11, 8, 7, 6];
/// Il fondo delle piattaforme segue i sassi: quanti punti mancano in ogni colonna.
const BELLY: [usize; TILE] = [
    1, 0, 0, 0, 0, 1, 2, 2, 1, 0, 0, 0, 1, 2, 1, 0, 0, 0, 0, 0, 1, 2, 1, 1, 0, 0, 0, 0, 1, 2, 2, 1,
];

/// Le cose sepolte nella terra piena: dove comincia il disegno, e le sue righe. Sotto il pelo dell'acqua il
/// copper cambia i colori 1, 2, 6, a, b, c ed e: qui non si usano.
pub const BURIED: [(usize, usize, &[&str]); 3] = [
    // Una conchiglia, con un sassolino.
    (
        8,
        7,
        &[
            "....ff9ff.......",
            "..ff9f9f9ff.....",
            ".f9f9f9f9f9f....",
            ".f9f9f9f9f9f....",
            "..9f9f9f9f9.....",
            "..39f9f9f93.....",
            "...39f9f93...54.",
            "....3fff3....443",
            "...3f999f3....3.",
            "....33333.......",
        ],
    ),
    // La lisca di un pesce.
    (
        5,
        9,
        &[
            "......f.f.f......ff...",
            ".fff..f.f.f.f...ff....",
            "ffffff.f.f.f.f.ff.....",
            "f3ffffffffffffff......",
            "ffffff.f.f.f.f.ff.....",
            ".fff..f.f.f.f...ff....",
            "......f.f.f......ff...",
        ],
    ),
    // Sassi di misure diverse.
    (
        3,
        4,
        &[
            ".....................45...",
            "....................4554..",
            "...555..............3443..",
            "..455544.............33...",
            ".34554444.................",
            ".34444443.................",
            "..3444433.................",
            "...33333..................",
            "..........................",
            "..........................",
            "...............55.........",
            "..............4554........",
            "....54.......344443.......",
            "....443......334433.......",
            ".....3........3333........",
        ],
    ),
];

/// La casella di terra con i lati liberi `open` e la variante `variant`, dal foglio `sheet`: 32 ×
/// 32 punti, `0` trasparente e da `1` i colori di [`PALETTE`].
///
/// # Errors
///
/// Se il foglio è troppo piccolo o una casella usa un colore che non è nella tavolozza.
pub fn ground(sheet: &Image, open: usize, variant: usize) -> Result<Vec<Vec<u8>>, String> {
    let mut out = vec![vec![0; TILE]; TILE];
    for (quarter_y, quarter_x) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let (column, row) = piece(open, variant, quarter_x, quarter_y);
        for y in 0..PIECE {
            for x in 0..PIECE {
                out[quarter_y * PIECE + y][quarter_x * PIECE + x] =
                    colour_index(sheet, column * PIECE + x, row * PIECE + y)?;
            }
        }
    }
    if open & OPEN_TOP != 0 {
        for colour in &mut out[0] {
            if *colour == LIT_GRASS {
                *colour = GRASS;
            }
        }
    }
    shape(&mut out, open);
    Ok(out)
}

/// La casella di terra piena con dentro la cosa `index` di [`BURIED`].
///
/// # Errors
///
/// Come [`ground`].
pub fn buried(sheet: &Image, index: usize) -> Result<Vec<Vec<u8>>, String> {
    let mut out = ground(sheet, 0, 0)?;
    let (left, top, rows) = BURIED[index];
    for (y, row) in rows.iter().enumerate() {
        for (x, code) in row.chars().enumerate() {
            if let Some(colour) = code.to_digit(16) {
                out[top + y][left + x] = u8::try_from(colour).unwrap_or(0);
            }
        }
    }
    Ok(out)
}

/// Smussa gli angoli tra due lati liberi, con l'erba che scende di lato, e segue i sassi sul fondo.
fn shape(tile: &mut [Vec<u8>], open: usize) {
    let sides = [(OPEN_LEFT, false), (OPEN_RIGHT, true)];
    for (_, mirrored) in sides.into_iter().filter(|(side, _)| open & side != 0) {
        let at = |x: usize| if mirrored { TILE - 1 - x } else { x };
        if open & OPEN_TOP != 0 {
            for (x, bottom) in DRAPE.into_iter().enumerate() {
                for (y, row) in tile.iter_mut().enumerate().take(bottom + 1) {
                    let edge = TOP_CORNER.get(y).copied().unwrap_or(0);
                    row[at(x)] = if x < edge {
                        0
                    } else if x == edge || y == 0 || y + 2 >= bottom {
                        GRASS
                    } else {
                        LIT_GRASS
                    };
                }
            }
        }
        if open & OPEN_BOTTOM != 0 {
            for (up, missing) in BOTTOM_CORNER.into_iter().enumerate() {
                let row = &mut tile[TILE - 1 - up];
                for x in 0..missing {
                    row[at(x)] = 0;
                }
                row[at(missing)] = SHADE;
            }
        }
    }
    if open & OPEN_BOTTOM != 0 {
        for (x, missing) in BELLY.into_iter().enumerate() {
            for row in &mut tile[TILE - missing..] {
                row[x] = 0;
            }
            let last = &mut tile[TILE - 1 - missing][x];
            if *last != 0 {
                *last = SHADE;
            }
        }
    }
}

/// La casella del foglio, `(colonna, riga)`, per il quarto `(quarter_x, quarter_y)` della casella
/// con i lati liberi `open`: il quarto a sinistra guarda il lato sinistro, quello in alto il lato
/// in alto, e così via. Nella seconda variante il quarto in basso a destra della terra piena ha i
/// sassi.
#[must_use]
pub fn piece(open: usize, variant: usize, quarter_x: usize, quarter_y: usize) -> (usize, usize) {
    let edge = |near_side: bool, side: usize, far: usize| {
        if near_side && open & side != 0 {
            0
        } else if !near_side && open & far != 0 {
            2
        } else {
            1
        }
    };
    let horizontal = edge(quarter_x == 0, OPEN_LEFT, OPEN_RIGHT);
    let vertical = edge(quarter_y == 0, OPEN_TOP, OPEN_BOTTOM);
    if (horizontal, vertical) == (1, 1) && variant % 2 == 1 && (quarter_x, quarter_y) == (1, 1) {
        return STONES;
    }
    (EDGE_COLUMNS[horizontal], EDGE_ROWS[vertical])
}

/// Il colore del punto `(x, y)` del foglio come indice da 1 in [`PALETTE`]; 0 se è trasparente.
fn colour_index(sheet: &Image, x: usize, y: usize) -> Result<u8, String> {
    if x >= sheet.width || y >= sheet.height {
        return Err(format!("il foglio non ha il punto ({x}, {y})"));
    }
    let [red, green, blue, alpha] = sheet.pixels[y * sheet.width + x];
    if alpha < 128 {
        return Ok(0);
    }
    let colour = Colour::from(red) << 16 | Colour::from(green) << 8 | Colour::from(blue);
    let colour = ALIASES
        .iter()
        .find_map(|(from, to)| (*from == colour).then_some(*to))
        .unwrap_or(colour);
    PALETTE
        .iter()
        .position(|other| *other == colour)
        .and_then(|index| u8::try_from(index + 1).ok())
        .ok_or_else(|| format!("il colore {colour:06X} in ({x}, {y}) non è nella tavolozza"))
}

#[cfg(test)]
mod tests;
