//! Il sole, la luna e le stelle, dietro alle nuvole e alle colline (ADR 0071).
//!
//! Gli sprite sono tutti occupati, quindi si disegnano nei bitplane dello sfondo, solo nei punti dove si
//! vede il cielo: quello che c'è davanti li copre da sé. Le prime due fasce lasciano liberi per loro
//! qualche colore delle loro tavolozze.
//!
//! Le fasce scorrono e il cielo no: quando una fascia si è spostata di un punto si ridisegna più in là. Una
//! maschera, fatta una volta sola, dice dove si vede il cielo: lì, e solo lì, si può scrivere. Sull'A1200
//! di serie ogni riga conta: la forma nuova cancella da sé quella di prima, se è lì vicino, e delle stelle si toccano
//! solo quelle che luccicano.

use alloc::vec::Vec;

use dinoshark_core::Fixed;

use crate::art::heaven::{MOON, SUN};
use crate::art::{BACKGROUND_WIDTH, BANDS as ALL_BANDS, Backcloth, Band};
use crate::backdrop::{self, PLANE_BYTES, PLANES, ROW_BYTES};
use crate::light::{DAWN_STEPS, SUNRISE};
use crate::view::{BLOCK, Fetch};

/// Le fasce in cui si vede il cielo: le nuvole e le colline.
pub const BANDS: usize = 2;
/// I colori delle stelle, dei raggi del sole e del disco nelle tavolozze delle fasce. Le stelle stanno solo
/// nella prima. Hanno solo i bit degli ultimi due piani: gli altri due si leggono, per sapere dov'è
/// il cielo, ma non si scrivono.
pub const STAR: usize = 0b0100;
pub const RIM: usize = 0b1000;
pub const DISC: usize = 0b1100;

/// Le parole da 32 bit di un piano e di una sua riga.
const PLANE_LONGS: usize = PLANE_BYTES / 4;
const ROW_LONGS: usize = ROW_BYTES / 4;
/// Le parole di tutti i bitplane dello sfondo.
pub const LONGS: usize = PLANE_LONGS * PLANES;

/// La strada del sole, in punti: il centro va da sinistra a destra e sale al più [`arc`] righe
/// sull'orizzonte, dove arriva alla fine della giornata.
const FROM: i32 = 56;
const TO: i32 = 250;
/// Di quante righe il sole, già a metà sull'orizzonte, scende ancora all'inizio della notte: una a quadro.
const SET: u32 = 20;
/// L'angolo in alto a sinistra della luna sullo schermo.
const MOON_PLACE: (i32, i32) = (82, 24);
/// Il punto dello schermo sotto al centro della luna.
pub const MOON_X: i32 = MOON_PLACE.0 + 12;
/// Le stelle sullo schermo: lontane tra loro e dalla luna, e mai sotto la fascia delle nuvole.
const STARS: [(i32, i32); 22] = [
    (14, 18),
    (31, 52),
    (47, 9),
    (58, 74),
    (70, 34),
    (122, 14),
    (128, 63),
    (139, 41),
    (152, 80),
    (161, 22),
    (174, 55),
    (187, 8),
    (196, 36),
    (209, 70),
    (221, 19),
    (233, 47),
    (246, 78),
    (255, 11),
    (268, 32),
    (281, 62),
    (294, 21),
    (309, 45),
];
/// Una stella ogni tante è grande, a croce.
const BIG: usize = 4;
/// I quadri tra un luccichio e l'altro.
const TWINKLE: u32 = 10;

/// Le posizioni dei raggi del sole; il quadro dopo è quello dell'occhiolino.
const TURNS: u32 = 4;
/// Ogni quanti cambi dei raggi il sole fa l'occhiolino, che ne dura `WINK`.
const WINK_EVERY: u32 = 20;
const WINK: u32 = 2;
/// Quanti quadri dello schermo dura mezzo respiro della luna.
const BREATH: u32 = 50;

/// Il quadro del sole o della luna, `frames` quadri dopo l'inizio, con i raggi che si spostano ogni `pace`.
#[must_use]
pub fn face(sky: Sky, frames: u32, pace: u32) -> usize {
    let face = match sky {
        Sky::Sun(..) => {
            let beat = frames / pace;
            if beat % WINK_EVERY < WINK {
                TURNS
            } else {
                beat % TURNS
            }
        }
        Sky::Night(_) => frames / BREATH % 2,
        Sky::Empty => 0,
    };
    usize::try_from(face).unwrap_or(0)
}

/// Che cosa c'è in cielo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    /// Il sole, con il centro lì, sullo schermo che non è salito.
    Sun(i32, i32),
    /// Niente: il cielo è spento nelle impostazioni (ADR 0074).
    Empty,
    /// La luna e le stelle; quella che manca un attimo, perché luccica.
    Night(usize),
}

/// A che punto della giornata, da 0 a 256, il sole ha il centro nel punto `x`.
#[must_use]
pub const fn sun_progress(x: i32) -> i32 {
    256 * (x - FROM) / (TO - FROM)
}

/// Quanto è alto il sole sull'orizzonte, da 0 a 256, con la giornata a `progress` 256esimi: il seno
/// del gioco, da 0,3 a 1 di mezzo giro, con la formula di Bhaskara.
fn height(progress: i32) -> i32 {
    let turn = 77 + 179 * progress / 256;
    let bend = turn * (256 - turn);
    4096 * bend / (327_680 - 4 * bend)
}

/// Di quante righe al più il sole sale sull'orizzonte di `cloth`: 112 al mare, e di meno dove l'orizzonte è più su,
/// perché non esca dallo schermo.
const fn arc(cloth: &Backcloth) -> i32 {
    cloth.horizon * 185 / 256
}

impl Sky {
    /// Il cielo della giornata arrivata a `progress`, da 0 a 1, `night` quadri dopo la fine; `dark` se
    /// i colori sono già quelli della luna.
    #[must_use]
    pub fn of_day(cloth: &Backcloth, progress: Fixed, night: u32, dark: bool, frames: u32) -> Self {
        if dark {
            return Self::twinkling(frames);
        }
        let progress = (progress.raw() >> 8).clamp(0, 256);
        let sunk = i32::try_from(night.min(SET)).unwrap_or(0);
        Self::Sun(
            FROM + (TO - FROM) * progress / 256,
            cloth.horizon - arc(cloth) * height(progress) / 256 + sunk,
        )
    }

    /// Il cielo al passo `step` dell'alba.
    #[must_use]
    pub fn of_dawn(cloth: &Backcloth, step: u32, frames: u32) -> Self {
        debug_assert!(step <= DAWN_STEPS);
        if step <= SUNRISE {
            Self::twinkling(frames)
        } else {
            Self::of_day(cloth, Fixed::ZERO, 0, false, frames)
        }
    }

    fn twinkling(frames: u32) -> Self {
        // Sette e il numero delle stelle non hanno divisori in comune: a turno tocca a tutte.
        let turn = usize::try_from(frames / TWINKLE).unwrap_or(0);
        Self::Night(turn * 7 % STARS.len())
    }
}

/// Una riga di una forma, dal bit più alto: i punti del disco, che hanno tutti e due i bit, e quelli del
/// disco con i raggi.
type Row = (u32, u32);

/// Le righe vuote sopra e sotto una forma: chi si sposta di poco si cancella da sé.
const PAD: usize = 2;

fn shape(rows: &[&str]) -> Vec<Row> {
    let bits = |row: &str, tones: &[u8]| {
        row.bytes()
            .enumerate()
            .filter(|(_, point)| tones.contains(point))
            .fold(0, |bits, (x, _)| bits | 0x8000_0000 >> x)
    };
    let blank = || core::iter::repeat_n((0, 0), PAD);
    let drawn = rows.iter().map(|row| (bits(row, b"2"), bits(row, b"12")));
    blank().chain(drawn).chain(blank()).collect()
}

/// Una riga di una stella: quale stella, dove sta sullo schermo e i suoi punti.
#[derive(Debug, Clone, Copy)]
struct Dot {
    star: usize,
    x: i32,
    y: i32,
    bits: u32,
}

/// Le stelle, riga per riga: una ogni [`BIG`] è una croce, le altre un punto.
fn dots() -> Vec<Dot> {
    let mut dots = Vec::with_capacity(STARS.len() + 2 * STARS.len().div_ceil(BIG));
    for (star, (x, y)) in STARS.into_iter().enumerate() {
        let mut dot = |y, bits| {
            let x = x - 1;
            dots.push(Dot { star, x, y, bits });
        };
        if star % BIG == 0 {
            dot(y - 1, 0x4000_0000);
            dot(y, 0xE000_0000);
            dot(y + 1, 0x4000_0000);
        } else {
            dot(y, 0x4000_0000);
        }
    }
    dots
}

/// Dove sono le prime due fasce: il punto della riga che si vede sul bordo sinistro, e di quante
/// righe sono scese le prime tre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    left: [i32; BANDS],
    drops: [i32; BANDS + 1],
    back: &'static [Band; ALL_BANDS],
}

impl Place {
    fn new(bands: &'static [Band; ALL_BANDS], back: &[Fetch], lift: i32) -> Self {
        let drop = |band: usize| i32::try_from(backdrop::drop(bands[band], lift)).unwrap_or(0);
        Self {
            left: [back[0].edge(), back[1].edge()],
            drops: [drop(0), drop(1), drop(2)],
            back: bands,
        }
    }

    /// Le righe dello schermo in cui si vede la fascia `band`.
    fn lines(&self, band: usize) -> (i32, i32) {
        let start =
            |band: usize| i32::try_from(self.back[band].line).unwrap_or(0) + self.drops[band];
        let first = if band == 0 { 0 } else { start(band) };
        (first, start(band + 1))
    }

    /// Quanto sommare a una riga dello schermo nella fascia `band` per avere quella dei bitplane.
    fn row(&self, band: usize) -> i32 {
        let first = |at: usize| i32::try_from(at).unwrap_or(0);
        first(self.back[band].row) - first(self.back[band].line) - self.drops[band]
    }
}

/// Il cielo disegnato nello sfondo.
#[derive(Debug)]
pub struct Heaven {
    cloth: &'static Backcloth,
    suns: Vec<Vec<Row>>,
    moons: Vec<Vec<Row>>,
    dots: Vec<Dot>,
    /// Dove lo sfondo è vuoto, un bit a punto, per una sola volta dello sfondo che si ripete.
    clear: Vec<u32>,
    shown: Option<(Sky, usize, Place)>,
}

/// Le parole di una riga di `clear`; le sue righe sono quelle delle prime due fasce.
const CLEAR_LONGS: usize = BACKGROUND_WIDTH / 32;
/// Le parole del margine prima dello sfondo.
const MARGIN: usize = BLOCK.unsigned_abs() as usize / 32;
const _: () = assert!(CLEAR_LONGS.is_power_of_two());

impl Heaven {
    /// Guarda dove si vede il cielo nello sfondo `planes` di `cloth`, lungo [`LONGS`], prima di disegnarci.
    #[must_use]
    pub fn new(cloth: &'static Backcloth, planes: &[u32]) -> Self {
        let rows = cloth.bands[BANDS].row;
        let mut clear = Vec::with_capacity(rows * CLEAR_LONGS);
        for row in 0..rows {
            for column in 0..CLEAR_LONGS {
                let at = row * ROW_LONGS + MARGIN + column;
                clear.push(
                    !(0..PLANES).fold(0, |all, plane| all | planes[plane * PLANE_LONGS + at]),
                );
            }
        }
        Self {
            cloth,
            suns: SUN.iter().map(|sun| shape(sun)).collect(),
            moons: MOON.iter().map(|moon| shape(moon)).collect(),
            dots: dots(),
            clear,
            shown: None,
        }
    }

    /// Lo sfondo in cui si disegna.
    #[must_use]
    pub fn cloth(&self) -> &'static Backcloth {
        self.cloth
    }

    /// Disegna `sky`, nel quadro `face` di [`face`], nei bitplane `planes` dello sfondo, con le fasce lette come dice `back` e lo
    /// schermo salito di `lift` righe. Se è già lì non fa niente; restituisce se ha disegnato.
    pub fn show(
        &mut self,
        planes: &mut [u32],
        (sky, face): (Sky, usize),
        back: &[Fetch],
        lift: i32,
    ) -> bool {
        let place = Place::new(&self.cloth.bands, back, lift);
        let before = self.shown.replace((sky, face, place));
        let empty =
            |shown: Option<(Sky, usize, Place)>| matches!(shown, None | Some((Sky::Empty, ..)));
        if before == self.shown || empty(before) && empty(self.shown) {
            return false;
        }
        let Some((low, high)) = planes[2 * PLANE_LONGS..].split_at_mut_checked(PLANE_LONGS) else {
            return false;
        };
        let mut canvas = Canvas {
            low,
            high,
            clear: &self.clear,
        };
        // Quello di prima si cancella, tranne quando ci si ridisegna sopra.
        if let Some((old, old_face, old_place)) = before {
            match (old, sky) {
                (Sky::Sun(..), Sky::Sun(..)) if near((old, old_place), (sky, place)) => {}
                (Sky::Empty, _) => {}
                (Sky::Sun(..), _) => {
                    canvas.body(
                        &old_place,
                        &self.suns[old_face],
                        sun_corner(old, &old_place),
                        false,
                    );
                }
                (Sky::Night(gone), Sky::Night(missing)) if old_place == place => {
                    if face != old_face {
                        // La luna si ridisegna su sé stessa, ma nelle sue parole cancella le stelle vicine.
                        canvas.body(&place, &self.moons[face], MOON_PLACE, true);
                        canvas.stars(&place, &self.dots, |star| star != missing, true);
                    }
                    // Cambiano solo quella che torna e quella che manca.
                    canvas.stars(&place, &self.dots, |star| star == gone, true);
                    canvas.stars(&place, &self.dots, |star| star == missing, false);
                    return true;
                }
                (Sky::Night(_), _) => {
                    canvas.body(&old_place, &self.moons[old_face], MOON_PLACE, false);
                    canvas.stars(&old_place, &self.dots, |_| true, false);
                }
            }
        }
        match sky {
            Sky::Empty => {}
            Sky::Sun(..) => {
                canvas.body(&place, &self.suns[face], sun_corner(sky, &place), true);
            }
            Sky::Night(missing) => {
                canvas.body(&place, &self.moons[face], MOON_PLACE, true);
                canvas.stars(&place, &self.dots, |star| star != missing, true);
            }
        }
        true
    }
}

/// L'angolo in alto a sinistra del sole sullo schermo: scende con l'orizzonte.
fn sun_corner(sky: Sky, place: &Place) -> (i32, i32) {
    let half = i32::try_from(SUN[0].len() / 2).unwrap_or(0);
    match sky {
        Sky::Sun(x, y) => (x - half, y - half + place.drops[1]),
        Sky::Night(_) | Sky::Empty => MOON_PLACE,
    }
}

/// Se disegnare il sole in `new` copre da sé quello in `old`: in ogni fascia deve cadere nelle stesse parole dei
/// bitplane, e le righe di prima devono stare tra quelle che si riscrivono, comprese le [`PAD`] vuote.
/// Si guarda nei bitplane e non sullo schermo: quando lo schermo sale, lì il sole si sposta appena.
fn near((old, from): (Sky, Place), (new, to): (Sky, Place)) -> bool {
    let ((old_x, old_y), (x, y)) = (sun_corner(old, &from), sun_corner(new, &to));
    let size = i32::try_from(SUN[0].len()).unwrap_or(0);
    let pad = i32::try_from(PAD).unwrap_or(0);
    let rows = |place: &Place, band: usize, first: i32, last: i32| {
        let (top, bottom) = place.lines(band);
        let down = place.row(band);
        (first.max(top) + down, last.min(bottom) + down)
    };
    (0..BANDS).all(|band| {
        let (gone, end) = rows(&from, band, old_y, old_y + size);
        let (first, last) = rows(&to, band, y - pad, y + size + pad);
        gone >= end
            || first <= gone
                && end <= last
                && (from.left[band] + old_x) / 32 == (to.left[band] + x) / 32
    })
}

/// I due bitplane in cui si scrive e la maschera del cielo.
struct Canvas<'a> {
    /// Il piano del bit 4 dei colori e quello del bit 8.
    low: &'a mut [u32],
    high: &'a mut [u32],
    clear: &'a [u32],
}

/// Le due parole su cui cadono i punti `bits` spostati a destra di `shift`, meno di 32.
fn spread(bits: u32, shift: u32) -> (u32, u32) {
    (bits >> shift, bits << 1 << (31 - shift))
}

impl Canvas<'_> {
    /// Disegna la forma `rows` con l'angolo in alto a sinistra nel punto `(x, y)` dello schermo, o
    /// rimette il cielo al suo posto se `lit` è falso. Nelle parole che tocca, dove c'è il cielo, resta
    /// solo lei.
    fn body(&mut self, place: &Place, rows: &[Row], (x, y): (i32, i32), lit: bool) {
        let y = y - i32::try_from(PAD).unwrap_or(0);
        let end = y + i32::try_from(rows.len()).unwrap_or(0);
        for band in 0..BANDS {
            let (top, bottom) = place.lines(band);
            let (first, last) = (y.max(top), end.min(bottom));
            let (Ok(skip), Ok(take), Ok(row), Ok(point)) = (
                usize::try_from(first - y),
                usize::try_from(last - first),
                usize::try_from(first + place.row(band)),
                u32::try_from(place.left[band] + x),
            ) else {
                continue;
            };
            let (column, shift) = ((point / 32) as usize, point % 32);
            if take == 0 || column < MARGIN || column + 1 >= ROW_LONGS {
                continue;
            }
            let columns = [column - MARGIN, column + 1 - MARGIN].map(|at| at % CLEAR_LONGS);
            // Una colonna di parole alla volta, con un posto solo che scende: così al 68020 bastano i suoi
            // registri. Dove davanti c'è tutto il resto non si scrive.
            for (side, clear) in columns.into_iter().enumerate() {
                let mut at = row * ROW_LONGS + column + side;
                let mut mask = row * CLEAR_LONGS + clear;
                for &(disc, all) in &rows[skip..skip + take] {
                    let sky = self.clear[mask];
                    if sky != 0 {
                        let (disc, all) = match (lit, side) {
                            (false, _) => (0, 0),
                            (true, 0) => (disc >> shift, all >> shift),
                            (true, _) => (disc << 1 << (31 - shift), all << 1 << (31 - shift)),
                        };
                        let (low, high) = (self.low[at], self.high[at]);
                        self.low[at] = low ^ (low ^ disc) & sky;
                        self.high[at] = high ^ (high ^ all) & sky;
                    }
                    at += ROW_LONGS;
                    mask += CLEAR_LONGS;
                }
            }
        }
    }

    /// Accende le stelle scelte da `chosen`, o le spegne. Stanno solo nella prima fascia e in un piano.
    fn stars(&mut self, place: &Place, dots: &[Dot], chosen: impl Fn(usize) -> bool, lit: bool) {
        let ((_, bottom), down) = (place.lines(0), place.row(0));
        for dot in dots {
            if !chosen(dot.star) || dot.y >= bottom {
                continue;
            }
            let (Ok(row), Ok(point)) = (
                usize::try_from(dot.y + down),
                u32::try_from(place.left[0] + dot.x),
            ) else {
                continue;
            };
            let (column, (left, right)) = ((point / 32) as usize, spread(dot.bits, point % 32));
            for (column, bits) in [(column, left), (column + 1, right)] {
                if bits == 0 || !(MARGIN..ROW_LONGS).contains(&column) {
                    continue;
                }
                let sky = self.clear[row * CLEAR_LONGS + (column - MARGIN) % CLEAR_LONGS];
                let long = &mut self.low[row * ROW_LONGS + column];
                if lit {
                    *long |= bits & sky;
                } else {
                    *long &= !(bits & sky);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
