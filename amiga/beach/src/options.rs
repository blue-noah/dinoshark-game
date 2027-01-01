//! La pagina delle impostazioni (ADR 0074): che cosa si muove sullo schermo, secondo la macchina o secondo
//! chi gioca, e quanto costa.
//!
//! È uno schermo a sé, con tre bitplane e una lista del copper sua: così si apre allo stesso modo dalla
//! schermata iniziale e in partita. La prende un adulto, e per questo ha delle parole.

use alloc::string::String;
use alloc::vec::Vec;

use crate::art::halves;
use crate::copper::{END, register};
use crate::joystick::Stick;
use crate::machine::Machine;
use crate::title::mix;
use crate::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// Un abbellimento che si può spegnere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// I cibi e il letto che si muovono.
    Foods,
    /// Le onde e i riflessi nelle buche.
    Water,
    /// Il sole, la luna e le stelle.
    Sky,
    /// Le nuvole mosse dal vento.
    Clouds,
    /// Il riflesso sul mare che luccica a ogni quadro: se no si muove piano.
    Glitter,
}

impl Feature {
    pub const ALL: [Self; 5] = [
        Self::Foods,
        Self::Water,
        Self::Sky,
        Self::Clouds,
        Self::Glitter,
    ];

    /// Il nome nel salvataggio.
    const fn key(self) -> &'static str {
        match self {
            Self::Foods => "amiga-foods",
            Self::Water => "amiga-water",
            Self::Sky => "amiga-sky",
            Self::Clouds => "amiga-clouds",
            Self::Glitter => "amiga-glitter",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Foods => "ANIMATED FRUIT",
            Self::Water => "RIPPLING WATER",
            Self::Sky => "SUN, MOON AND STARS",
            Self::Clouds => "DRIFTING CLOUDS",
            Self::Glitter => "SPARKLING SEA",
        }
    }
}

/// Le scelte di chi gioca; dove non ha scelto decide la macchina.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Choices([Option<bool>; Feature::ALL.len()]);

impl Choices {
    /// Se `feature` è acceso su `machine`.
    #[must_use]
    pub fn on(self, feature: Feature, machine: Machine) -> bool {
        self.0[feature as usize].unwrap_or(match feature {
            Feature::Foods | Feature::Glitter => machine.is_reference(),
            _ => true,
        })
    }

    /// Se per `feature` decide la macchina.
    #[must_use]
    pub fn automatic(self, feature: Feature) -> bool {
        self.0[feature as usize].is_none()
    }

    /// Spegne o riaccende `feature`.
    pub fn toggle(&mut self, feature: Feature, machine: Machine) {
        self.0[feature as usize] = Some(!self.on(feature, machine));
    }

    /// Le righe del salvataggio, solo per quello che si è scelto.
    #[must_use]
    pub fn to_text(self) -> String {
        let mut text = String::new();
        for feature in Feature::ALL {
            if let Some(on) = self.0[feature as usize] {
                text.push_str(feature.key());
                text.push_str(if on { " on\n" } else { " off\n" });
            }
        }
        text
    }

    /// Rilegge [`Choices::to_text`]; quello che manca o non si capisce lo decide la macchina.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        Self(Feature::ALL.map(|feature| {
            text.lines()
                .filter_map(|line| line.trim().split_once(' '))
                .find(|(key, _)| *key == feature.key())
                .and_then(|(_, value)| match value {
                    "on" => Some(true),
                    "off" => Some(false),
                    _ => None,
                })
        }))
    }
}

/// Perché i cibi non si muovono, anche se si è scelto così.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foods {
    /// I loro disegni ci sono, o si possono ancora leggere.
    Ready,
    /// Si sta giocando, e i disegni si leggono solo prima.
    NextStart,
    /// Non c'è memoria.
    NoMemory,
}

/// Quanto è costata la partita da quando si è chiusa la pagina l'ultima volta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cost {
    /// La riga più tarda in cui è finito il lavoro di un quadro, su [`FIELD`].
    pub busiest: u32,
    /// I quadri persi.
    pub lost: u32,
    /// Le righe di lavoro di tutti i quadri, e quanti sono.
    lines: u32,
    frames: u32,
}

/// Le righe di un quadro PAL.
const FIELD: u32 = 313;

impl Cost {
    /// Aggiunge un quadro finito alla riga `line`.
    pub fn add(&mut self, line: u32) {
        self.busiest = self.busiest.max(line);
        self.lines += line;
        self.frames += 1;
    }

    /// Quanta parte di un quadro prende il lavoro in media, in centesimi.
    #[must_use]
    pub fn average(self) -> u32 {
        self.lines / self.frames.max(1) * 100 / FIELD
    }

    /// Quanta parte di un quadro ha preso il più pesante, in centesimi.
    #[must_use]
    pub fn percent(self) -> u32 {
        self.busiest * 100 / FIELD
    }
}

/// Quello che la pagina fa vedere, oltre alle scelte.
#[derive(Debug, Clone, Copy)]
pub struct Facts {
    pub machine: Machine,
    pub foods: Foods,
    /// Manca se non si sta giocando.
    pub cost: Option<Cost>,
}

/// Le voci: gli abbellimenti, poi «come va meglio» e «indietro».
const RESTORE: usize = Feature::ALL.len();
const BACK: usize = RESTORE + 1;
const ENTRIES: usize = BACK + 1;

/// Che cosa è cambiato in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// La voce scelta è un'altra: prima era quella.
    Moved(usize),
    /// Le scelte sono cambiate.
    Changed,
    Close,
}

/// La pagina aperta: su e giù scelgono, il fuoco o destra e sinistra cambiano.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    selected: usize,
    held: Stick,
}

impl Default for Page {
    fn default() -> Self {
        // Quello che è già premuto quando si apre la pagina non conta.
        let held = Stick {
            left: true,
            right: true,
            up: true,
            down: true,
            fire: true,
        };
        Self { selected: 0, held }
    }
}

impl Page {
    /// Un quadro con `stick` premuto; cambia `choices`, su `machine`.
    pub fn step(&mut self, stick: Stick, choices: &mut Choices, machine: Machine) -> Action {
        let held = core::mem::replace(&mut self.held, stick);
        let before = self.selected;
        if stick.down && !held.down {
            self.selected = (before + 1) % ENTRIES;
            return Action::Moved(before);
        }
        if stick.up && !held.up {
            self.selected = (before + ENTRIES - 1) % ENTRIES;
            return Action::Moved(before);
        }
        let fire = stick.fire && !held.fire;
        let side = stick.left && !held.left || stick.right && !held.right;
        match Feature::ALL.get(before) {
            Some(feature) if fire || side => {
                choices.toggle(*feature, machine);
                Action::Changed
            }
            None if fire && before == RESTORE => {
                *choices = Choices::default();
                Action::Changed
            }
            None if fire => Action::Close,
            _ => Action::Nothing,
        }
    }

    /// Disegna tutta la pagina in `planes`, che arriva vuoto.
    pub fn paint(&self, planes: &mut [u8], choices: Choices, facts: Facts) {
        let mut canvas = Canvas(planes);
        let title = "SETTINGS";
        let left = (SCREEN_WIDTH as usize - 2 * length(title)) / 2;
        canvas.text(title, (left + 2, 15), 2, INK);
        canvas.text(title, (left, 13), 2, GOLD);
        canvas.rounded(PANEL_AT, PANEL_SIZE, PANEL);
        canvas.machine(facts.machine);
        for entry in 0..ENTRIES {
            self.paint_entry(canvas.0, entry, choices, facts);
        }
        let mut canvas = Canvas(planes);
        match facts.cost {
            None => canvas.centred("WHILE PLAYING, S SHOWS THE SPEED HERE", COST_TOP, DIM),
            Some(cost) => {
                let pen = if cost.lost > 0 { GOLD } else { PAPER };
                for (left, label, percent) in [
                    (LEFT, "WORK ", cost.average()),
                    (BUSIEST_LEFT, "BUSIEST ", cost.percent()),
                ] {
                    let x = canvas.text(label, (left, COST_TOP), 1, DIM);
                    let x = canvas.number(percent, (x, COST_TOP), PAPER);
                    canvas.text("%", (x, COST_TOP), 1, PAPER);
                }
                let x = canvas.text("LOST ", (LOST_LEFT, COST_TOP), 1, DIM);
                canvas.number(cost.lost, (x, COST_TOP), pen);
            }
        }
        canvas.centred("ARROWS CHOOSE   SPACE CHANGES   S CLOSES", 238, PAPER);
    }

    /// Ridisegna le voci; [`Page::paint`] ha già fatto il resto.
    pub fn paint_entries(&self, planes: &mut [u8], choices: Choices, facts: Facts) {
        for entry in 0..ENTRIES {
            self.paint_entry(planes, entry, choices, facts);
        }
    }

    /// La voce scelta.
    #[must_use]
    pub const fn selected(&self) -> usize {
        self.selected
    }

    /// Ridisegna la voce numero `entry`.
    pub fn paint_entry(&self, planes: &mut [u8], entry: usize, choices: Choices, facts: Facts) {
        let mut canvas = Canvas(planes);
        let top = ENTRIES_TOP + entry * PITCH;
        let here = entry == self.selected;
        canvas.rect((PANEL_AT.0, top), (PANEL_SIZE.0, PITCH), PANEL);
        if here {
            let size = (PANEL_SIZE.0 - 12, PITCH);
            canvas.rounded((PANEL_AT.0 + 6, top), size, BAND);
            canvas.text(">", (LEFT - 11, top + 6), 1, GOLD);
        }
        let Some(&feature) = Feature::ALL.get(entry) else {
            let label = if entry == RESTORE {
                "BEST FOR THIS AMIGA"
            } else {
                "BACK"
            };
            canvas.text(label, (LEFT, top + 6), 1, if here { PAPER } else { DIM });
            return;
        };
        canvas.text(feature.label(), (LEFT, top + 6), 1, PAPER);
        let on = choices.on(feature, facts.machine);
        let (word, pen) = if on { ("ON", GREEN) } else { ("OFF", DIM) };
        canvas.rounded((PILL_LEFT, top + 3), (PILL_WIDTH, 13), pen);
        let middle = PILL_LEFT + (PILL_WIDTH - length(word)) / 2;
        canvas.text(word, (middle, top + 6), 1, INK);
        let note = match facts.foods {
            Foods::NextStart if on && feature == Feature::Foods => "NEXT START",
            Foods::NoMemory if on && feature == Feature::Foods => "NO MEMORY",
            _ if choices.automatic(feature) => "AUTO",
            _ => return,
        };
        canvas.text(note, (PILL_LEFT - 8 - length(note), top + 6), 1, DIM);
    }
}

/// Disegna in `planes`, che arriva vuoto, la domanda prima di uscire (ADR 0092).
pub fn paint_question(planes: &mut [u8]) {
    let mut canvas = Canvas(planes);
    canvas.rounded(QUESTION_AT, QUESTION_SIZE, PANEL);
    let left = (SCREEN_WIDTH as usize - 3 * length(QUESTION_TEXT)) / 2;
    canvas.text(QUESTION_TEXT, (left + 2, 94), 3, INK);
    canvas.text(QUESTION_TEXT, (left, 92), 3, GOLD);
    for (key, word, x, pen) in ANSWERS {
        canvas.rounded((x, 138), (22, 22), pen);
        canvas.text(key, (x + (22 - 2 * length(key)) / 2, 142), 2, INK);
        canvas.text(word, (x + 30, 142), 2, PAPER);
    }
}

const QUESTION_TEXT: &str = "QUIT?";
const QUESTION_AT: (usize, usize) = (48, 74);
const QUESTION_SIZE: (usize, usize) = (224, 104);
/// Il tasto, la parola, dove comincia e il colore.
const ANSWERS: [(&str, &str, usize, u8); 2] = [("Y", "YES", 72, GREEN), ("N", "NO", 184, DIM)];

/// I posti della tavolozza. Lo zero è il cielo, che il copper cambia scendendo.
const PANEL: u8 = 1;
const BAND: u8 = 2;
const PAPER: u8 = 3;
const DIM: u8 = 4;
const GREEN: u8 = 5;
const GOLD: u8 = 6;
const INK: u8 = 7;
const COLOURS: [u32; 7] = [
    0x15_3A5B, 0x24_6084, 0xF4_FBFF, 0x8F_B6CE, 0x7A_D65A, 0xFF_D75E, 0x0A_1C30,
];
/// Il cielo in cima e il mare in fondo.
const TOP_COLOUR: u32 = 0x3E_8FD0;
const LOW_COLOUR: u32 = 0x0B_4A78;

const PLANES: usize = 3;
#[allow(clippy::cast_sign_loss)]
const LINES: usize = SCREEN_HEIGHT as usize;
#[allow(clippy::cast_sign_loss)]
const ROW_BYTES: usize = SCREEN_WIDTH as usize / 8;
const PLANE_BYTES: usize = ROW_BYTES * LINES;
/// I byte dei bitplane, e quelli dello sprite vuoto, che viene subito dopo.
pub const BYTES: usize = PLANE_BYTES * PLANES;
pub const BLANK_BYTES: usize = 16;
/// Le parole che bastano per la lista del copper.
pub const MOST_WORDS: usize = 900;

const PANEL_AT: (usize, usize) = (16, 42);
const PANEL_SIZE: (usize, usize) = (288, 186);
const LEFT: usize = 36;
const MACHINE_TOP: usize = 52;
const ENTRIES_TOP: usize = 70;
const PITCH: usize = 18;
const COST_TOP: usize = 206;
const BUSIEST_LEFT: usize = 116;
const LOST_LEFT: usize = 228;
const PILL_LEFT: usize = 256;
const PILL_WIDTH: usize = 32;

/// Una lettera: quanto è larga, e le sue righe, con il primo punto nel bit 7.
#[derive(Clone, Copy)]
struct Glyph {
    wide: usize,
    rows: [u8; 7],
}

/// Una lettera dalle sue sette righe, separate da uno spazio.
const fn glyph(drawing: &str) -> Glyph {
    let bytes = drawing.as_bytes();
    let wide = (bytes.len() + 1) / 7 - 1;
    let mut rows = [0; 7];
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'#' {
            rows[at / (wide + 1)] |= 0x80 >> (at % (wide + 1));
        }
        at += 1;
    }
    Glyph { wide, rows }
}

/// Le lettere, le cifre e i segni, con lo stesso tratto di quelle della schermata iniziale (`title.py`).
static LETTERS: [Glyph; 26] = [
    glyph(".###. ##.## ##.## ##### ##.## ##.## ##.##"),
    glyph("####. ##.## ##.## ####. ##.## ##.## ####."),
    glyph(".#### ##... ##... ##... ##... ##... .####"),
    glyph("####. ##.## ##.## ##.## ##.## ##.## ####."),
    glyph("##### ##... ##... ####. ##... ##... #####"),
    glyph("##### ##... ##... ####. ##... ##... ##..."),
    glyph(".#### ##... ##... ##.## ##.## ##.## .####"),
    glyph("##.## ##.## ##.## ##### ##.## ##.## ##.##"),
    glyph("## ## ## ## ## ## ##"),
    glyph("...## ...## ...## ...## ...## ##.## .###."),
    glyph("##..## ##.##. ####.. ###... ####.. ##.##. ##..##"),
    glyph("##... ##... ##... ##... ##... ##... #####"),
    glyph("##...## ###.### ####### ##.#.## ##...## ##...## ##...##"),
    glyph("##..## ###.## ###### ##.### ##..## ##..## ##..##"),
    glyph(".###. ##.## ##.## ##.## ##.## ##.## .###."),
    glyph("####. ##.## ##.## ####. ##... ##... ##..."),
    glyph(".###.. ##.##. ##.##. ##.##. ##.##. ##.##. .#####"),
    glyph("####. ##.## ##.## ####. ####. ##.## ##.##"),
    glyph(".#### ##... ##... .###. ...## ...## ####."),
    glyph("###### ..##.. ..##.. ..##.. ..##.. ..##.. ..##.."),
    glyph("##.## ##.## ##.## ##.## ##.## ##.## .###."),
    glyph("##.## ##.## ##.## ##.## ##.## .###. ..#.."),
    glyph("##...## ##...## ##...## ##.#.## ####### ###.### ##...##"),
    glyph("##.## ##.## .###. ..#.. .###. ##.## ##.##"),
    glyph("##.## ##.## ##.## .###. ..#.. ..#.. ..#.."),
    glyph("##### ...## ..##. .##.. ##... ##... #####"),
];
static DIGITS: [Glyph; 10] = [
    glyph(".###. ##.## ##.## ##.## ##.## ##.## .###."),
    glyph(".##. ###. .##. .##. .##. .##. ####"),
    glyph("####. ...## ...## .###. ##... ##... #####"),
    glyph("####. ...## ...## .###. ...## ...## ####."),
    glyph("##.## ##.## ##.## ##### ...## ...## ...##"),
    glyph("##### ##... ##... ####. ...## ...## ####."),
    glyph(".###. ##... ##... ####. ##.## ##.## .###."),
    glyph("##### ...## ...## ..##. ..##. .##.. .##.."),
    glyph(".###. ##.## ##.## .###. ##.## ##.## .###."),
    glyph(".###. ##.## ##.## .#### ...## ...## .###."),
];
static COMMA: Glyph = glyph(".. .. .. .. .. ## .#");
static PERCENT: Glyph = glyph("##..## ##.##. ...##. ..##.. .##... .##.## ##..##");
static QUESTION: Glyph = glyph(".###. ##.## ...## ..##. ..#.. ..... ..#..");
static ARROW: Glyph = glyph("#... ##.. ###. #### ###. ##.. #...");
static SPACE: Glyph = glyph("... ... ... ... ... ... ...");

fn letter(byte: u8) -> &'static Glyph {
    match byte {
        b'A'..=b'Z' => &LETTERS[usize::from(byte - b'A')],
        b'0'..=b'9' => &DIGITS[usize::from(byte - b'0')],
        b',' => &COMMA,
        b'%' => &PERCENT,
        b'>' => &ARROW,
        b'?' => &QUESTION,
        _ => &SPACE,
    }
}

/// Quanto è lungo `text`, in punti.
fn length(text: &str) -> usize {
    let all: usize = text.bytes().map(|byte| letter(byte).wide + 1).sum();
    all.saturating_sub(1)
}

struct Canvas<'a>(&'a mut [u8]);

impl Canvas<'_> {
    /// Dà il colore `pen` ai punti accesi in `bits` del byte `at` di un piano.
    fn put(&mut self, at: usize, bits: u8, pen: u8) {
        for plane in 0..PLANES {
            if let Some(byte) = self.0.get_mut(plane * PLANE_BYTES + at) {
                *byte = if pen >> plane & 1 == 1 {
                    *byte | bits
                } else {
                    *byte & !bits
                };
            }
        }
    }

    fn rect(&mut self, (x, y): (usize, usize), (wide, high): (usize, usize), pen: u8) {
        let end = x + wide;
        for line in y..y + high {
            for column in x / 8..end.div_ceil(8) {
                let from = x.saturating_sub(8 * column);
                let to = (end - 8 * column).min(8);
                let bits = (0xFF_u16 >> from & !(0xFF_u16 >> to)) & 0xFF;
                let bits = u8::try_from(bits).unwrap_or(0);
                self.put(line * ROW_BYTES + column, bits, pen);
            }
        }
    }

    /// Un rettangolo con gli angoli smussati.
    fn rounded(&mut self, (x, y): (usize, usize), (wide, high): (usize, usize), pen: u8) {
        for (step, inset) in [3, 1, 1].into_iter().enumerate() {
            let size = (wide - 2 * inset, 1);
            self.rect((x + inset, y + step), size, pen);
            self.rect((x + inset, y + high - 1 - step), size, pen);
        }
        self.rect((x, y + 3), (wide, high - 6), pen);
    }

    /// Scrive `text`, con ogni punto grande `scale`; restituisce dove finisce.
    fn text(&mut self, text: &str, (x, y): (usize, usize), scale: usize, pen: u8) -> usize {
        let mut left = x;
        for byte in text.bytes() {
            let glyph = letter(byte);
            for (row, bits) in glyph.rows.into_iter().enumerate() {
                if scale == 1 {
                    let [_, first, second, _] = (u32::from(bits) << 16 >> (left % 8)).to_be_bytes();
                    let at = (y + row) * ROW_BYTES + left / 8;
                    self.put(at, first, pen);
                    self.put(at + 1, second, pen);
                    continue;
                }
                for point in (0..glyph.wide).filter(|point| bits << point & 0x80 != 0) {
                    let place = (left + point * scale, y + row * scale);
                    self.rect(place, (scale, scale), pen);
                }
            }
            left += (glyph.wide + 1) * scale;
        }
        left
    }

    fn centred(&mut self, text: &str, y: usize, pen: u8) {
        let left = (8 * ROW_BYTES - length(text)) / 2;
        self.text(text, (left, y), 1, pen);
    }

    /// Scrive un numero, senza zeri davanti.
    fn number(&mut self, value: u32, at: (usize, usize), pen: u8) -> usize {
        let mut digits = [0; 10];
        let mut first = digits.len();
        let mut rest = value;
        loop {
            first -= 1;
            digits[first] = b'0' + u8::try_from(rest % 10).unwrap_or(0);
            rest /= 10;
            if rest == 0 {
                break;
            }
        }
        let text = core::str::from_utf8(&digits[first..]).unwrap_or("");
        self.text(text, at, 1, pen)
    }

    /// Il processore e la memoria trovati.
    fn machine(&mut self, machine: Machine) {
        let y = MACHINE_TOP;
        let x = self.text("PROCESSOR ", (LEFT, y), 1, DIM);
        self.number(machine.model(), (x, y), PAPER);
        let x = self.text("FAST RAM ", (182, y), 1, DIM);
        match machine.fast_megabytes() {
            0 => self.text("NONE", (x, y), 1, PAPER),
            megabytes => {
                let x = self.number(megabytes, (x, y), PAPER);
                self.text(" MB", (x, y), 1, PAPER)
            }
        };
    }
}

/// Ogni quante righe cambia il cielo.
const SKY_STEP: usize = 4;
/// La prima riga della finestra PAL.
const TOP: usize = 0x2C;
/// Bordo nero; con `LOCT` si scrivono i 4 bit bassi (vedi [`crate::copper`]).
const BPLCON3: u16 = 0x0020;
const LOCT: u16 = 0x0200;

/// La lista del copper per i bitplane all'indirizzo di Chip `planes`, con lo sprite vuoto dopo di loro.
#[must_use]
pub fn copper(planes: u32) -> Vec<u16> {
    let word = |value: u32| u16::try_from(value & 0xFFFF).unwrap_or(0);
    let offset = |bytes: usize| u32::try_from(bytes).unwrap_or(0);
    let mut list = Vec::with_capacity(MOST_WORDS);
    for (register, value) in [
        (register::DIWSTRT, 0x2C81),
        (register::DIWSTOP, 0x2CC1),
        (register::DDFSTRT, 0x0038),
        (register::DDFSTOP, 0x00D0),
        // Tre bitplane, il colore, e `ECSENA` per il bordo nero.
        (register::BPLCON0, 0x3201),
        (register::BPLCON1, 0),
        (register::BPLCON2, 0x0024),
        (register::BPLCON4, 0x0011),
        (register::FMODE, 0),
        (register::BPL1MOD, 0),
        (register::BPL2MOD, 0),
    ] {
        list.extend([register, value]);
    }
    let mut point = |first: u16, address: u32| {
        list.extend([first, word(address >> 16), first + 2, word(address)]);
    };
    for (plane, first) in (register::BPL1PTH..).step_by(4).take(PLANES).enumerate() {
        point(first, planes + offset(plane * PLANE_BYTES));
    }
    for first in (register::SPR0PTH..).step_by(4).take(8) {
        point(first, planes + offset(BYTES));
    }
    let colour = |list: &mut Vec<u16>, register: u16, colour: u32| {
        let (high, low) = halves(colour);
        list.extend([register::BPLCON3, BPLCON3, register, high]);
        list.extend([register::BPLCON3, BPLCON3 | LOCT, register, low]);
    };
    for (register, pen) in (register::COLOR00 + 2..).step_by(2).zip(COLOURS) {
        colour(&mut list, register, pen);
    }
    for line in (0..LINES).step_by(SKY_STEP) {
        let scan = TOP + line;
        if (256..256 + SKY_STEP).contains(&scan) {
            // Dopo la riga 255 il contatore ricomincia da 0.
            list.extend([0xFFDF, 0xFFFE]);
        }
        list.extend([word(offset(scan & 0xFF)) << 8 | 1, 0xFFFE]);
        let part = offset(line * 256 / LINES);
        colour(
            &mut list,
            register::COLOR00,
            mix(TOP_COLOUR, LOW_COLOUR, part),
        );
    }
    list.extend(END);
    list
}

#[cfg(test)]
mod tests;
