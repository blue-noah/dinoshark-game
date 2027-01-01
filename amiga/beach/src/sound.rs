//! La musica del titolo e del giorno e i suoni, dal vivo con i quattro canali di Paula (ADR 0064 e 0087).
//!
//! Niente campioni lunghi: in Chip c'è una sola onda da carillon, un giro per ogni lunghezza, e a ogni
//! quadro si cambiano altezza e volume dei canali. Le note sono quelle del gioco (ADR 0022, ADR 0062).
//! Le prepara il compilatore: l'A1200 di serie non ha il tempo per le divisioni.

use dinoshark_core::{Event, Rainbow};
use dinoshark_tune::{self as day, NOTES};

pub const CHANNELS: usize = 4;
/// I quadri al secondo.
const FRAMES: u32 = 50;
/// Il volume più alto di Paula.
const LOUDEST: u32 = 64;
/// L'orologio di Paula su un Amiga PAL, e il periodo più corto che il DMA riesce a seguire.
const CLOCK: u32 = 3_546_895;
const SHORTEST: u32 = 124;

/// I punti di un giro dell'onda, dal più lungo: per le note basse servono molti punti, per le alte
/// pochi, se no il periodo sarebbe troppo corto.
const TURNS: [u32; 5] = [128, 64, 32, 16, 8];
/// Dove comincia ognuno, e quante parole è lungo.
const PLACES: [(usize, u16); 5] = [(0, 64), (128, 32), (192, 16), (224, 8), (240, 4)];
/// Tutte le onde, una dopo l'altra.
pub const WAVE_BYTES: usize = 128 + 64 + 32 + 16 + 8;

/// Il primo quarto di un seno a 128 passi per giro, per 127.
const QUARTER: [i32; 33] = [
    0, 6, 12, 19, 25, 31, 37, 43, 49, 54, 60, 65, 71, 76, 81, 85, 90, 94, 98, 102, 106, 109, 112,
    115, 117, 120, 122, 123, 125, 126, 126, 127, 127,
];

fn sine(step: usize) -> i32 {
    let step = step % 128;
    let up = match step % 64 {
        half @ 0..=32 => QUARTER[half],
        half => QUARTER[64 - half],
    };
    if step < 64 { up } else { -up }
}

/// Le onde da mettere in Chip: un seno con un quarto della sua ottava, come i suoni del gioco.
#[must_use]
pub fn waves() -> [u8; WAVE_BYTES] {
    let mut out = [0; WAVE_BYTES];
    let mut at = 0;
    for turn in TURNS {
        for point in 0..turn {
            let step = (point * 128 / turn) as usize;
            let level = (4 * sine(step) + sine(2 * step)) / 5;
            out[at] = i8::try_from(level).unwrap_or(0).cast_unsigned();
            at += 1;
        }
    }
    out
}

/// Una nota: comincia dopo `start` millisecondi, ne dura `length` e scivola da `from` a `to` hertz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub start: u32,
    pub length: u32,
    pub from: u32,
    pub to: u32,
    pub volume: u32,
}

const fn note(start: u32, length: u32, from: u32, to: u32, volume: u32) -> Note {
    Note {
        start,
        length,
        from,
        to,
        volume,
    }
}

/// Un suono del gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Jump,
    Eat(Rainbow),
    Bounce,
    Purify,
    Bump,
    Push,
    Fall,
    /// La fanfara di START.
    Plate,
    Lullaby,
}

impl Cue {
    /// Il suono di un fatto della giornata: atterrare succede troppo spesso.
    #[must_use]
    pub fn of(event: Event) -> Option<Self> {
        match event {
            Event::Jumped => Some(Self::Jump),
            Event::Ate(food) => Some(Self::Eat(food.color())),
            Event::Bounced => Some(Self::Bounce),
            Event::Purified(_) => Some(Self::Purify),
            Event::Bumped(_) => Some(Self::Bump),
            Event::Pushed => Some(Self::Push),
            Event::FellInPit => Some(Self::Fall),
            Event::ReachedBed => Some(Self::Lullaby),
            Event::Landed => None,
        }
    }

    /// Le sue note, in ordine; quelle con volume zero non ci sono.
    const fn notes(self) -> [Note; 4] {
        const NONE: Note = note(0, 0, 1, 1, 0);
        match self {
            Self::Jump => [note(0, 140, 330, 700, 30), NONE, NONE, NONE],
            Self::Eat(colour) => {
                let low = pitch(colour);
                let high = low * 28 / 25;
                [
                    note(0, 80, low, high, 36),
                    note(100, 120, high, low, 36),
                    NONE,
                    NONE,
                ]
            }
            Self::Bounce => [note(0, 280, 170, 520, 42), NONE, NONE, NONE],
            Self::Purify => [
                note(0, 140, 1568, 1568, 22),
                note(60, 140, 2093, 2093, 22),
                note(120, 140, 2637, 2637, 22),
                NONE,
            ],
            Self::Bump => [note(0, 100, 240, 150, 36), NONE, NONE, NONE],
            Self::Push => [note(0, 300, 520, 260, 32), NONE, NONE, NONE],
            Self::Fall => [note(0, 500, 700, 140, 28), NONE, NONE, NONE],
            Self::Plate => [
                note(0, 300, 523, 523, 30),
                note(110, 300, 659, 659, 30),
                note(220, 300, 784, 784, 30),
                note(330, 300, 1047, 1047, 30),
            ],
            Self::Lullaby => [
                note(0, 600, 392, 392, 24),
                note(400, 600, 330, 330, 24),
                note(800, 600, 392, 392, 24),
                note(1200, 600, 262, 262, 24),
            ],
        }
    }
}

/// Una nota che comincia dopo questi quadri.
type Later = (u32, Voice);

const fn prepare(notes: [Note; 4]) -> [Later; 4] {
    let mut voices = [(0, Voice::new(notes[0])); 4];
    let mut index = 0;
    while index < notes.len() {
        voices[index] = (frames(notes[index].start), Voice::new(notes[index]));
        index += 1;
    }
    voices
}

impl Cue {
    /// Le note già preparate dal compilatore.
    fn voices(self) -> &'static [Later; 4] {
        const fn eat(colour: Rainbow) -> [Later; 4] {
            prepare(Cue::Eat(colour).notes())
        }
        match self {
            Self::Jump => const { &prepare(Self::Jump.notes()) },
            Self::Eat(Rainbow::Red) => const { &eat(Rainbow::Red) },
            Self::Eat(Rainbow::Orange) => const { &eat(Rainbow::Orange) },
            Self::Eat(Rainbow::Yellow) => const { &eat(Rainbow::Yellow) },
            Self::Eat(Rainbow::Green) => const { &eat(Rainbow::Green) },
            Self::Eat(Rainbow::Blue) => const { &eat(Rainbow::Blue) },
            Self::Eat(Rainbow::Violet) => const { &eat(Rainbow::Violet) },
            Self::Bounce => const { &prepare(Self::Bounce.notes()) },
            Self::Purify => const { &prepare(Self::Purify.notes()) },
            Self::Bump => const { &prepare(Self::Bump.notes()) },
            Self::Push => const { &prepare(Self::Push.notes()) },
            Self::Fall => const { &prepare(Self::Fall.notes()) },
            Self::Plate => const { &prepare(Self::Plate.notes()) },
            Self::Lullaby => const { &prepare(Self::Lullaby.notes()) },
        }
    }
}

/// La nota di un colore: do, re, mi, sol, la e il do sopra.
const fn pitch(colour: Rainbow) -> u32 {
    match colour {
        Rainbow::Red => 523,
        Rainbow::Orange => 587,
        Rainbow::Yellow => 659,
        Rainbow::Green => 784,
        Rainbow::Blue => 880,
        Rainbow::Violet => 1047,
    }
}

/// Che cosa suona un canale in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tone {
    /// Dove comincia l'onda e quante parole è lunga.
    pub wave: usize,
    pub words: u16,
    pub period: u16,
    pub volume: u16,
}

const SILENCE: Tone = Tone {
    wave: 0,
    words: 64,
    period: 428,
    volume: 0,
};

/// Una nota che suona, contata in quadri. Periodo e spegnimento hanno 16 bit dopo la virgola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Voice {
    wave: usize,
    words: u16,
    period: i32,
    /// Quanto cambia il periodo a ogni quadro.
    slide: i32,
    volume: u32,
    /// I quadri che mancano, e quanto ognuno pesa sul volume.
    left: u32,
    fade: u32,
    /// A quanto si ferma lo spegnimento, in 256esimi.
    rest: u32,
}

impl Voice {
    const fn new(note: Note) -> Self {
        let highest = if note.from > note.to {
            note.from
        } else {
            note.to
        };
        // L'onda più lunga che il DMA riesce a seguire anche nel punto più alto della nota.
        let mut index = 0;
        while index + 1 < TURNS.len() && period(highest, TURNS[index]) < SHORTEST {
            index += 1;
        }
        let from = period(note.from, TURNS[index]).cast_signed() << 16;
        let to = period(note.to, TURNS[index]).cast_signed() << 16;
        let length = match frames(note.length) {
            0 => 1,
            length => length,
        };
        Self {
            wave: PLACES[index].0,
            words: PLACES[index].1,
            period: from,
            slide: (to - from) / length.cast_signed(),
            volume: note.volume,
            left: length,
            fade: (1 << 16) / length,
            rest: 0,
        }
    }

    /// Il canale in questo quadro, e poi il tempo passa; `None` se la nota è finita.
    fn step(&mut self) -> Option<Tone> {
        if self.left == 0 {
            return None;
        }
        let period = (self.period >> 16).cast_unsigned();
        // Si spegne piano, sempre più piano verso la fine.
        let level = self.rest + ((self.left * self.fade) >> 8);
        let volume = (self.volume * level * level) >> 16;
        self.period += self.slide;
        self.left -= 1;
        Some(Tone {
            wave: self.wave,
            words: self.words,
            period: short(period),
            volume: short(volume.min(LOUDEST)),
        })
    }
}

const fn period(hertz: u32, turn: u32) -> u32 {
    CLOCK / (hertz * turn)
}

const fn frames(milliseconds: u32) -> u32 {
    (milliseconds * FRAMES + 500) / 1000
}

fn short(value: u32) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// Mezzo quarto della musica, in mezzi quadri: un quarto dura 0,38 secondi.
const HALF_BEAT: u32 = 19;
/// La melodia, in mezzi quarti: quando, quanto dura e la nota, in semitoni dal do centrale.
const MELODY: [&[(u32, u32, i32)]; 8] = [
    &[(0, 2, 12), (2, 1, 16), (3, 2, 19), (5, 1, 16), (6, 2, 19)],
    &[(0, 2, 21), (2, 1, 19), (3, 2, 16), (5, 1, 14), (6, 2, 16)],
    &[(0, 2, 17), (2, 1, 21), (3, 2, 24), (5, 1, 21), (6, 2, 24)],
    &[(0, 1, 23), (1, 1, 21), (2, 2, 19), (5, 1, 14), (6, 2, 19)],
    &[(0, 2, 12), (2, 1, 16), (3, 2, 19), (5, 1, 16), (6, 2, 24)],
    &[(0, 1, 23), (1, 1, 24), (2, 2, 21), (5, 1, 19), (6, 2, 16)],
    &[
        (0, 1, 17),
        (1, 1, 19),
        (2, 1, 21),
        (3, 1, 17),
        (4, 2, 19),
        (6, 2, 14),
    ],
    &[(0, 3, 12), (3, 1, 7), (4, 2, 12)],
];
/// L'accordo di ogni battuta: il basso e le due note sopra.
const CHORDS: [[i32; 3]; 8] = [
    [-12, 4, 7],
    [-15, 0, 4],
    [-7, 0, 5],
    [-5, 2, 7],
    [-12, 4, 7],
    [-15, 0, 4],
    [-7, 0, 5],
    [-12, 4, 7],
];
/// Quanti quadri dura tutta la musica, prima di ricominciare.
pub const TUNE: u32 = 8 * 8 * 19 / 2;

/// Le frequenze di un'ottava dal do centrale, in centesimi di hertz.
const OCTAVE: [u32; 12] = [
    26163, 27718, 29366, 31113, 32963, 34923, 36999, 39200, 41530, 44000, 46616, 49388,
];

/// La frequenza di una nota, in semitoni dal do centrale.
const fn tone(semitones: i32) -> u32 {
    let base = OCTAVE[semitones.rem_euclid(12).cast_unsigned() as usize];
    let octave = semitones.div_euclid(12);
    let scaled = if octave >= 0 {
        base << octave.unsigned_abs()
    } else {
        base >> octave.unsigned_abs()
    };
    (scaled + 50) / 100
}

/// I canali 0 e 3 stanno a sinistra, 1 e 2 a destra: la melodia a sinistra con la sua eco a destra, il
/// basso e gli accordi sugli altri due.
const TUNE_CHANNEL: usize = 0;
const BASS_CHANNEL: usize = 1;
const ECHO_CHANNEL: usize = 2;
const CHORD_CHANNEL: usize = 3;
/// L'eco arriva dopo questi quadri.
const ECHO: u32 = 3;

/// Una nota della musica: in quale quadro, su quale canale e quale.
type Strike = (u32, usize, Voice);

/// Lo spartito, in ordine di quadro. Lo scrive il compilatore, che controlla anche quante note sono.
static SCORE: [Strike; STRIKES] = score();
/// Due note per ognuna della melodia, e sei di accompagnamento per battuta.
const STRIKES: usize = {
    let (mut notes, mut bar) = (0, 0);
    while bar < MELODY.len() {
        notes += 2 * MELODY[bar].len() + 6;
        bar += 1;
    }
    notes
};

/// Una nota della musica al mezzo quarto `at`, lunga `tenths` decimi di mezzo quarto.
const fn strike(at: u32, channel: usize, semitones: i32, tenths: u32, volume: u32) -> Strike {
    let hertz = tone(semitones);
    let voice = Voice::new(note(0, tenths * 19, hertz, hertz, volume));
    (at * HALF_BEAT / 2, channel, voice)
}

const fn score() -> [Strike; STRIKES] {
    let mut strikes = [strike(0, 0, 0, 1, 0); STRIKES];
    let mut count = 0;
    let (mut bar, mut first) = (0, 0);
    while bar < MELODY.len() {
        let mut index = 0;
        while index < MELODY[bar].len() {
            let (at, length, semitones) = MELODY[bar][index];
            // Ogni nota sfuma un po' sopra la seguente, ma non oltre la battuta.
            let (ringing, room) = (length * 16, 80 - 10 * at);
            let ringing = if ringing < room { ringing } else { room };
            let tune = strike(first + at, TUNE_CHANNEL, semitones, ringing, 38);
            let (start, _, echo) = strike(first + at, ECHO_CHANNEL, semitones, ringing, 22);
            strikes[count] = tune;
            strikes[count + 1] = (start + ECHO, ECHO_CHANNEL, echo);
            count += 2;
            index += 1;
        }
        // Il basso sui tempi forti, alternando la quinta; in levare le due note dell'accordo.
        let [bass, low, high] = CHORDS[bar];
        let mut half = 0;
        while half < 2 {
            let at = first + 4 * half;
            let root = bass + 7 * half.cast_signed();
            strikes[count] = strike(at, BASS_CHANNEL, root, 20, 44);
            strikes[count + 1] = strike(at + 2, BASS_CHANNEL, low, 14, 18);
            strikes[count + 2] = strike(at + 2, CHORD_CHANNEL, high, 14, 18);
            count += 3;
            half += 1;
        }
        bar += 1;
        first += 8;
    }
    // In ordine di quadro.
    let mut index = 1;
    while index < STRIKES {
        let mut place = index;
        while place > 0 && strikes[place - 1].0 > strikes[place].0 {
            strikes.swap(place - 1, place);
            place -= 1;
        }
        index += 1;
    }
    strikes
}

/// Quanto dura la musica del giorno, in quadri.
pub const DAY: u32 = day::frame(day::STEPS as u32, FRAMES);
/// L'accompagnamento sta sugli ultimi due canali, uno per lato: durante il giorno i suoni prendono quelli, e
/// melodia e basso vanno avanti, più piano.
const ANSWER_CHANNEL: usize = 2;

/// Una nota della musica del giorno: le altezze e le durate si ripetono, e stanno in due tabelle.
#[derive(Debug, Clone, Copy)]
struct Beat {
    frame: u16,
    channel: u8,
    pitch: u8,
    frames: u8,
    volume: u8,
}

/// La nota più bassa e quante sono, per la tabella delle altezze.
const LOWEST: u8 = 40;
const PITCHES: usize = 50;

static BEATS: [Beat; NOTES.len()] = beats();

#[allow(clippy::cast_possible_truncation)]
const fn beats() -> [Beat; NOTES.len()] {
    let mut beats = [Beat {
        frame: 0,
        channel: 0,
        pitch: LOWEST,
        frames: 1,
        volume: 0,
    }; NOTES.len()];
    let mut index = 0;
    while index < NOTES.len() {
        let note = NOTES[index];
        // Piano: è un sottofondo, e i suoni vanno da 22 a 42.
        let (channel, volume) = match note.voice {
            day::Voice::Lead => (TUNE_CHANNEL, 8),
            day::Voice::Bass => (BASS_CHANNEL, 7),
            day::Voice::Bounce => (BASS_CHANNEL, 5),
            day::Voice::Answer => (ANSWER_CHANNEL, 3),
            day::Voice::Chord => (CHORD_CHANNEL, 4),
        };
        beats[index] = Beat {
            frame: day::frame(note.at as u32, FRAMES) as u16,
            channel: channel as u8,
            pitch: note.pitch,
            // Un ottavo sono due sedicesimi, e venti ventesimi.
            frames: day::frame(note.length as u32, FRAMES).div_ceil(10) as u8,
            volume,
        };
        index += 1;
    }
    beats
}

/// Ogni altezza, pronta da suonare: qui contano solo onda e periodo.
static SCALE: [Voice; PITCHES] = {
    let mut scale = [Voice::new(note(0, 1000, 440, 440, 0)); PITCHES];
    let (mut index, mut semitones) = (0, LOWEST as i32 - 60);
    while index < PITCHES {
        let hertz = tone(semitones);
        semitones += 1;
        scale[index] = Voice::new(note(0, 1000, hertz, hertz, 0));
        index += 1;
    }
    scale
};

/// Quanto pesa un quadro in una nota che ne dura tanti: 65536 diviso la durata.
const LONGEST: usize = 100;
static FADES: [u32; LONGEST] = {
    let mut fades = [1 << 16; LONGEST];
    let (mut index, mut frames) = (1, 1);
    while index < LONGEST {
        fades[index] = (1 << 16) / frames;
        index += 1;
        frames += 1;
    }
    fades
};

impl Beat {
    fn voice(self) -> Voice {
        Voice {
            volume: u32::from(self.volume),
            left: u32::from(self.frames),
            // Così piano, una nota che si spegne del tutto sparirebbe a metà.
            fade: FADES[usize::from(self.frames)] / 2,
            rest: 128,
            ..SCALE[usize::from(self.pitch - LOWEST)]
        }
    }
}

/// Le note in attesa dei suoni.
const WAITING: usize = 8;

/// Chi suona: la musica, se c'è, e i suoni, che prendono i canali due alla volta, uno per lato.
pub struct Band {
    voices: [Option<Voice>; CHANNELS],
    waiting: [Option<Later>; WAITING],
    /// La coppia di canali della prossima nota: 0 e 1, o 2 e 3.
    second_pair: bool,
    frame: u32,
    tune: Option<Tune>,
    /// Fino a quale quadro un suono copre la musica del giorno.
    covered: u32,
    muted: bool,
}

/// La musica che suona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Song {
    Title,
    Day,
}

struct Tune {
    song: Song,
    next: usize,
    frame: u32,
}

impl Song {
    /// La nota numero `index`, se c'è.
    fn strike(self, index: usize) -> Option<Strike> {
        match self {
            Self::Title => SCORE.get(index).copied(),
            Self::Day => BEATS.get(index).map(|beat| {
                let (at, channel) = (u32::from(beat.frame), usize::from(beat.channel));
                (at, channel, beat.voice())
            }),
        }
    }

    const fn length(self) -> u32 {
        match self {
            Self::Title => TUNE,
            Self::Day => DAY,
        }
    }
}

impl Band {
    #[must_use]
    pub fn new(muted: bool) -> Self {
        Self {
            voices: [None; CHANNELS],
            waiting: [None; WAITING],
            second_pair: false,
            frame: 0,
            tune: None,
            covered: 0,
            muted,
        }
    }

    /// Comincia la musica del titolo, che si ripete.
    pub fn start_tune(&mut self) {
        self.start(Song::Title);
    }

    /// Comincia la musica del giorno, piano, che si ripete.
    pub fn start_day(&mut self) {
        self.start(Song::Day);
    }

    fn start(&mut self, song: Song) {
        self.tune = Some(Tune {
            song,
            next: 0,
            frame: 0,
        });
    }

    fn in_day(&self) -> bool {
        matches!(&self.tune, Some(tune) if tune.song == Song::Day)
    }

    /// Smette la musica; le note che suonano finiscono da sole.
    pub fn stop_tune(&mut self) {
        self.tune = None;
    }

    #[must_use]
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// Spegne o riaccende tutto, anche quello che sta suonando.
    pub fn toggle(&mut self) {
        self.muted = !self.muted;
        self.voices = [None; CHANNELS];
        self.waiting = [None; WAITING];
    }

    /// Suona `cue` da questo quadro.
    pub fn play(&mut self, cue: Cue) {
        if self.muted {
            return;
        }
        for (delay, voice) in cue.voices().iter().filter(|(_, voice)| voice.volume > 0) {
            // Se sono già troppe la nota si perde: nessuno se ne accorge.
            if let Some(place) = self.waiting.iter_mut().find(|place| place.is_none()) {
                *place = Some((self.frame + delay, *voice));
            }
        }
    }

    /// Un quadro: che cosa suona ogni canale.
    pub fn step(&mut self) -> [Tone; CHANNELS] {
        if let Some(tune) = &mut self.tune {
            let covered = self.frame < self.covered;
            while let Some((at, channel, voice)) = tune.song.strike(tune.next) {
                if at > tune.frame {
                    break;
                }
                // Spento il suono la musica va avanti in silenzio, e riaccendendolo è al suo posto.
                let taken = covered && tune.song == Song::Day && channel >= ANSWER_CHANNEL;
                if !self.muted && !taken {
                    self.voices[channel] = Some(voice);
                }
                tune.next += 1;
            }
            tune.frame += 1;
            if tune.frame == tune.song.length() {
                (tune.frame, tune.next) = (0, 0);
            }
        }
        let in_day = self.in_day();
        for place in &mut self.waiting {
            if let Some((_, voice)) = place.take_if(|(at, _)| *at <= self.frame) {
                let pair = if in_day || self.second_pair { 2 } else { 0 };
                self.second_pair = !self.second_pair;
                self.covered = self.covered.max(self.frame + voice.left);
                self.voices[pair..pair + 2].fill(Some(voice));
            }
        }
        let covered = in_day && self.frame < self.covered;
        self.frame += 1;
        let mut tones = self.voices.each_mut().map(|voice| {
            let tone = voice.as_mut().and_then(Voice::step);
            if tone.is_none() {
                *voice = None;
            }
            tone.unwrap_or(SILENCE)
        });
        if covered {
            for tone in &mut tones[..ANSWER_CHANNEL] {
                tone.volume = tone.volume.div_ceil(2);
            }
        }
        tones
    }
}

#[cfg(test)]
mod tests;
