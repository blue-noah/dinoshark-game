//! Il riflesso del sole e della luna sul mare, tutto con il copper (ADR 0075).
//!
//! Ogni riga del mare ha un colore che la riempie quasi tutta. Quando il pennello arriva sotto il sole
//! il copper schiarisce quel colore, e poco dopo lo rimette com'era: resta una striscia di luce. I
//! bitplane non cambiano; il processore sposta le attese quando il sole si muove o l'acqua luccica.

use crate::SCREEN_WIDTH;
use crate::art::BEACH;
use crate::copper::{GLINTS, Ink, Layout, clock, glint_at, glint_line};
use crate::heaven::{DISC, MOON_X, Sky, sun_progress};
use crate::light::mix;

/// La fascia del mare, e la sua prima riga sullo schermo che non è salito.
const SEA: usize = 2;
const SEA_LINE: usize = BEACH.bands[SEA].line;
/// Il colore che riempie di più ogni riga del mare, dall'orizzonte in giù. Nelle righe a puntini ce n'è
/// un altro, che resta com'è: la striscia viene a puntini anche lei.
const PENS: [usize; 23] = [
    10, 9, 8, 7, 7, 6, 4, 6, 4, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 2, 2, 2,
];
/// Mezza larghezza del centro delle strisce, in punti, all'orizzonte e in fondo: si stringono verso chi
/// guarda. Intorno c'è l'alone, largo almeno [`RIM`]: tra un cambio e l'altro al
/// copper servono 24 punti.
const WIDE: i32 = 22;
const NARROW: i32 = 12;
const RIM: i32 = 24;
/// Quanto si allunga e si accorcia una striscia, in punti, e di quanto si sposta di lato.
const SHIMMER: [i32; 16] = [0, 1, 3, 5, 6, 7, 8, 8, 8, 7, 6, 5, 3, 1, 0, 0];
/// Ogni quanti quadri cambia, sull'A1200 di serie e sulla macchina di riferimento.
const TICK: u32 = 4;
const RICH_TICK: u32 = 3;
/// Quante righe si rifanno in un quadro sull'A1200 di serie: a turno, perché tutte insieme non ci stanno.
const TURN: usize = 3;
/// La luce più forte del sole e della luna, in 256esimi.
const SUN_POWER: i32 = 210;
const MOON_POWER: i32 = 120;

/// Quanta luce c'è sul mare, da 0 a 256: il sole comincia a metà giornata e finisce quando è sceso; la
/// luna cresce con `moonlight`, da 0 a 256.
#[must_use]
pub fn power(sky: Sky, moonlight: u32) -> u32 {
    let power = match sky {
        Sky::Sun(x, y) => {
            let low = ((sun_progress(x) - 128) * 2).clamp(0, 256);
            let up = (16 - (y - BEACH.horizon)).clamp(0, 16);
            SUN_POWER * low / 256 * up / 16
        }
        Sky::Empty => 0,
        Sky::Night(_) => MOON_POWER * i32::try_from(moonlight.min(256)).unwrap_or(0) / 256,
    };
    // A gradini di 8: così i colori delle strisce si rifanno di rado.
    power.unsigned_abs() & !7
}

/// La riga del mare `row` ha una striscia: una ogni tre resta d'acqua, come le strisce del gioco.
const fn is_lit(row: usize) -> bool {
    row % 3 != 2
}

/// A che punto è il luccichio della riga `row`, da 0 a 8: ognuna va per conto suo.
fn shimmer(row: usize, tick: u32) -> i32 {
    SHIMMER[(usize::try_from(tick).unwrap_or(0) + 7 * row) % SHIMMER.len()]
}

/// Il numero dell'ultima riga.
const LAST_ROW: i32 = 22;
const _: () = assert!(LAST_ROW.unsigned_abs() as usize + 1 == PENS.len());
/// Mezza larghezza del centro di ogni striscia, e di quanto è spostata: il copper aspetta ogni 4 punti, e
/// così le righe scattano in momenti diversi.
const SHAPE: [(i32, i32); PENS.len()] = {
    let mut shape = [(0, 0); PENS.len()];
    let (mut row, mut at) = (0, 0);
    while row < PENS.len() {
        shape[row] = (WIDE - (WIDE - NARROW) * at / LAST_ROW, at * 3 % 4);
        row += 1;
        at += 1;
    }
    shape
};

/// Dove cominciano sullo schermo l'alone, il centro, l'altro alone e l'acqua della riga `row` del mare,
/// sotto `x`, con la striscia accorciata di `less` punti.
fn edges(row: usize, x: i32, less: i32) -> [i32; 4] {
    let (half, lean) = SHAPE[row];
    let (rim, x) = (half - less + RIM + SHIMMER[7], x + lean);
    let half = (half - less).max(NARROW);
    [x - rim, x - half, x + half, x + rim].map(|x| x.clamp(0, SCREEN_WIDTH) & !3)
}

/// Quanto lavoro si può fare in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pace {
    /// Nessuno: il luccichio sta fermo.
    Wait,
    /// Qualche riga, a turno: l'A1200 di serie.
    Turns,
    /// Tutte le righe, e luccicano di più: la macchina di riferimento.
    All,
}

/// Una striscia: dove cominciano le sue parti e i suoi colori.
type Glint = ([u16; 4], Ink);

/// I colori di una tinta del mare e quello da cui vengono: l'acqua, il disco e la forza della luce.
type Tint = ((u32, u32, u32), Ink);

/// Il riflesso com'è adesso nella lista del copper.
#[derive(Debug, Default)]
pub struct Glitter {
    /// La striscia di ogni riga del mare, pronta da copiare nella lista.
    rows: [Option<Glint>; PENS.len()],
    /// I colori pronti di ogni tinta: le righe ne hanno poche, e la luce cambia piano.
    tints: [Option<Tint>; COLOURS],
    /// Di quanto è sceso il mare; manca se nella lista non c'è nessuna striscia.
    drop: Option<usize>,
    /// La prossima riga da rifare.
    next: usize,
}

/// Uno più del numero più alto in [`PENS`].
const COLOURS: usize = 11;

impl Glitter {
    /// Mette nella lista `words` il riflesso di `sky` con la forza `power`, al quadro `frames`. Va
    /// chiamata dopo aver dato la luce e puntato lo schermo: i colori li prende da lì. `pace` dice
    /// quanto si può spendere (ADR 0075).
    pub fn show(
        &mut self,
        words: &mut [u16],
        layout: &Layout,
        (sky, power): (Sky, u32),
        frames: u32,
        pace: Pace,
    ) {
        if !layout.cloth.sea {
            return;
        }
        let drop = layout.sea_drop();
        if power == 0 {
            if self.drop.take().is_some() {
                self.rows = [None; PENS.len()];
                self.copy(words, layout, drop);
            }
            return;
        }
        // Quando lo schermo sale o scende si spostano tutte le strisce: il luccichio aspetta.
        if self.drop.replace(drop) != Some(drop) {
            self.copy(words, layout, drop);
            if pace == Pace::Turns {
                return;
            }
        }
        let (count, rich) = match pace {
            Pace::Wait => return,
            Pace::Turns => (TURN, false),
            Pace::All => (PENS.len(), true),
        };
        let x = match sky {
            Sky::Sun(x, _) => x,
            Sky::Night(_) | Sky::Empty => MOON_X,
        };
        let disc = layout.colour(words, 0, DISC);
        for _ in 0..count {
            let row = self.next;
            self.next = if row + 1 == PENS.len() { 0 } else { row + 1 };
            if !is_lit(row) {
                continue;
            }
            // Con più potenza la striscia va un po' di lato, e ondeggia anche la luce.
            let (less, x, power) = if rich {
                let tick = frames / RICH_TICK;
                let less = shimmer(row, tick);
                let sway = shimmer(row, tick / 2 + 5) - 4;
                (
                    less,
                    x + sway,
                    power * (256 - 12 * less.unsigned_abs()) / 256,
                )
            } else {
                (shimmer(row, frames / TICK), x, power)
            };
            let clocks = edges(row, x, less).map(clock);
            let ink = self.ink(layout.colour(words, SEA, PENS[row]), PENS[row], disc, power);
            let old = self.rows[row].replace((clocks, ink));
            let Some(index) = glint_at(SEA_LINE + drop + row) else {
                continue;
            };
            if old.map(|old| old.0) != Some(clocks) {
                layout.aim_glint(words, index, clocks);
            }
            if old.map(|old| old.1) != Some(ink) {
                layout.paint_glint(words, index, Some(&ink));
            }
        }
    }

    /// I colori della striscia sul colore `pen` del mare, che adesso è `water`.
    fn ink(&mut self, water: u32, pen: usize, disc: u32, power: u32) -> Ink {
        let from = (water, disc, power);
        if let Some((old, ink)) = self.tints[pen]
            && old == from
        {
            return ink;
        }
        let (rim, core) = (mix(water, disc, power * 2 / 5), mix(water, disc, power));
        let ink = Ink::new(pen, rim, core, water);
        self.tints[pen] = Some((from, ink));
        ink
    }

    /// Copia nella lista tutte le strisce, con il mare sceso di `drop` righe.
    fn copy(&self, words: &mut [u16], layout: &Layout, drop: usize) {
        for index in 0..GLINTS {
            let row = glint_line(index).checked_sub(SEA_LINE + drop);
            let glint = row.and_then(|row| self.rows.get(row)?.as_ref());
            if let Some((clocks, _)) = glint {
                layout.aim_glint(words, index, *clocks);
            }
            layout.paint_glint(words, index, glint.map(|glint| &glint.1));
        }
    }
}

#[cfg(test)]
mod tests;
