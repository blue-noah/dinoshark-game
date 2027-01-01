//! La musica del titolo e i suoni, per i tre canali del PSG.
//!
//! Le note sono quelle del gioco (ADR 0022 e 0062), le stesse dell'Amiga. Il compilatore ne fa liste di
//! [`Note`]: una routine in assembly (`sound.s`) le segue a ogni quadro, una lista per canale, qualunque
//! cosa stia facendo il gioco.

use dinoshark_core::{Event, Rainbow};

/// L'orologio del PSG diviso per 16, e poi per il periodo, dà la nota.
const CLOCK: u32 = 3_579_545 / 32;
/// I quadri al secondo. Su una macchina a 50 Hz tutto va un sesto più piano.
const FRAMES: u32 = 60;

/// Una nota come la legge `sound.s`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Note {
    /// Il periodo del PSG in sedicesimi, e quanto cambia a ogni quadro.
    period: u16,
    slide: i16,
    /// Il volume in 256esimi, e quanto cala a ogni quadro.
    volume: u16,
    fade: u16,
    /// Quanti quadri dura; 0 è la fine della lista, [`AGAIN`] la ricomincia.
    frames: u8,
}

const END: Note = Note {
    period: 0,
    slide: 0,
    volume: 0,
    fade: 0,
    frames: 0,
};
/// Ricomincia dalla nota che c'è `period` byte prima.
const AGAIN: u8 = 255;

/// Una nota di `frames` quadri che scivola da `from` a `to` hertz, e si spegne verso la fine.
#[allow(clippy::cast_possible_truncation)]
const fn note(frames: u32, from: u32, to: u32, volume: u32) -> Note {
    let (start, end) = (CLOCK * 16 / from, CLOCK * 16 / to);
    Note {
        period: start as u16,
        slide: ((end.cast_signed() - start.cast_signed()) / frames.cast_signed()) as i16,
        volume: (volume * 256) as u16,
        // Alla fine resta un terzo del volume: il PSG ha passi logaritmici.
        fade: (volume * 256 * 2 / 3 / frames) as u16,
        frames: frames as u8,
    }
}

/// Silenzio per `frames` quadri.
const fn rest(frames: u32) -> Note {
    note(frames, 440, 440, 0)
}

const fn frames(milliseconds: u32) -> u32 {
    (milliseconds * FRAMES + 500) / 1000
}

/// Le note di un suono: al più quattro, e la fine.
pub type Tune = [Note; 5];

/// Una nota da `from` a `to` hertz, lunga `length` millisecondi.
const fn one(length: u32, from: u32, to: u32, volume: u32) -> Tune {
    [note(frames(length), from, to, volume), END, END, END, END]
}

/// Quattro note, una ogni `pace` millisecondi, e l'ultima lunga `last`.
const fn four(pace: u32, last: u32, pitches: [u32; 4], volume: u32) -> Tune {
    let [a, b, c, d] = pitches;
    let (each, last) = (frames(pace), frames(last));
    [
        note(each, a, a, volume),
        note(each, b, b, volume),
        note(each, c, c, volume),
        note(last, d, d, volume),
        END,
    ]
}

/// La nota di un colore: do, re, mi, sol, la e il do sopra.
const fn bite(pitch: u32) -> Tune {
    let high = pitch * 28 / 25;
    [
        note(frames(90), pitch, high, 12),
        note(frames(120), high, pitch, 12),
        END,
        END,
        END,
    ]
}

static JUMP: Tune = one(140, 330, 700, 11);
static EAT: [Tune; 6] = [
    bite(523),
    bite(587),
    bite(659),
    bite(784),
    bite(880),
    bite(1047),
];
static BOUNCE: Tune = one(280, 170, 520, 13);
static PURIFY: Tune = [
    note(4, 1568, 1568, 11),
    note(4, 2093, 2093, 11),
    note(12, 2637, 2637, 11),
    END,
    END,
];
static BUMP: Tune = one(100, 240, 150, 12);
static PUSH: Tune = one(300, 520, 260, 12);
static FALL: Tune = one(500, 700, 140, 11);
/// La fanfara di START e la ninna nanna del letto.
pub static FANFARE: Tune = four(110, 300, [523, 659, 784, 1047], 12);
pub static LULLABY: Tune = four(400, 900, [392, 330, 392, 262], 11);

/// Il suono di un fatto della giornata; atterrare succede troppo spesso.
#[must_use]
pub fn of(event: Event) -> Option<&'static Tune> {
    Some(match event {
        Event::Jumped => &JUMP,
        Event::Ate(food) => match food.color() {
            Rainbow::Red => &EAT[0],
            Rainbow::Orange => &EAT[1],
            Rainbow::Yellow => &EAT[2],
            Rainbow::Green => &EAT[3],
            Rainbow::Blue => &EAT[4],
            Rainbow::Violet => &EAT[5],
        },
        Event::Bounced => &BOUNCE,
        Event::Purified(_) => &PURIFY,
        Event::Bumped(_) => &BUMP,
        Event::Pushed => &PUSH,
        Event::FellInPit => &FALL,
        Event::ReachedBed => &LULLABY,
        Event::Landed => return None,
    })
}

/// La melodia del titolo, la stessa dell'Amiga, in mezzi quarti: quando, quanto dura e la nota, in
/// semitoni dal do centrale.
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
/// I quadri di mezzo quarto: 0,19 secondi.
const HALF: u32 = 11;
/// Un'ottava dal do centrale, in centesimi di hertz.
const OCTAVE: [u32; 12] = [
    26163, 27718, 29366, 31113, 32963, 34923, 36999, 39200, 41530, 44000, 46616, 49388,
];

const fn pitch(semitones: i32) -> u32 {
    let base = OCTAVE[semitones.rem_euclid(12).cast_unsigned() as usize];
    let octave = semitones.div_euclid(12);
    let scaled = if octave >= 0 {
        base << octave
    } else {
        base >> -octave
    };
    (scaled + 50) / 100
}

/// Le note di un canale della musica: le più sono quelle del canale degli accordi, otto a battuta.
const LONGEST: usize = 8 * 8 + 2;
type Part = [Note; LONGEST];

/// Chiude la lista di `count` note: si ricomincia dalla nota `first`.
#[allow(clippy::cast_possible_truncation)]
const fn close(mut part: Part, count: usize, first: usize) -> Part {
    part[count] = Note {
        period: ((count - first) * size_of::<Note>()) as u16,
        frames: AGAIN,
        ..END
    };
    part
}

/// La melodia al volume `volume`, `late` quadri dopo.
const fn melody(volume: u32, late: u32) -> Part {
    let mut part = [END; LONGEST];
    let mut count = 0;
    if late > 0 {
        part[0] = rest(late);
        count = 1;
    }
    let first = count;
    let mut bar = 0;
    while bar < MELODY.len() {
        let mut now = 0;
        let mut index = 0;
        while index < MELODY[bar].len() {
            let (at, length, semitones) = MELODY[bar][index];
            if at > now {
                part[count] = rest((at - now) * HALF);
                count += 1;
            }
            let hertz = pitch(semitones);
            part[count] = note(length * HALF, hertz, hertz, volume);
            count += 1;
            now = at + length;
            index += 1;
        }
        if now < 8 {
            part[count] = rest((8 - now) * HALF);
            count += 1;
        }
        bar += 1;
    }
    close(part, count, first)
}

/// Il basso sui tempi forti, alternando la quinta, e in levare le due note dell'accordo, una dopo l'altra.
const fn chords() -> Part {
    let mut part = [END; LONGEST];
    let mut count = 0;
    let mut bar = 0;
    while bar < CHORDS.len() {
        let [bass, low, high] = CHORDS[bar];
        let mut half = 0;
        while half < 2 {
            let root = pitch(bass + 7 * half);
            let (low, high) = (pitch(low), pitch(high));
            part[count] = note(2 * HALF, root, root, 12);
            part[count + 1] = note(HALF / 2, low, low, 8);
            part[count + 2] = note(HALF / 2 + 1, high, high, 8);
            part[count + 3] = note(HALF - 1 + HALF % 2, low, low, 7);
            count += 4;
            half += 1;
        }
        bar += 1;
    }
    close(part, count, 0)
}

/// La musica del titolo: la melodia, il basso con gli accordi e l'eco.
pub static THEME: [Part; 3] = [melody(13, 0), chords(), melody(8, 7)];

#[cfg(test)]
mod tests {
    use super::*;

    fn length(part: &[Note]) -> u32 {
        part.iter()
            .take_while(|note| note.frames != AGAIN)
            .map(|note| u32::from(note.frames))
            .sum()
    }

    #[test]
    fn given_the_theme_when_adding_up_its_parts_then_they_start_again_together() {
        assert_eq!(THEME.each_ref().map(|part| length(part)), [704, 704, 711]);
    }

    #[test]
    fn given_every_part_of_the_theme_when_it_ends_then_it_goes_back_to_its_first_note() {
        for (part, first) in THEME.iter().zip([0, 0, 1]) {
            let end = part.iter().position(|note| note.frames == AGAIN).unwrap();
            let back = usize::from(part[end].period) / size_of::<Note>();
            assert_eq!(end - back, first);
        }
    }

    #[test]
    fn given_any_sound_when_it_plays_then_periods_and_volumes_stay_in_range() {
        let eat = EAT.iter();
        let others = [
            &JUMP, &BOUNCE, &PURIFY, &BUMP, &PUSH, &FALL, &FANFARE, &LULLABY,
        ];
        let notes = eat.chain(others).flatten().chain(THEME.iter().flatten());
        for note in notes.filter(|note| note.frames != 0 && note.frames != AGAIN) {
            let last = i32::from(note.period) + i32::from(note.slide) * i32::from(note.frames);
            assert!((16..16 * 4096).contains(&last), "{note:?}");
            assert!(
                note.volume >= note.fade * u16::from(note.frames) && note.volume < 16 * 256,
                "{note:?}"
            );
        }
    }

    #[test]
    fn given_the_a_above_middle_c_when_computing_its_period_then_the_psg_plays_440_hertz() {
        assert_eq!(note(10, 440, 440, 10).period / 16, 254);
    }

    #[test]
    fn given_each_event_when_asking_its_sound_then_only_landing_is_silent() {
        assert!(of(Event::Landed).is_none());
        assert_eq!(of(Event::Jumped), Some(&JUMP));
        assert_eq!(
            of(Event::Ate(dinoshark_core::Food::Strawberry)),
            Some(&EAT[0])
        );
    }
}
