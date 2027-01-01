//! I colori dell'acqua delle buche e della terra, che il copper cambia riga per riga (ADR 0070 e 0078).
//!
//! Dalla riga [`FIRST`] in giù il livello mostra solo la terra e le buche, e l'acqua ha cinque colori
//! dello scenario che lì non usa nessun altro: uno sfuma dall'azzurro al buio, uno fa i raggi di
//! luce e tre i riflessi, che si accendono a turno e così sembrano scorrere. I disegni non cambiano mai.
//!
//! Quando lo schermo sale l'acqua scende con il livello: ogni riga prende il colore della sua
//! profondità, e le righe sopra la superficie i colori dello scenario.
//!
//! La terra piena si scurisce scendendo allo stesso modo, anche dove non ci sono buche. Lì però i colori si
//! riscrivono solo quando cambiano la luce o l'altezza dello schermo.

use alloc::vec;
use alloc::vec::Vec;

use dinoshark_core::{Level, Tile};

use crate::art::{Moment, SCENERY_COLORS, halves};
use crate::copper::{Layout, POOL_STEP};
use crate::light::{mix, tint};
use crate::view::FINE;
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH, TILE};

/// La prima riga dello schermo in cui il copper cambia i colori dell'acqua: quella dopo l'ultimo posto
/// in cui può cominciare una fascia dello sfondo.
pub const FIRST: usize = 196;
#[allow(clippy::cast_sign_loss)]
pub const LINES: usize = SCREEN_HEIGHT as usize - FIRST;

/// I colori dello scenario dell'acqua: il blu, i raggi e i riflessi. La terra e i ponti non li usano.
pub const WATER: usize = 14;
pub const RAY: usize = 1;
pub const GLINTS: [usize; 3] = [6, 10, 11];
/// Il colore della terra piena.
pub const EARTH: usize = 2;
/// Il colore delle fasce dei ponti sulle buche: una per riga, quindi ne basta uno (ADR 0080).
pub const BOW: usize = 12;
/// Le fasce, dall'alto: la prima riga, quante righe ha ognuna e i colori.
const BOW_TOP: usize = 4;
const BOW_ROWS: usize = 3;
const BOWS: [usize; 6] = [10, 11, 12, 7, 13, 14];

/// Quanto sono profonde le buche, in righe, e la riga della casella in cima dove comincia la schiuma.
const DEPTHS: usize = 64;
const SURFACE: usize = 7;
/// La riga dello schermo della cima delle buche, quando è fermo in basso.
const TOP: i32 = SCREEN_HEIGHT - 2 * TILE;

/// Il blu a ogni profondità di queste: in mezzo si sfuma.
const DEEP: [(usize, u32); 5] = [
    (SURFACE, 0x7F_D4F2),
    (16, 0x4F_A6EC),
    (30, 0x3A_72D6),
    (46, 0x2A_449C),
    (63, 0x20_2458),
];
/// La luce dei raggi, e quanta se ne vede in 256esimi: cresce sotto la superficie e si perde.
const SUN: u32 = 0xC8_F4FF;
const RAYS: [(usize, u32); 4] = [(SURFACE, 0), (18, 72), (34, 44), (58, 0)];
/// Il cielo si specchia nell'acqua fino a questa profondità, in 256esimi in superficie.
const MIRROR: usize = 24;
const MIRRORED: u32 = 112;
/// La luce dei riflessi.
const SHINE: u32 = 0xFF_F8E4;

/// I riflessi hanno un colore ogni otto righe, per ognuna delle otto luci.
const BUCKET: usize = 8;
const BUCKETS: usize = DEPTHS / BUCKET;
const _: () = assert!(LINES.is_multiple_of(2));
const LEVELS: usize = 8;
/// La luce di un riflesso nel suo giro di 32 passi: ogni colore è un terzo di giro dopo quello prima.
const PULSE: [u8; 32] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 7, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0,
];
const TURNS: [usize; 3] = [0, 21, 11];
/// Di quante righe si sposta la sfumatura: le onde di luce che scendono verso il fondo.
const RIPPLE: [i8; 16] = [0, 1, 2, 3, 3, 2, 1, 0, 0, -1, -2, -3, -3, -2, -1, 0];

const fn channel_mix(from: u32, to: u32, amount: u32) -> u32 {
    let mut out = 0;
    let mut shift = 0;
    while shift < 24 {
        let (a, b) = (from >> shift & 0xFF, to >> shift & 0xFF);
        out |= ((a * (256 - amount) + b * amount + 128) >> 8) << shift;
        shift += 8;
    }
    out
}

/// La terra in fondo, e la riga da cui comincia a scurirsi: più su è quella dello scenario, come nelle
/// piattaforme.
const DEEP_EARTH: u32 = 0x34_2340;
const GRASS: usize = 8;

/// La terra a ogni profondità, a mezzogiorno.
static SOIL: [u32; DEPTHS] = {
    let mut all = [SCENERY_COLORS[EARTH - 1]; DEPTHS];
    let mut depth = GRASS;
    while depth < DEPTHS {
        let amount = part(depth, GRASS, DEPTHS - 1);
        all[depth] = channel_mix(SCENERY_COLORS[EARTH - 1], DEEP_EARTH, amount);
        depth += 1;
    }
    all
};

/// Il blu e i raggi a ogni profondità, a mezzogiorno: li calcola il compilatore.
static NOON: [[u32; 2]; DEPTHS] = {
    let mut all = [[0; 2]; DEPTHS];
    let mut depth = SURFACE;
    while depth < DEPTHS {
        let mut stop = 0;
        while stop + 2 < DEEP.len() && depth > DEEP[stop + 1].0 {
            stop += 1;
        }
        let ((from, a), (to, b)) = (DEEP[stop], DEEP[stop + 1]);
        let water = channel_mix(a, b, part(depth, from, to));
        let mut stop = 0;
        while stop + 2 < RAYS.len() && depth > RAYS[stop + 1].0 {
            stop += 1;
        }
        let ((from, a), (to, b)) = (RAYS[stop], RAYS[stop + 1]);
        let amount = part(depth, from, to);
        let ray = (a * (256 - amount) + b * amount) >> 8;
        all[depth] = [water, channel_mix(water, SUN, ray)];
        depth += 1;
    }
    all
};

/// Dove sta `depth` tra `from` e `to`, in 256esimi.
#[allow(clippy::cast_possible_truncation)]
const fn part(depth: usize, from: usize, to: usize) -> u32 {
    let at = 256 * (depth - from) / (to - from);
    if at > 256 { 256 } else { at as u32 }
}

/// Quanto cielo si specchia a ogni profondità. Le divisioni le fa il compilatore: il 68020 ci mette molto.
static MIRRORS: [u32; MIRROR] = {
    let mut all = [0; MIRROR];
    let mut depth = SURFACE;
    while depth < MIRROR {
        all[depth] = (MIRRORED * (256 - part(depth, SURFACE, MIRROR))) >> 8;
        depth += 1;
    }
    all
};

/// Le parole di una riga nella lista del copper, dal valore del blu: blu, raggi, un riflesso, la terra e il
/// ponte, le metà alte e poi, sei istruzioni dopo, le basse.
const HALF: usize = 12;
/// Dal blu alla terra.
const TO_EARTH: usize = 6;
/// E al ponte.
const TO_BOW: usize = 8;

/// I colori dell'acqua con la luce di adesso, pronti per la lista. Le tabelle stanno nell'arena: nella pila
/// del programma, che è di 16 KB, non c'è posto.
#[derive(Debug, Clone)]
pub struct Pool {
    /// A ogni profondità le metà alte e poi le basse di blu e raggi.
    shades: Vec<[u16; 4]>,
    /// I riflessi: per ogni gruppo di righe e ogni luce la metà alta e la bassa. Nel primo gruppo, che è
    /// sopra l'acqua, al posto delle luci ci sono i tre colori dello scenario.
    glints: Vec<[[u16; 2]; LEVELS]>,
    /// La terra a ogni profondità, la metà alta e la bassa; lo schermo di quanto era salito quando si è
    /// scritta, e quante metà delle righe mancano.
    soil: Vec<[u16; 2]>,
    /// Le fasce dei ponti a ogni profondità, allo stesso modo: si scrivono insieme alla terra.
    bows: Vec<[u16; 2]>,
    /// Se il livello ha un ponte su una buca: senza, le fasce non servono.
    bridged: bool,
    soil_lift: i32,
    soil_left: usize,
    /// Il momento dei colori, e quello verso cui vanno con il prossimo gruppo di righe da rifare.
    moment: Option<usize>,
    next: Option<(usize, usize)>,
    /// Le buche del livello: da che punto a che punto vanno, in quarti.
    pits: Vec<(i32, i32)>,
    /// Se nell'ultimo quadro se ne vedeva una.
    seen: bool,
    /// Quale dei tre riflessi si rifà in questo quadro.
    turn: usize,
    /// Con le onde ferme, di quanto era salito lo schermo e quanti quadri mancano a riscrivere tutto.
    lift: i32,
    left: usize,
}

/// In quanti quadri [`Pool::show`] riscrive tutte le righe e tutti i riflessi.
const ROUND: usize = 6;

impl Pool {
    /// L'acqua delle buche di `level`.
    #[must_use]
    pub fn new(level: &Level) -> Self {
        let side = FINE * TILE;
        let pits = level.pits();
        Self {
            shades: vec![[0; 4]; DEPTHS],
            glints: vec![[[0; 2]; LEVELS]; BUCKETS],
            soil: vec![[0; 2]; DEPTHS],
            bows: vec![[0; 2]; DEPTHS],
            bridged: pits
                .iter()
                .any(|pit| (pit.left..pit.right).any(|x| level.tile(x, pit.top) == Tile::Bridge)),
            soil_lift: 0,
            soil_left: 0,
            moment: None,
            next: None,
            pits: pits
                .iter()
                .map(|pit| (side * pit.left, side * pit.right))
                .collect(),
            seen: false,
            turn: 0,
            lift: 0,
            left: 0,
        }
    }

    /// Se con lo schermo a `scroll`, in quarti, si vede una buca.
    #[must_use]
    pub fn in_view(&self, scroll: i32) -> bool {
        let end = scroll + FINE * SCREEN_WIDTH;
        self.pits
            .iter()
            .any(|&(left, right)| left < end && right > scroll)
    }

    /// Porta i colori verso il momento `index` di `moments`: la prima volta tutti insieme, poi un gruppo di
    /// righe per chiamata, perché l'A1200 di serie ha poco tempo.
    pub fn light(&mut self, moments: &[Moment], index: usize) {
        if self.moment.is_none() {
            for bucket in 0..BUCKETS {
                self.bucket(moments[index], bucket);
            }
            self.moment = Some(index);
        } else if let Some((target, bucket)) = self.next {
            self.bucket(moments[target], bucket);
            if bucket + 1 < BUCKETS {
                self.next = Some((target, bucket + 1));
            } else {
                self.next = None;
                self.moment = Some(target);
            }
        } else if self.moment != Some(index) {
            self.next = Some((index, 0));
        }
    }

    /// Rifà i colori delle otto righe del gruppo `bucket` con la luce di `moment`.
    fn bucket(&mut self, moment: Moment, bucket: usize) {
        self.left = ROUND;
        if bucket + 1 == BUCKETS {
            self.soil_left = 2;
        }
        let plain = |pen: usize| halves(tint(SCENERY_COLORS[pen - 1], moment.light));
        let first = bucket * BUCKET;
        let mut middle = 0;
        for depth in first..first + BUCKET {
            let [water, ray] = if depth < SURFACE {
                [plain(WATER), plain(RAY)]
            } else {
                let [mut water, mut ray] = NOON[depth].map(|colour| tint(colour, moment.light));
                if let Some(&amount) = MIRRORS.get(depth) {
                    water = mix(water, moment.horizon, amount);
                    ray = mix(ray, moment.horizon, amount);
                }
                middle = if depth == first + BUCKET / 2 {
                    water
                } else {
                    middle
                };
                [halves(water), halves(ray)]
            };
            self.shades[depth] = [water.0, ray.0, water.1, ray.1];
            let (high, low) = halves(tint(SOIL[depth], moment.light));
            self.soil[depth] = [high, low];
            let band = depth.checked_sub(BOW_TOP).map(|row| row / BOW_ROWS);
            let pen = band.and_then(|band| BOWS.get(band));
            let pen = pen.filter(|_| self.bridged).unwrap_or(&BOW);
            let (high, low) = plain(*pen);
            self.bows[depth] = [high, low];
        }
        if bucket == 0 {
            for (glint, pen) in self.glints[0].iter_mut().zip(GLINTS) {
                let (high, low) = plain(pen);
                *glint = [high, low];
            }
            return;
        }
        // Più giù la luce arriva meno: i riflessi si spengono con la profondità.
        let shine = mix(tint(SHINE, moment.light), moment.horizon, 64);
        for (level, glint) in (0u32..).zip(&mut self.glints[bucket]) {
            let fade = 36 - 4 * u32::try_from(bucket).unwrap_or(0);
            let (high, low) = halves(mix(middle, shine, level * fade));
            *glint = [high, low];
        }
    }

    /// Scrive nella lista `words` la terra con lo schermo salito di `lift`, prima la metà di sotto e al quadro dopo
    /// quella di sopra: solo se è cambiata tutta la luce o l'altezza dello schermo. Una riga sì e una no si
    /// vedrebbe a strisce.
    pub fn show_earth(&mut self, words: &mut [u16], layout: &Layout, lift: i32) {
        if lift != self.soil_lift {
            // Le fasce dei ponti sono nette: se non scendono insieme al disegno si vede. Bastano le righe di
            // prima e quelle di adesso.
            let [from, to] = [self.soil_lift.min(lift), self.soil_lift.max(lift)]
                .map(|lift| usize::try_from(TOP + lift).unwrap_or(0) + BOW_TOP);
            let end = if self.bridged {
                (to + BOW_ROWS * BOWS.len()).min(FIRST + LINES)
            } else {
                0
            };
            let top = usize::try_from(TOP + lift).unwrap_or(0);
            for line in from.max(FIRST)..end {
                let [high, low] = self.bows[line.saturating_sub(top).min(DEPTHS - 1)];
                let at = layout.pool_line(line - FIRST) + TO_BOW;
                if let Some(pen) = words.get_mut(at..=at + HALF) {
                    pen[0] = high;
                    pen[HALF] = low;
                }
            }
            self.soil_lift = lift;
            self.soil_left = 2;
        }
        let Some(half) = self.soil_left.checked_sub(1) else {
            return;
        };
        self.soil_left = half;
        let top = usize::try_from(TOP + lift).unwrap_or(0);
        let first = half * (LINES / 2);
        for row in first..first + LINES / 2 {
            let depth = (FIRST + row).saturating_sub(top).min(DEPTHS - 1);
            let at = layout.pool_line(row);
            for (to, [high, low]) in [(TO_EARTH, self.soil[depth]), (TO_BOW, self.bows[depth])] {
                if let Some(line) = words.get_mut(at + to..=at + to + HALF) {
                    line[0] = high;
                    line[HALF] = low;
                }
            }
        }
    }

    /// Scrive nella lista `words` i colori del quadro `frame` con lo schermo salito di `lift`, se si vede
    /// una buca, come dice `seen`. Ogni quadro si rifanno metà delle sfumature e un terzo dei riflessi: le onde
    /// sono lente, e se intanto lo schermo sale una riga resta indietro di poco. Tutto insieme si scrive solo
    /// quando l'acqua ricompare.
    ///
    /// Senza `frame` le onde stanno ferme, e si scrive solo se cambiano la luce o l'altezza dello schermo.
    pub fn show(
        &mut self,
        words: &mut [u16],
        layout: &Layout,
        (lift, seen): (i32, bool),
        frame: Option<u32>,
    ) {
        let every = seen && !self.seen;
        self.seen = seen;
        if !seen {
            return;
        }
        if frame.is_some() || every || lift != self.lift {
            self.left = ROUND;
        } else if self.left == 0 {
            return;
        }
        self.lift = lift;
        self.left -= 1;
        let time = usize::try_from(frame.unwrap_or(0) & 0xFFFF).unwrap_or(0);
        let half = if frame.is_some() { time } else { self.left } % 2;
        let top = usize::try_from(TOP + lift).unwrap_or(0);
        let depth = |row: usize| (FIRST + row).saturating_sub(top).min(DEPTHS - 1);
        self.turn = if self.turn == 2 { 0 } else { self.turn + 1 };
        let rows = if every { 0..2 } else { half..half + 1 };
        // I posti nella lista sono in due tratti, e dentro ognuno basta una somma per passare alla riga dopo.
        let phase = 16 - time / 8 % 16;
        for first in rows {
            for (rows, mut at) in layout.pool_runs(first, 2) {
                for row in rows.step_by(2) {
                    let shade = &self.shades[rippled(depth(row), phase)];
                    if let Some(line) = words.get_mut(at..at + HALF + 3) {
                        line[0] = shade[0];
                        line[2] = shade[1];
                        line[HALF] = shade[2];
                        line[HALF + 2] = shade[3];
                    }
                    at += 2 * POOL_STEP;
                }
            }
        }
        let pens = if every {
            0..3
        } else {
            self.turn..self.turn + 1
        };
        for pen in pens {
            let level = usize::from(PULSE[(time / 2 + TURNS[pen]) % 32]);
            for (rows, at) in layout.pool_runs(pen, 3) {
                let mut at = at + 4;
                for row in rows.step_by(3) {
                    let bucket = depth(row) / BUCKET;
                    let glint = self.glints[bucket][if bucket == 0 { pen } else { level }];
                    if let Some(line) = words.get_mut(at..=at + HALF) {
                        line[0] = glint[0];
                        line[HALF] = glint[1];
                    }
                    at += 3 * POOL_STEP;
                }
            }
        }
    }
}

/// La profondità di cui la riga `depth` prende il colore con le onde arrivate a `phase`, da 1 a 16: la
/// spostano di poco, mai sopra la superficie.
fn rippled(depth: usize, phase: usize) -> usize {
    if depth <= SURFACE {
        return depth;
    }
    let wave = RIPPLE[(depth + phase) % 16];
    depth
        .saturating_add_signed(isize::from(wave))
        .clamp(SURFACE, DEPTHS - 1)
}

#[cfg(test)]
mod tests;
