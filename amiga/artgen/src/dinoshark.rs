//! Il dinoshark dell'Amiga, disegnato a mano secondo `docs/guida-pixel-art.md` (ADR 0038).
//!
//! Il corpo è uno solo, ripulito a mano dalla riduzione dell'SVG: l'occhio grande e rotondo con il
//! riflesso, la guancia, la bocca, la pinna e una branchia. Le zampe si disegnano per ogni posa
//! sopra e sotto il corpo, così le pose restano uguali in tutto tranne che in ciò che si muove:
//!
//! - le zampe lontane, nel colore d'ombra, stanno dietro il corpo; quelle vicine davanti;
//! - le zampe vanno a coppie in diagonale, come nel passo di un animale a quattro zampe;
//! - nei quadri di passaggio il corpo sale di un punto, nel respiro scende di uno.
//!
//! I numeri dei disegni sono i colori di [`PALETTE`], dall'1.

use crate::Colour;

/// La larghezza del disegno: 4/3 di una casella.
pub const WIDTH: usize = 32;
/// L'altezza: una casella.
pub const HEIGHT: usize = 24;

/// I colori del dinoshark, quelli del gioco, nella coppia di sprite agganciati 0 e 1.
pub const PALETTE: [Colour; 7] = [
    0x1F_2A44, // 1 pupilla e bocca, il più scuro
    0x3D_5A80, // 2 contorno
    0x73_97BF, // 3 ombra: zampe lontane, pinna
    0x8F_B3D9, // 4 corpo
    0xEA_F2F8, // 5 pancia
    0xF4_A6B4, // 6 guancia
    0xFF_FFFF, // 7 occhio e riflesso
];

/// Ogni colore di [`PALETTE`] nei colori degli sprite, condivisi con gli animaletti di Sunny Land
/// (ADR 0041): l'indice da 1 in [`crate::creatures::PALETTE`]. Il contorno e la pupilla vanno nel
/// contorno di Sunny Land, l'ombra e il corpo nei due blu dell'opossum, la pancia nella luce delle
/// piume, la guancia nel rosa.
pub const IN_SPRITES: [u8; 7] = [1, 1, 4, 5, 14, 6, 3];

/// Il corpo senza zampe, in piedi: la riga 19 è la pancia che poggia sulle zampe.
pub const BODY: [&str; HEIGHT] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    ".......................222......",
    "...2........222222222227772.....",
    "...22....2224444444442777772....",
    "...22...22444444444442771712....",
    "...2422244444444444442771112....",
    "...24424444444444442442711242...",
    "...24424444444444442444222442...",
    "...242444444444444424444444442..",
    "...242444444444444444444444442..",
    "...24424444445555555555566442...",
    "...24424444455552255555566551...",
    "...22222444555523325555555112...",
    "..22....24445552332555555222....",
    "..2......24445552325555552......",
    "..........222222222222222.......",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// La prima colonna delle zampe di dietro e di quelle davanti: la zampa vicina sta tre colonne più
/// in là di quella lontana.
const BACK: i32 = 9;
const FRONT: i32 = 19;
/// La riga dove comincia la zampa lontana, con il corpo in piedi.
const LEG_TOP: i32 = 19;

/// Una coppia di zampe in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// Di quanti punti il piede sta avanti (positivo) o indietro.
    pub foot: i32,
    /// Di quanti punti il piede è alzato da terra.
    pub lift: i32,
}

/// Una posa: le due coppie di zampe e quanto sale il corpo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pose {
    /// Il nome della costante, come `WALK_0`.
    pub name: &'static str,
    /// La zampa vicina di dietro con la lontana davanti.
    pub first: Step,
    /// La zampa lontana di dietro con la vicina davanti.
    pub second: Step,
    /// Di quante righe il corpo sale (positivo) o scende.
    pub rise: i32,
}

const fn step(foot: i32, lift: i32) -> Step {
    Step { foot, lift }
}

const fn pose(name: &'static str, first: Step, second: Step, rise: i32) -> Pose {
    Pose {
        name,
        first,
        second,
        rise,
    }
}

const STILL: Step = step(0, 0);

/// Le otto pose, nell'ordine dei disegni dell'Amiga.
pub const POSES: [Pose; 8] = [
    pose("STAND", STILL, STILL, 0),
    // Il respiro: il corpo si schiaccia di un punto sulle zampe.
    pose("BREATHE", STILL, STILL, -1),
    // Il passo: le due coppie avanti e indietro, poi una alzata mentre passa e il corpo sale.
    pose("WALK_0", step(2, 0), step(-2, 0), 0),
    pose("WALK_1", step(0, 1), STILL, 1),
    pose("WALK_2", step(-2, 0), step(2, 0), 0),
    pose("WALK_3", STILL, step(0, 1), 1),
    // Il salto: il corpo si allunga verso l'alto e le zampe si raccolgono indietro.
    pose("JUMP", step(-1, 2), step(-1, 2), 2),
    // La caduta: le zampe si allungano avanti, verso la terra.
    pose("FALL", step(1, 0), step(1, 0), 1),
];

/// Disegna una zampa larga 4, dalla riga `top` al piede sulla riga `bottom`: il piede si sposta di
/// `foot` colonne un poco alla volta, così la zampa è una diagonale a tratti regolari.
fn leg(drawing: &mut [Vec<u8>], x: i32, top: i32, bottom: i32, fill: u8, foot: i32) {
    let span = (bottom - top).max(1);
    for y in top..=bottom {
        // Arrotondato alla metà verso lo zero: il piede si sposta solo nella metà di sotto.
        let shift = (2 * foot * (y - top) + foot.signum() * (span - 1)) / (2 * span);
        let row: [u8; 4] = if y == bottom {
            [2; 4]
        } else {
            [2, fill, fill, 2]
        };
        for (offset, colour) in (0..).zip(row) {
            let column = x + shift + offset;
            if let (Ok(column), Ok(line)) = (usize::try_from(column), usize::try_from(y))
                && column < WIDTH
                && line < HEIGHT
            {
                drawing[line][column] = colour;
            }
        }
    }
}

/// Il disegno di una posa: le zampe lontane, il corpo sopra, le zampe vicine davanti.
#[must_use]
pub fn frame(pose: &Pose) -> Vec<Vec<u8>> {
    let mut drawing = vec![vec![0u8; WIDTH]; HEIGHT];
    let top = LEG_TOP - pose.rise;
    let ground = |step: Step| i32::try_from(HEIGHT).unwrap_or(0) - 1 - step.lift;
    leg(
        &mut drawing,
        BACK,
        top,
        ground(pose.second),
        3,
        pose.second.foot,
    );
    leg(
        &mut drawing,
        FRONT,
        top,
        ground(pose.first),
        3,
        pose.first.foot,
    );
    for (y, row) in BODY.iter().enumerate() {
        let Some(line) = usize::try_from(i32::try_from(y).unwrap_or(0) - pose.rise)
            .ok()
            .filter(|&line| line < HEIGHT)
        else {
            continue;
        };
        for (x, symbol) in row.bytes().enumerate() {
            if symbol != b'.' {
                drawing[line][x] = symbol - b'0';
            }
        }
    }
    leg(
        &mut drawing,
        BACK + 3,
        top + 1,
        ground(pose.first),
        4,
        pose.first.foot,
    );
    leg(
        &mut drawing,
        FRONT + 3,
        top + 1,
        ground(pose.second),
        4,
        pose.second.foot,
    );
    drawing
}

#[cfg(test)]
mod tests;
