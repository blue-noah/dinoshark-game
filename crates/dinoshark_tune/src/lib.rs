//! La musica del giorno (ADR 0087): 32 battute in stile J-pop, che ricominciano senza stacco.
//!
//! Qui c'è solo lo spartito, calcolato dal compilatore: ogni versione del gioco lo suona con quello che
//! ha, i quattro canali di Paula, l'FM dell'MSX o un sintetizzatore. Niente sistema operativo.

#![cfg_attr(not(test), no_std)]

/// Le note della melodia, `nota:ottavi`; `r` è una pausa. Molte anticipano la battuta dopo.
const MELODY: &str = "\
r:1 E5:1 G5:1 A5:1 G5:2 E5:1 D5:3 r:1 B4:1 C5:1 D5:1 r:1 E5:3 r:1 G5:1 E5:1 D5:1 C5:2 \
D5:2 A#4:1 D5:1 E5:2 G5:1 A5:4 r:1 C6:1 A5:1 G5:1 r:1 G5:2 E5:1 D5:1 C#5:2 E5:1 F5:4 r:1 A5:1 G5:1 F5:1 \
G5:3 C5:1 D5:1 B4:2 D5:1 E5:1 \
E5:3 A5:3 B5:2 C6:3 B5:3 G#5:2 A5:3 G5:3 E5:2 F#5:3 A5:3 D5:2 \
C6:2 A5:1 F5:2 A5:1 C6:2 D6:3 C6:3 G#5:2 G5:2 B5:1 D6:2 B5:1 G5:2 C6:3 D6:3 B5:1 G5:1 \
A5:1 C6:1 E6:2 D6:1 C6:2 D6:3 B5:1 G5:1 r:1 G5:1 A5:1 B5:1 \
G5:1 B5:1 D6:2 C6:1 B5:2 C6:3 A5:1 E5:1 r:1 E5:1 G5:1 A5:1 \
F5:1 A5:1 C6:2 B5:1 A5:2 B5:3 D6:1 B5:1 r:1 G5:1 A5:1 B5:1 \
C6:3 G5:3 E5:2 r:1 G5:1 A#5:1 C6:1 D6:1 C6:1 A#5:1 G5:1 \
A5:1 C6:1 E6:2 D6:1 C6:2 D6:3 B5:1 G5:1 r:1 G5:1 A5:1 B5:1 \
G#5:1 B5:1 D6:2 C6:1 B5:2 C6:3 A5:1 E5:1 r:1 A#5:1 C6:1 D6:1 \
F5:1 A5:1 C6:2 D6:1 E6:2 D#6:3 C6:1 G#5:1 D6:2 F6:1 E6:6 r:1 C6:1 G5:1 A5:2 G5:1 F5:2 D5:1 B4:2";

/// Gli accordi, `basso:note`: una battuta tra due `|`, mezza se c'è un `;`. Strofa, ponte e ritornello.
const HARMONY: &str = "\
C:E G B|B:D G|A:C E G|G:A# D F;C:E A#|F:A C E|E:G B D;A:C# E G|D:F A C|G:C D F;G:B D F|\
A:C E|G#:C E|G:A C E|F#:A D|F:A C G|F:G# C D|E:G B D|G:C D;G:B D|\
F:A C E|G:B D F|E:G B D|A:C E G|D:F A C|G:B D F|C:E G D|C:E G A#|\
F:A C E|G:B D F|G#:B D E|A:C E G;C:E G A#|D:F A C|G#:C D# G;A#:D F|C:E G|G:C D F;G:B D F";

/// I battiti al minuto: ogni battito sono due ottavi.
pub const TEMPO: u32 = 126;
/// Quanto dura la musica prima di ricominciare, in sedicesimi.
pub const STEPS: u16 = 32 * 16;
/// Il sedicesimo in cui comincia il ritornello.
pub const CHORUS: u16 = 16 * 16;

/// Chi suona una nota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voice {
    /// La melodia.
    Lead,
    /// La fondamentale dell'accordo.
    Bass,
    /// Il basso che rimbalza un'ottava sopra, più piano.
    Bounce,
    /// L'accordo, una nota alla volta.
    Chord,
    /// Una nota dell'accordo che risponde dove la melodia tace.
    Answer,
}

/// Una nota dello spartito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// Quando comincia, in sedicesimi.
    pub at: u16,
    /// Quanto dura, in ventesimi di ottavo.
    pub length: u16,
    /// L'altezza in semitoni, come nel MIDI: 60 è il do centrale, 69 il la a 440 hertz.
    pub pitch: u8,
    pub voice: Voice,
}

/// Un accordo: serve a chi può suonarlo tutto insieme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    /// Quando comincia e quanto dura, in sedicesimi.
    pub at: u16,
    pub length: u16,
    pub bass: u8,
    notes: [u8; 4],
    count: usize,
}

impl Chord {
    /// Le note sopra il basso, dalla più bassa.
    #[must_use]
    pub const fn notes(&self) -> &[u8] {
        self.notes.split_at(self.count).0
    }
}

/// Quando comincia il sedicesimo `step`, contato in quadri a `rate` quadri al secondo.
#[must_use]
pub const fn frame(step: u32, rate: u32) -> u32 {
    (step * 60 * rate + 2 * TEMPO) / (4 * TEMPO)
}

/// Lo spartito, in ordine di tempo.
pub static NOTES: [Note; LENGTH] = {
    let mut notes = [Note {
        at: 0,
        length: 0,
        pitch: 0,
        voice: Voice::Lead,
    }; LENGTH];
    write(&mut notes);
    notes
};
const LENGTH: usize = write(&mut []);

/// Gli accordi, in ordine di tempo.
pub static CHORDS: [Chord; CHANGES] = chords();
const CHANGES: usize = {
    let (text, mut count, mut index) = (HARMONY.as_bytes(), 1, 0);
    while index < text.len() {
        if matches!(text[index], b'|' | b';') {
            count += 1;
        }
        index += 1;
    }
    count
};

/// Il nome di una nota al posto `at` del testo: i semitoni dal do e dove finisce.
const fn name(text: &[u8], at: usize) -> (u8, usize) {
    let natural = match text[at] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("nota sconosciuta"),
    };
    if at + 1 < text.len() && text[at + 1] == b'#' {
        (natural + 1, at + 2)
    } else {
        (natural, at + 1)
    }
}

/// La prima nota chiamata così da `low` in su.
const fn above(name: u8, low: u8) -> u8 {
    low + (name + 120 - low) % 12
}

const fn chords() -> [Chord; CHANGES] {
    let text = HARMONY.as_bytes();
    let mut chords = [Chord {
        at: 0,
        length: 16,
        bass: 0,
        notes: [0; 4],
        count: 0,
    }; CHANGES];
    let (mut index, mut place, mut now) = (0, 0, 0);
    while index < CHANGES {
        let (bass, after) = name(text, place);
        let chord = &mut chords[index];
        chord.at = now;
        chord.bass = above(bass, 40);
        place = after;
        while place < text.len() && matches!(text[place], b':' | b' ') {
            let (note, after) = name(text, place + 1);
            // In ordine di altezza.
            let (mut slot, pitch) = (chord.count, above(note, 60));
            while slot > 0 && chord.notes[slot - 1] > pitch {
                chord.notes[slot] = chord.notes[slot - 1];
                slot -= 1;
            }
            chord.notes[slot] = pitch;
            chord.count += 1;
            place = after;
        }
        // Mezza battuta se ne comincia o ne finisce una a metà.
        if now % 16 != 0 || (place < text.len() && text[place] == b';') {
            chord.length = 8;
        }
        now += chord.length;
        place += 1;
        index += 1;
    }
    assert!(now == STEPS, "gli accordi non fanno 32 battute");
    chords
}

/// Il basso in una battuta: in quale sedicesimo, quanto dura in ventesimi di ottavo, e se rimbalza.
const BASS: [(u16, u16, bool); 6] = [
    (0, 28, false),
    (3, 10, false),
    (6, 18, true),
    (8, 28, false),
    (11, 10, false),
    (14, 18, true),
];
/// Quale nota dell'accordo suona ogni ottavo.
const SHAPE: [usize; 8] = [0, 1, 2, 1, 2, 0, 1, 2];

/// Chi scrive le note, o le conta soltanto se non c'è posto.
struct Pen<'a> {
    notes: &'a mut [Note],
    count: usize,
}

impl Pen<'_> {
    const fn put(&mut self, at: u16, length: u16, pitch: u8, voice: Voice) {
        if self.count < self.notes.len() {
            self.notes[self.count] = Note {
                at,
                length,
                pitch,
                voice,
            };
        }
        self.count += 1;
    }
}

/// Scrive lo spartito un sedicesimo alla volta, così è già in ordine. Torna quante note sono.
const fn write(notes: &mut [Note]) -> usize {
    let mut pen = Pen { notes, count: 0 };
    let text = MELODY.as_bytes();
    let chords = chords();
    // La melodia è occupata nei primi due ottavi di ogni nota: dopo c'è posto per una risposta.
    let (mut place, mut next, mut busy) = (0, 0, 0);
    let (mut index, mut at) = (0, 0);
    while at < STEPS {
        if at == next && place < text.len() {
            let rest = text[place] == b'r';
            let (name, mut after) = if rest {
                (0, place + 1)
            } else {
                name(text, place)
            };
            let mut pitch = 0;
            if !rest {
                pitch = 12 * (text[after] - b'0' + 1) + name;
                after += 1;
            }
            let eighths = (text[after + 1] - b'0') as u16;
            if !rest {
                pen.put(at, 19 * eighths, pitch, Voice::Lead);
                busy = at + if eighths < 2 { 2 } else { 4 };
            }
            next += 2 * eighths;
            place = after + 3;
        }
        if at == chords[index].at + chords[index].length {
            index += 1;
        }
        let chord = &chords[index];
        let passed = at - chord.at;
        let mut beat = 0;
        while beat < BASS.len() {
            let (when, length, bounces) = BASS[beat];
            if when == passed {
                let (pitch, voice) = if bounces {
                    (chord.bass + 12, Voice::Bounce)
                } else {
                    (chord.bass, Voice::Bass)
                };
                pen.put(at, length, pitch, voice);
            }
            beat += 1;
        }
        if at % 2 == 0 {
            let shape = SHAPE[passed as usize / 2] % chord.count;
            pen.put(at, 19, chord.notes[shape], Voice::Chord);
            if at >= busy {
                let note = chord.notes[at as usize / 2 % chord.count];
                pen.put(at, 20, note + 12, Voice::Answer);
            }
        }
        at += 1;
    }
    assert!(next == STEPS, "la melodia non fa 32 battute");
    pen.count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(wanted: Voice) -> Vec<Note> {
        let notes = NOTES.iter().filter(|note| note.voice == wanted);
        notes.copied().collect()
    }

    #[test]
    fn given_the_score_when_reading_it_then_it_is_in_order_and_stays_in_its_bars() {
        assert!(NOTES.is_sorted_by_key(|note| note.at));
        assert!(NOTES.iter().all(|note| note.at < STEPS && note.length > 0));
        assert_eq!(CHORDS.iter().map(|chord| chord.length).sum::<u16>(), STEPS);
    }

    #[test]
    fn given_the_melody_when_reading_it_then_it_is_the_approved_one_and_never_overlaps() {
        let lead = voice(Voice::Lead);
        let first: Vec<_> = lead
            .iter()
            .take(5)
            .map(|note| (note.at, note.pitch))
            .collect();
        assert_eq!(first, [(2, 76), (4, 79), (6, 81), (8, 79), (12, 76)]);
        let refrain = lead.iter().find(|note| note.at >= CHORUS).unwrap();
        assert_eq!((refrain.at, refrain.pitch), (CHORUS, 81));
        assert!(
            lead.windows(2)
                .all(|two| 10 * (two[1].at - two[0].at) >= two[0].length)
        );
        assert!(lead.iter().all(|note| (70..=89).contains(&note.pitch)));
    }

    #[test]
    fn given_the_chords_when_reading_them_then_bass_and_notes_sit_in_their_octaves() {
        assert_eq!((CHORDS[0].bass, CHORDS[0].notes()), (48, &[64, 67, 71][..]));
        // La quarta battuta ne ha due, da mezza.
        assert_eq!((CHORDS[3].at, CHORDS[3].length), (48, 8));
        assert_eq!((CHORDS[4].at, CHORDS[4].length), (56, 8));
        for chord in &CHORDS {
            assert!((40..52).contains(&chord.bass));
            assert!((2..=4).contains(&chord.notes().len()));
            assert!(chord.notes().is_sorted());
            assert!(chord.notes().iter().all(|note| (60..72).contains(note)));
        }
    }

    #[test]
    fn given_the_accompaniment_when_reading_it_then_it_keeps_the_beat_and_answers_in_the_gaps() {
        assert_eq!(voice(Voice::Chord).len(), usize::from(STEPS) / 2);
        assert!(voice(Voice::Bass).iter().all(|note| note.pitch < 52));
        assert!(voice(Voice::Bounce).iter().all(|note| note.pitch >= 52));
        let lead = voice(Voice::Lead);
        let answers = voice(Voice::Answer);
        assert!(answers.len() > 20);
        for answer in answers {
            assert!(lead.iter().all(|note| note.at != answer.at));
        }
    }

    #[test]
    fn given_a_step_when_asking_its_frame_then_the_tune_lasts_a_minute() {
        assert_eq!(frame(0, 50), 0);
        assert_eq!(frame(1, 50), 6);
        assert_eq!(frame(u32::from(STEPS), 50), 3048);
        assert_eq!(frame(u32::from(STEPS), 60), 3657);
    }

    #[test]
    fn given_the_text_of_the_score_when_writing_it_again_then_it_is_what_the_compiler_wrote() {
        let mut notes = NOTES;
        notes.reverse();

        assert_eq!(write(&mut notes), NOTES.len());
        assert_eq!(notes, NOTES);
        assert_eq!(chords(), CHORDS);
        assert_eq!(write(&mut []), NOTES.len(), "senza posto le conta soltanto");
    }

    #[test]
    #[should_panic(expected = "nota sconosciuta")]
    fn given_a_letter_that_is_no_note_when_reading_it_then_the_score_does_not_compile() {
        name(b"H", 0);
    }
}
