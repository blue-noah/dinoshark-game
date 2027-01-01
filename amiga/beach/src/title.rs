//! La schermata iniziale (ADR 0063): 256 colori in otto bitplane, e molti di più sullo schermo,
//! perché il copper cambia i primi a ogni riga.
//!
//! I posti da 0 a 31 sono vivi: il cielo, l'interno di ogni lettera, i toni del mare e START
//! prendono un colore diverso per riga, e a ogni quadro la luce ci passa sopra. Arcobaleno, prato e
//! riflessi hanno invece i colori in giro: i punti stanno fermi e scorre la tavolozza. Il resto è
//! fermo, con i bordi già sfumati nel disegno.

use alloc::vec::Vec;

use dinoshark_core::Difficulty;

use crate::art::title::{
    LETTER_LINES, LETTER_TONES, LETTERING, RAINBOW, SKY, START_LINES, START_TONES, STEP_AT, STILL,
    SWAY, SWAY_AT, SWELL,
};
use crate::art::{Pose, SPRITE_COLORS, halves};
use crate::copper::{END, register};
use crate::joystick::Stick;
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// L'immagine e i passi delle lettere, per il file dei dati (vedi `title.py`): dopo i bitplane
/// dell'immagine ci sono i ritagli.
#[cfg(not(target_arch = "m68k"))]
pub mod source {
    pub static PICTURE: &[u8] = include_bytes!("art/title.bin");
    pub static STEPS: &[u8] = include_bytes!("art/letters.bin");
}
pub const PLANES: usize = 8;
#[allow(clippy::cast_sign_loss)]
const LINES: usize = SCREEN_HEIGHT as usize;
#[allow(clippy::cast_sign_loss)]
pub const ROW_BYTES: usize = SCREEN_WIDTH as usize / 8;
const PLANE_BYTES: usize = ROW_BYTES * LINES;
/// I byte di tutti i bitplane.
pub const BYTES: usize = PLANE_BYTES * PLANES;

/// Dove sta la scritta della difficoltà: il primo byte di ogni riga, la prima riga, i byte e le righe.
const LABEL_LEFT: usize = 13;
const LABEL_TOP: usize = 242;
const LABEL_BYTES: usize = 14;
const LABEL_ROWS: usize = 13;

/// I posti della tavolozza, come in `title.py`.
const LETTERS: usize = 1;
const SEA: usize = 10;
const LETTERING_AT: usize = 13;
const RAINBOW_AT: usize = 32;
const SPRITES: usize = 64;
const MEADOW: usize = 80;
const GLINTS: usize = 96;
const STILL_AT: usize = 112;

/// Le lettere a destra cambiano nel margine sinistro, prima che il pennello ci arrivi; queste, le
/// prime, dopo che ci è passato.
const LEFT_LETTERS: usize = 4;
/// Il mare: la prima riga e i tre toni, con la luce che prendono sull'onda.
const SEA_TOP: usize = 139;
const SEA_TONES: [u32; 3] = [0x02_8CBC, 0x05_C0D6, 0x63_EBEF];
const SEA_LIGHT: u32 = 0xB8_FBFF;
const GLINT_TONES: [u32; 2] = [0xA8_F6F8, 0xFF_FFFF];
const MEADOW_TONES: [u32; 2] = [0x8F_D043, 0xC8_F272];
const WHITE: u32 = 0xFF_FFFF;

/// La prima riga della finestra PAL.
const TOP: usize = 0x2C;
/// Bordo nero e colori a gruppi di 32; con `LOCT` si scrivono i 4 bit bassi (vedi [`crate::copper`]).
const BPLCON3: u16 = 0x0020;
const LOCT: u16 = 0x0200;

/// Il colore tra `from` e `to`: `part` 256esimi di strada.
#[must_use]
pub fn mix(from: u32, to: u32, part: u32) -> u32 {
    let part = part.min(256);
    [16, 8, 0].into_iter().fold(0, |colour, shift| {
        let (a, b) = (from >> shift & 0xFF, to >> shift & 0xFF);
        colour << 8 | (a * (256 - part) + b * part) >> 8
    })
}

/// Un'onda morbida: da 0 a 256 e ritorno mentre `phase` fa il giro da 0 a 255.
#[must_use]
pub fn wave(phase: u32) -> u32 {
    let up = ((phase & 0xFF).abs_diff(128)) * 2;
    (up * up * (768 - 2 * up)) >> 16
}

/// Un colore pronto per i registri: la metà alta e la bassa.
type Halves = (u16, u16);

/// I passi di luce di una lettera: da spenta a quasi bianca.
const GLOW: usize = 9;
const START_GLOW: usize = 16;
const SEA_LEVELS: usize = 32;
/// I passi di luce di una riga dell'arcobaleno, e ogni quanti quadri doppi la luce lo attraversa.
const RAINBOW_GLOW: usize = 8;
const RAINBOW_WAVE: usize = 110;
/// I colori di un giro: più dei posti, così scorre dolcemente.
const TURN: usize = 64;

/// Tutti i colori che servono, calcolati una volta sola: a ogni quadro si copiano e basta.
pub struct Shades {
    letters: [Vec<[Halves; GLOW]>; LETTER_LINES.len()],
    start: Vec<[Halves; START_GLOW]>,
    sea: [[Halves; SEA_LEVELS]; SEA_TONES.len()],
    rainbow: [[Halves; RAINBOW_GLOW]; RAINBOW.len()],
    glints: [Halves; TURN],
    meadow: [Halves; TURN],
}

/// Il colore alla riga `line` di una lettera alta da `top` a `bottom`: due toni netti, che si schiariscono
/// in cima e si scuriscono in fondo.
fn body(tones: [u32; 4], (top, bottom): (usize, usize), line: usize) -> u32 {
    let [light, full, low, dark] = tones;
    let at = part(1000 * (line - top), bottom - top);
    match at {
        ..200 => mix(light, full, at * 256 / 200),
        200..500 => full,
        500..560 => mix(full, low, (at - 500) * 256 / 60),
        560..820 => low,
        _ => mix(low, dark, (at - 820) * 256 / 180),
    }
}

fn part(value: usize, whole: usize) -> u32 {
    u32::try_from(value / whole.max(1)).unwrap_or(0)
}

/// Le righe di una lettera, ognuna con `N` passi di luce, l'ultimo `most` 256esimi di bianco.
fn glowing<const N: usize>(
    tones: [u32; 4],
    lines: (usize, usize),
    most: usize,
) -> Vec<[Halves; N]> {
    (lines.0..lines.1)
        .map(|line| {
            let colour = body(tones, lines, line);
            core::array::from_fn(|step| halves(mix(colour, WHITE, part(step * most, N - 1))))
        })
        .collect()
}

impl Default for Shades {
    fn default() -> Self {
        let round = |[low, high]: [u32; 2], power: u32| {
            core::array::from_fn(|step| {
                let glow = wave(part(256 * step, TURN));
                let glow = (1..power).fold(glow, |all, _| (all * glow) >> 8);
                halves(mix(low, high, glow))
            })
        };
        Self {
            letters: core::array::from_fn(|letter| {
                glowing(LETTER_TONES[letter], LETTER_LINES[letter], 205)
            }),
            start: glowing(START_TONES, START_LINES, 220),
            sea: SEA_TONES.map(|tone| {
                core::array::from_fn(|step| {
                    halves(mix(tone, SEA_LIGHT, part(step * 36, SEA_LEVELS - 1)))
                })
            }),
            rainbow: RAINBOW.map(|colour| {
                core::array::from_fn(|glow| {
                    halves(mix(colour, WHITE, part(glow * 154, RAINBOW_GLOW - 1)))
                })
            }),
            glints: round(GLINT_TONES, 2),
            meadow: round(MEADOW_TONES, 3),
        }
    }
}

/// Dove stanno nella lista le due metà di un colore.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Slot {
    high: u16,
    low: u16,
}

impl Slot {
    fn put(self, words: &mut [u16], (high, low): Halves) {
        words[usize::from(self.high)] = high;
        words[usize::from(self.low)] = low;
    }
}

/// Dove stanno nella lista le cose che cambiano a ogni quadro.
pub struct Layout {
    sprites_at: usize,
    /// I colori caricati in cima, uno per posto.
    palette: Vec<Slot>,
    /// Per ogni lettera, le sue righe.
    letters: [Vec<Slot>; LETTER_LINES.len()],
    start: [Vec<Slot>; 5],
    sea: [Vec<Slot>; SEA_TONES.len()],
}

impl Shades {
    /// Restituisce la memoria delle tabelle: da qui non c'è più niente da animare.
    pub fn forget(&mut self) {
        self.letters = Default::default();
        self.start = Vec::new();
    }
}

impl Layout {
    /// Come [`Shades::forget`].
    pub fn forget(&mut self) {
        self.palette = Vec::new();
        self.letters = Default::default();
        self.start = Default::default();
        self.sea = Default::default();
    }
}

struct List(Vec<u16>);

impl List {
    fn mov(&mut self, register: u16, value: u16) -> usize {
        self.0.extend([register, value]);
        self.0.len() - 1
    }

    fn pointers(&mut self, first: u16, addresses: impl Iterator<Item = u32>) -> usize {
        let start = self.0.len() + 1;
        for (register, address) in (first..).step_by(4).zip(addresses) {
            self.mov(register, word(address >> 16));
            self.mov(register + 2, word(address & 0xFFFF));
        }
        start
    }

    /// Aspetta il punto `across` (in cicli) della riga `line` dello schermo.
    fn wait(&mut self, line: usize, across: u16) {
        let row = u16::try_from((TOP + line) & 0xFF).unwrap_or(0);
        self.0.extend([row << 8 | across | 1, 0xFFFE]);
    }

    /// Scrive insieme i colori `colours`, tutti dello stesso banco di 32: prima le metà alte, poi le
    /// basse, così i cambi di `BPLCON3` sono due soli.
    fn colours(&mut self, bank: usize, colours: &[(usize, u32)]) -> Vec<Slot> {
        let base = BPLCON3 | u16::try_from(bank << 13).unwrap_or(0);
        let mut slots = Vec::with_capacity(colours.len());
        let register = |index: usize| register::COLOR00 + u16::try_from(2 * index).unwrap_or(0);
        self.mov(register::BPLCON3, base);
        for (index, colour) in colours {
            let high = self.mov(register(*index), halves(*colour).0);
            slots.push(Slot {
                high: place(high),
                low: 0,
            });
        }
        self.mov(register::BPLCON3, base | LOCT);
        for (slot, (index, colour)) in slots.iter_mut().zip(colours) {
            slot.low = place(self.mov(register(*index), halves(*colour).1));
        }
        slots
    }
}

fn word(value: u32) -> u16 {
    u16::try_from(value).unwrap_or(0)
}

fn place(at: usize) -> u16 {
    u16::try_from(at).unwrap_or(0)
}

/// La tavolozza all'inizio del quadro; i posti che girano e quelli vivi li
/// riempie [`Layout::light`].
fn palette() -> [u32; 256] {
    core::array::from_fn(|index| match index {
        LETTERING_AT..RAINBOW_AT => LETTERING.get(index - LETTERING_AT).copied().unwrap_or(0),
        SPRITES..MEADOW => index
            .checked_sub(SPRITES + 1)
            .map_or(0, |at| SPRITE_COLORS[at]),
        STILL_AT.. => STILL[index - STILL_AT],
        _ => 0,
    })
}

/// La lista per i bitplane all'indirizzo di Chip `planes`.
#[must_use]
pub fn build(planes: u32) -> (Vec<u16>, Layout) {
    let mut list = List(Vec::new());
    list.mov(register::DIWSTRT, 0x2C81);
    list.mov(register::DIWSTOP, 0x2CC1);
    // Cinque blocchi da 64 punti: lo schermo non scorre e non serve quello prima del bordo.
    list.mov(register::DDFSTRT, 0x0038);
    list.mov(register::DDFSTOP, 0x00B8);
    // Otto bitplane (`BPU3`), un playfield solo, gli sprite davanti e nei colori da 64.
    list.mov(register::BPLCON0, 0x0211);
    list.mov(register::BPLCON1, 0);
    list.mov(register::BPLCON2, 0x0224);
    list.mov(register::BPLCON4, 0x0054);
    list.mov(register::FMODE, 0x000F);
    list.mov(register::BPL1MOD, 0);
    list.mov(register::BPL2MOD, 0);
    let plane = u32::try_from(PLANE_BYTES).unwrap_or(0);
    list.pointers(
        register::BPL1PTH,
        (0..8).map(|index| planes + index * plane),
    );
    let sprites_at = list.pointers(register::SPR0PTH, [0; 8].into_iter());
    let colours = palette();
    let mut slots = Vec::with_capacity(colours.len());
    for bank in 0..8 {
        let bank_colours: [(usize, u32); 32] =
            core::array::from_fn(|index| (index, colours[32 * bank + index]));
        slots.extend(list.colours(bank, &bank_colours));
    }
    let mut layout = Layout {
        sprites_at,
        palette: slots,
        letters: core::array::from_fn(|_| Vec::new()),
        start: core::array::from_fn(|_| Vec::new()),
        sea: core::array::from_fn(|_| Vec::new()),
    };
    for line in 0..LINES {
        layout.line(&mut list, line);
    }
    list.0.extend(END);
    (list.0, layout)
}

/// Il posto nella lista di un colore vivo, per rimetterlo dopo dove serve.
enum Live {
    Fixed,
    Letter(usize),
    Start(usize),
    Sea(usize),
}

impl Layout {
    /// Aggiunge i cambi di colore per la riga `line`: quasi tutti nel margine prima della riga.
    fn line(&mut self, list: &mut List, line: usize) {
        let mut early = Vec::new();
        let mut late = Vec::new();
        if let Some(sky) = SKY.get(line) {
            early.push((0, *sky, Live::Fixed));
        }
        for (letter, (top, bottom)) in LETTER_LINES.into_iter().enumerate() {
            if (top..bottom).contains(&line) {
                let side = if letter < LEFT_LETTERS {
                    &mut late
                } else {
                    &mut early
                };
                side.push((LETTERS + letter, 0, Live::Letter(letter)));
            }
        }
        if (START_LINES.0..START_LINES.1).contains(&line) {
            early.extend((0..5).map(|letter| (LETTERS + letter, 0, Live::Start(letter))));
        }
        if (SEA_TOP..SEA_TOP + SWELL.len()).contains(&line) {
            early.extend((0..3).map(|tone| (SEA + tone, 0, Live::Sea(tone))));
        }
        // Le lettere di sinistra per questa riga si cambiano già a metà di quella prima. Le attese
        // devono salire: prima la metà, poi la fine.
        for (across, group) in [(0x88, late), (0xDE, early)] {
            if group.is_empty() {
                continue;
            }
            if let Some(before) = line.checked_sub(1) {
                list.wait(before, across);
            }
            let colours: Vec<(usize, u32)> = group.iter().map(|(at, rgb, _)| (*at, *rgb)).collect();
            for (slot, (_, _, live)) in list.colours(0, &colours).into_iter().zip(group) {
                match live {
                    Live::Fixed => {}
                    Live::Letter(letter) => self.letters[letter].push(slot),
                    Live::Start(letter) => self.start[letter].push(slot),
                    Live::Sea(tone) => self.sea[tone].push(slot),
                }
            }
        }
    }

    /// Punta gli otto sprite.
    pub fn point_sprites(&self, words: &mut [u16], sprites: [u32; 8]) {
        for (index, address) in sprites.into_iter().enumerate() {
            let at = self.sprites_at + 4 * index;
            words[at] = word(address >> 16);
            words[at + 2] = word(address & 0xFFFF);
        }
    }

    /// Tutti i colori del quadro `frame`: la luce passa sulle lettere, l'arcobaleno gira, il mare
    /// ondeggia, il vento muove il prato e START pulsa.
    pub fn light(&self, words: &mut [u16], shades: &Shades, frame: u32) {
        for (letter, slots) in self.letters.iter().enumerate() {
            for (row, slot) in slots.iter().enumerate() {
                let glow = title_glare(letter, row, frame);
                slot.put(words, shades.letters[letter][row][glow]);
            }
        }
        self.start(words, shades, frame);
        self.sea(words, shades, frame);
        self.turn(words, shades, frame);
    }

    /// Porta i colori dal quadro prima di `frame` a `frame`. Delle lettere tocca solo le righe su cui
    /// passa la luce. Se la macchina non è `fast`, mare e START si danno il cambio, un quadro
    /// ciascuno: tutto insieme non entra in un quadro dell'A1200 di serie.
    pub fn live(&self, words: &mut [u16], shades: &Shades, frame: u32, fast: bool) {
        for (letter, slots) in self.letters.iter().enumerate() {
            for row in lit_rows(letter, slots.len(), frame) {
                let glow = title_glare(letter, row, frame);
                slots[row].put(words, shades.letters[letter][row][glow]);
            }
        }
        if fast || frame % 2 == 0 {
            self.sea(words, shades, frame);
        }
        if fast || frame % 2 == 1 {
            self.start(words, shades, frame);
            self.turn(words, shades, frame);
        }
    }

    fn start(&self, words: &mut [u16], shades: &Shades, frame: u32) {
        let moved = usize::try_from(frame).unwrap_or(0) * 8 / 5;
        let pulse = part(wave(frame * 256 / 70) as usize * 3, 256) as usize;
        for (letter, slots) in self.start.iter().enumerate() {
            for (row, (slot, shades)) in slots.iter().zip(&shades.start).enumerate() {
                let glow = glare(10 * letter + row, moved, 110) * 3 / 2 + pulse;
                slot.put(words, shades[glow.min(START_GLOW - 1)]);
            }
        }
    }

    fn sea(&self, words: &mut [u16], shades: &Shades, frame: u32) {
        for (row, swell) in SWELL.iter().enumerate() {
            let swell = wave(u32::from(*swell).wrapping_sub(frame * 3)) as usize;
            let level = swell * (SEA_LEVELS - 1) / 256;
            for (slots, shades) in self.sea.iter().zip(&shades.sea) {
                slots[row].put(words, shades[level]);
            }
        }
    }

    /// I colori in giro: arcobaleno, riflessi e prato.
    fn turn(&self, words: &mut [u16], shades: &Shades, frame: u32) {
        let step = usize::try_from(frame).unwrap_or(0);
        // Le fasce restano al loro posto: una luce le attraversa da dentro a fuori, e poi riposa.
        let gone = step / 2 % RAINBOW_WAVE;
        for (index, shades) in shades.rainbow.iter().enumerate() {
            let far = (index + gone).abs_diff(RAINBOW.len() + RAINBOW_GLOW - 2);
            let glow = (RAINBOW_GLOW - 1).saturating_sub(far);
            self.palette[RAINBOW_AT + index].put(words, shades[glow]);
        }
        for index in 0..16 {
            let turn = |speed: usize| (4 * index + TURN - step / speed % TURN) % TURN;
            // I riflessi lampeggiano svelti, la folata di vento attraversa il prato con calma.
            self.palette[GLINTS + index].put(words, shades.glints[turn(1)]);
            self.palette[MEADOW + index].put(words, shades.meadow[turn(2)]);
        }
    }
}

/// La luce che attraversa il titolo: torna dopo 330 righe, e ne percorre 12 ogni 5 quadri.
const SWEEP: usize = 330;
/// Di quante righe la luce di una lettera è in ritardo sulla precedente.
const SLANT: usize = 17;
/// Fin dove arriva la luce, sopra e sotto il suo centro.
const REACH: usize = 11;

fn swept(frame: u32) -> usize {
    usize::try_from(frame).unwrap_or(0) * 12 / 5 % SWEEP
}

/// Quanta luce ha la riga `row` della lettera `letter` del titolo.
fn title_glare(letter: usize, row: usize, frame: u32) -> usize {
    glare(
        LETTER_LINES[letter].0 + SLANT * letter + row,
        swept(frame),
        SWEEP,
    )
}

/// Le righe della lettera `letter`, alta `rows`, che hanno luce al quadro `frame` o l'avevano a
/// quello prima.
fn lit_rows(letter: usize, rows: usize, frame: u32) -> core::ops::Range<usize> {
    let first = LETTER_LINES[letter].0 + SLANT * letter;
    // Il centro della luce, con un margine sopra per non andare sotto zero.
    let centre = (SWEEP / 2 + swept(frame) + SWEEP - first % SWEEP + REACH + 3) % SWEEP;
    let low = centre.saturating_sub(2 * REACH + 3 + 3);
    low.min(rows)..centre.min(rows)
}

/// Quanta luce c'è al punto `at` di una striscia che ne percorre `period` ed è arrivata a `moved`.
fn glare(at: usize, moved: usize, period: usize) -> usize {
    let from = (at + period - moved % period) % period;
    let away = from.abs_diff(period / 2);
    (GLOW - 1).saturating_sub(away * (GLOW - 1) / REACH)
}

/// I byte dei passi delle lettere: che cosa cambia nei bitplane se una si sposta di un punto.
pub const STEPS_BYTES: usize = 4 * STEP_AT[STEP_AT.len() - 1];
/// Di quanti quadri una lettera è in ritardo sulla precedente.
const FOLLOW: usize = 12;

/// L'ondeggiare delle lettere: a che altezza è disegnata ognuna.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Swaying {
    heights: [i32; LETTER_LINES.len()],
    /// La prima lettera da guardare: a turno, così nessuna resta indietro.
    turn: usize,
}

impl Swaying {
    /// Sposta di un punto, nei bitplane `planes`, al massimo una lettera: a ogni quadro basta, e il
    /// lavoro finisce prima che il pennello arrivi al titolo.
    pub fn step(&mut self, planes: &mut [u16], steps: &[u8], frame: u32) {
        let count = self.heights.len();
        let late = |letter: &usize| {
            let at = usize::try_from(frame).unwrap_or(0) + SWAY_AT.len() * 2 - FOLLOW * letter;
            (SWAY_AT[at % SWAY_AT.len()] - self.heights[*letter]).signum()
        };
        let letters = (0..count).map(|index| (self.turn + index) % count);
        let Some((letter, way)) = letters
            .map(|letter| (letter, late(&letter)))
            .find(|(_, way)| *way != 0)
        else {
            return;
        };
        // La differenza tra due altezze è una sola: vale per scendere e per salire.
        let higher = self.heights[letter].min(self.heights[letter] + way);
        let step = usize::try_from(higher + SWAY).unwrap_or(0);
        let count = usize::try_from(2 * SWAY).unwrap_or(0);
        flip(planes, steps, letter * count + step);
        self.heights[letter] += way;
        self.turn = (letter + 1) % self.heights.len();
    }
}

/// Applica il passo numero `step` di `steps`: coppie di parole, il posto e la differenza.
fn flip(planes: &mut [u16], steps: &[u8], step: usize) {
    let (from, to) = (STEP_AT[step], STEP_AT[step + 1]);
    for change in steps[4 * from..4 * to].as_chunks::<4>().0 {
        let change = u32::from_be_bytes(*change);
        if let Some(word) = planes.get_mut((change >> 16) as usize) {
            *word ^= (change & 0xFFFF) as u16;
        }
    }
}

/// Un ritaglio della schermata: il primo byte di ogni riga, la prima riga, i byte e le righe.
struct Patch {
    left: usize,
    top: usize,
    bytes: usize,
    rows: usize,
}

const LABEL: Patch = Patch {
    left: LABEL_LEFT,
    top: LABEL_TOP,
    bytes: LABEL_BYTES,
    rows: LABEL_ROWS,
};
/// Il tasto M e l'icona del suono, in alto a destra come nel gioco per computer.
const ICON: Patch = Patch {
    left: 35,
    top: 5,
    bytes: 4,
    rows: 15,
};

impl Patch {
    const fn size(&self) -> usize {
        self.bytes * self.rows * PLANES
    }

    /// Copia in `planes` il ritaglio che comincia al byte `from` di `patches`.
    fn write(&self, planes: &mut [u8], patches: &[u8], from: usize) {
        for (row, source) in patches[from..from + self.size()]
            .chunks(self.bytes)
            .enumerate()
        {
            let (plane, row) = (row / self.rows, row % self.rows);
            let at = plane * PLANE_BYTES + (self.top + row) * ROW_BYTES + self.left;
            planes[at..at + self.bytes].copy_from_slice(source);
        }
    }
}

/// I byte dei ritagli: le scritte delle difficoltà, poi l'icona del suono accesa e spenta.
pub const PATCH_BYTES: usize = Difficulty::ALL.len() * LABEL.size() + 2 * ICON.size();

/// Scrive in `planes` la scritta della difficoltà, presa da `patches`.
pub fn write_label(planes: &mut [u8], patches: &[u8], difficulty: Difficulty) {
    LABEL.write(planes, patches, difficulty.index() * LABEL.size());
}

/// Disegna in `planes` l'icona del suono, acceso o spento, presa da `patches`.
pub fn draw_sound(planes: &mut [u8], patches: &[u8], muted: bool) {
    let icons = Difficulty::ALL.len() * LABEL.size();
    ICON.write(planes, patches, icons + usize::from(muted) * ICON.size());
}

/// I quadri dal tocco di START all'inizio del gioco: il dinoshark fa un salto di gioia.
pub const LEAP: u32 = 34;

/// Che cosa fare dopo un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Stay,
    /// È cambiata la difficoltà: va riscritta.
    Relabel,
    /// Il suono si spegne o si riaccende.
    Sound,
    Begin,
}

/// La schermata iniziale: si parte con il fuoco, la barra o su; destra e sinistra cambiano la
/// difficoltà, giù spegne e riaccende il suono, per chi ha solo il joystick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Title {
    pub difficulty: Difficulty,
    pub frame: u32,
    held: Stick,
    /// Il quadro in cui si è premuto START.
    begun: Option<u32>,
}

impl Default for Title {
    fn default() -> Self {
        // Quello che è già premuto quando compare la schermata non conta.
        let held = Stick {
            left: true,
            right: true,
            up: true,
            down: true,
            fire: true,
        };
        Self {
            difficulty: Difficulty::default(),
            frame: 0,
            held,
            begun: None,
        }
    }
}

impl Title {
    pub fn step(&mut self, stick: Stick) -> Step {
        let held = core::mem::replace(&mut self.held, stick);
        self.frame += 1;
        if let Some(begun) = self.begun {
            return if self.frame - begun >= LEAP {
                Step::Begin
            } else {
                Step::Stay
            };
        }
        if stick.fire && !held.fire || stick.up && !held.up {
            self.begun = Some(self.frame);
        } else if stick.right && !held.right {
            self.difficulty = self.difficulty.next();
            return Step::Relabel;
        } else if stick.left && !held.left {
            self.difficulty = self.difficulty.previous();
            return Step::Relabel;
        } else if stick.down && !held.down {
            return Step::Sound;
        }
        Step::Stay
    }

    /// Si torna da un'altra pagina: quello che è già premuto non conta.
    pub fn pause(&mut self) {
        self.held = Self::default().held;
    }

    /// START è stato premuto.
    #[must_use]
    pub fn begun(&self) -> bool {
        self.begun.is_some()
    }

    /// Dov'è il dinoshark, in che posa e se guarda a destra: passeggia sul prato, si ferma a
    /// respirare e torna indietro.
    #[must_use]
    pub fn dinoshark(&self) -> (Pose, bool, (i32, i32)) {
        const GROUND: i32 = 171;
        let frame = self.begun.unwrap_or(self.frame);
        let (at, right, resting) = stroll(frame, 200, 70);
        let x = 44 + i32::try_from(at * 4 / 5).unwrap_or(0);
        if let Some(begun) = self.begun.filter(|begun| self.frame - begun < LEAP) {
            let time = i32::try_from(self.frame - begun).unwrap_or(0);
            let whole = i32::try_from(LEAP).unwrap_or(1);
            let height = 4 * 40 * time * (whole - time) / (whole * whole);
            let pose = if 2 * time < whole {
                Pose::Jump
            } else {
                Pose::Fall
            };
            return (pose, right, (x, GROUND - height));
        }
        // Dopo il salto, se il livello non è ancora pronto, aspetta respirando.
        let waiting = self.begun.is_some();
        let pose = if !resting && !waiting {
            // Otto passi ogni 45 punti di strada, come nel gioco.
            Pose::WALK[usize::try_from(frame * 4 / 5 * 8 / 45 % 8).unwrap_or(0)]
        } else if self.frame / 40 % 2 == 0 {
            Pose::Stand
        } else {
            Pose::Breathe
        };
        (pose, right, (x, GROUND))
    }

    /// Il granchio sulla sabbia: dov'è e se guarda a destra.
    #[must_use]
    pub fn crab(&self) -> (bool, (i32, i32)) {
        let (at, right, _) = stroll(self.frame + 90, 84, 60);
        (right, (244 + i32::try_from(at / 3).unwrap_or(0), 184))
    }

    /// La barca all'orizzonte: dov'è e se va a destra.
    #[must_use]
    pub fn boat(&self) -> (bool, (i32, i32)) {
        let (at, right, _) = stroll(self.frame + 700, 1500, 100);
        (right, (104 + i32::try_from(at / 10).unwrap_or(0), 133))
    }

    /// La scintilla che brilla ora: quale disegno di [`TWINKLES`] e il suo angolo.
    #[must_use]
    pub fn twinkle(&self) -> Option<(usize, (i32, i32))> {
        // Sui riflessi delle lettere e di START, in ordine sparso.
        const SPOTS: [(i32, i32); 10] = [
            (17, 50),
            (220, 37),
            (109, 36),
            (283, 49),
            (68, 40),
            (107, 206),
            (175, 34),
            (51, 44),
            (250, 41),
            (146, 34),
        ];
        const STAGES: [usize; 7] = [0, 1, 2, 2, 2, 1, 0];
        let stage = usize::try_from(self.frame % 32 / 3).unwrap_or(0);
        let spot = usize::try_from(self.frame / 32).unwrap_or(0) % SPOTS.len();
        let half = i32::try_from(TWINKLE_ROWS / 2).unwrap_or(0);
        let (x, y) = SPOTS[spot];
        STAGES.get(stage).map(|art| (*art, (x - half, y - half)))
    }
}

/// Avanti e indietro: `there` quadri per andare, `rest` fermo, e lo stesso al ritorno. Restituisce i
/// quadri di strada dal punto di partenza, se si va o si guarda a destra, e se si sta fermi.
fn stroll(frame: u32, there: u32, rest: u32) -> (u32, bool, bool) {
    let time = frame % (2 * (there + rest));
    if time < there {
        (time, true, false)
    } else if time < there + rest {
        (there, true, true)
    } else if time < 2 * there + rest {
        (2 * there + rest - time, false, false)
    } else {
        (0, false, true)
    }
}

/// Le righe di una scintilla.
pub const TWINKLE_ROWS: usize = 15;
/// La scintilla che nasce, cresce e splende.
pub const TWINKLES: [[&str; TWINKLE_ROWS]; 3] = [
    [
        "...............",
        "...............",
        "...............",
        "...............",
        "...............",
        ".......3.......",
        ".......3.......",
        ".....33333.....",
        ".......3.......",
        ".......3.......",
        "...............",
        "...............",
        "...............",
        "...............",
        "...............",
    ],
    [
        "...............",
        "...............",
        "...............",
        ".......f.......",
        ".......3.......",
        ".......3.......",
        "......333......",
        "...f3333333f...",
        "......333......",
        ".......3.......",
        ".......3.......",
        ".......f.......",
        "...............",
        "...............",
        "...............",
    ],
    [
        ".......f.......",
        ".......f.......",
        ".......3.......",
        ".......3.......",
        "....f..3..f....",
        ".....f333f.....",
        ".....33333.....",
        "ff33333333333ff",
        ".....33333.....",
        ".....f333f.....",
        "....f..3..f....",
        ".......3.......",
        ".......3.......",
        ".......f.......",
        ".......f.......",
    ],
];

#[cfg(test)]
mod tests;
