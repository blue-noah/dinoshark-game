//! La musica del giorno (ADR 0087) per i due chip: l'FM dell'MSX-MUSIC, lo YM2413, o due canali del PSG dove
//! non c'è.
//!
//! È una lista che `sound.s` segue dall'interruzione: un registro e il suo valore, o [`WAIT`] più i quadri da
//! aspettare, e alla fine [`AGAIN`]. Nei registri del volume ci sono i volumi interi: `sound.s` li abbassa
//! sotto i suoni del gioco.

use dinoshark_tune::{CHORUS, NOTES, Note, STEPS, Voice, frame};

pub const WAIT: u8 = 0x80;
pub const AGAIN: u8 = 0xFF;
/// I quadri al secondo.
const FRAMES: u32 = 60;
/// Quanto dura un giro, in quadri.
pub const LENGTH: u32 = frame(STEPS as u32, FRAMES);

/// Lo strumento nostro dello YM2413, una campanella: un seno con un po' della sua ottava, che si spegne piano.
const BELL: [u8; 8] = [0x21, 0x01, 0x23, 0x00, 0xF0, 0xD4, 0x00, 0xF8];
/// L'attenuazione della melodia, in passi da 3 dB; gli altri stanno sotto.
const LEAD: u8 = 6;
/// Cassa, piatto e rullante, appena accennati: le altezze che consiglia Yamaha, e i volumi.
const DRUMS: [(u8, u8); 9] = [
    (0x16, 0x20),
    (0x26, 0x05),
    (0x17, 0x50),
    (0x27, 0x05),
    (0x18, 0xC0),
    (0x28, 0x01),
    (0x36, 0x09),
    (0x37, 0xDC),
    (0x38, 0xFF),
];
const RHYTHM: u8 = 0x0E;
const RHYTHM_ON: u8 = 0x20;
const KICK: u8 = 0x10;
const SNARE: u8 = 0x08;
const HAT: u8 = 0x01;

/// Dei registri da scrivere in un quadro. A parità di quadro l'ordine è quello di arrivo.
type Writes = Vec<(u32, Vec<(u8, u8)>)>;

fn start(note: Note) -> u32 {
    frame(u32::from(note.at), FRAMES)
}

/// Il primo quadro in cui una nota non suona più; ne dura almeno due.
fn end(note: Note) -> u32 {
    let length = frame(u32::from(note.length), FRAMES) / 10;
    (start(note) + length.max(2)).min(LENGTH - 1)
}

fn hertz(pitch: u8) -> f64 {
    440.0 * 2f64.powf((f64::from(pitch) - 69.0) / 12.0)
}

/// L'altezza per lo YM2413: nove bit e l'ottava.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn fm_pitch(pitch: u8) -> (u16, u8) {
    (0..8)
        .map(|block| {
            let number = hertz(pitch) * f64::from(1 << 18) / 49_716.0 / 2f64.powi(block - 1);
            (number.round() as u16, block as u8)
        })
        .find(|(number, _)| *number < 512)
        .unwrap_or((511, 7))
}

/// La lista: le scritture in ordine di quadro, e le attese.
fn list(first: &[(u8, u8)], mut writes: Writes) -> Vec<u8> {
    writes.sort_by_key(|(at, _)| *at);
    let mut out: Vec<u8> = first.iter().flat_map(|(r, v)| [*r, *v]).collect();
    let mut now = 0;
    let wait = |out: &mut Vec<u8>, now: &mut u32, at: u32| {
        while *now < at {
            let frames = (at - *now).min(126);
            out.push(WAIT + u8::try_from(frames).expect("al più 126"));
            *now += frames;
        }
    };
    for (at, registers) in writes {
        wait(&mut out, &mut now, at);
        out.extend(registers.iter().flat_map(|(r, v)| [*r, *v]));
    }
    wait(&mut out, &mut now, LENGTH);
    out.push(AGAIN);
    out
}

/// Le note di ogni canale: la melodia, il suo raddoppio nel ritornello, il basso, l'accordo e le risposte.
#[must_use]
pub fn fm() -> Vec<u8> {
    let mut parts: [Vec<(Note, u8)>; 5] = Default::default();
    for note in &NOTES {
        let (channel, quieter) = match note.voice {
            Voice::Lead => (0, 0),
            Voice::Bass => (2, 1),
            Voice::Bounce => (2, 2),
            Voice::Chord => (3, 3),
            Voice::Answer => (4, 4),
        };
        parts[channel].push((*note, LEAD + quieter));
        if note.voice == Voice::Lead && note.at >= CHORUS {
            let lower = Note {
                pitch: note.pitch - 12,
                ..*note
            };
            parts[1].push((lower, LEAD + 3));
        }
    }
    let mut writes = Writes::new();
    for (channel, part) in (0_u8..).zip(&parts) {
        let mut volume = None;
        for (index, (note, quieter)) in part.iter().enumerate() {
            let (number, block) = fm_pitch(note.pitch);
            let [high, low] = number.to_be_bytes();
            let key = block << 1 | high;
            let mut registers = vec![(0x10 + channel, low)];
            if volume != Some(*quieter) {
                registers.push((0x30 + channel, *quieter));
                volume = Some(*quieter);
            }
            registers.push((0x20 + channel, 0x10 | key));
            writes.push((start(*note), registers));
            // Si lascia andare prima della prossima, se no non riparte.
            let next = part.get(index + 1).map_or(LENGTH, |(next, _)| start(*next));
            writes.push((end(*note).min(next - 1), vec![(0x20 + channel, key)]));
        }
    }
    for at in (0..STEPS).step_by(2) {
        let beat = at / 2 % 8;
        let mut hits = 0;
        if beat % 2 == 1 || at >= CHORUS {
            hits |= HAT;
        }
        if matches!(beat, 0 | 3 | 4) {
            hits |= KICK;
        }
        if matches!(beat, 2 | 6) && at >= CHORUS / 2 {
            hits |= SNARE;
        }
        if hits != 0 {
            let at = frame(u32::from(at), FRAMES);
            writes.push((at, vec![(RHYTHM, RHYTHM_ON | hits)]));
            writes.push((at + 4, vec![(RHYTHM, RHYTHM_ON)]));
        }
    }
    let bell = (0..).zip(BELL);
    let first: Vec<_> = bell.chain(DRUMS).chain([(RHYTHM, RHYTHM_ON)]).collect();
    list(&first, writes)
}

/// Solo melodia e basso, sui primi due canali del PSG: il terzo è dei suoni. Il volume cala un passo alla volta.
#[must_use]
pub fn psg() -> Vec<u8> {
    let mut writes = Writes::new();
    let mut parts: [Vec<(Note, u8, u32)>; 2] = Default::default();
    for note in &NOTES {
        match note.voice {
            Voice::Lead => parts[0].push((*note, 6, 20)),
            Voice::Bass | Voice::Bounce => parts[1].push((*note, 5, 10)),
            Voice::Chord | Voice::Answer => {}
        }
    }
    for (channel, part) in (0_u8..).zip(&parts) {
        for (index, (note, volume, pace)) in part.iter().enumerate() {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let period = (3_579_545.0 / 32.0 / hertz(note.pitch)).round() as u16;
            let [high, low] = period.to_be_bytes();
            let pitch = [(2 * channel, low), (2 * channel + 1, high)];
            let mut registers = pitch.to_vec();
            registers.push((8 + channel, *volume));
            writes.push((start(*note), registers));
            let next = part
                .get(index + 1)
                .map_or(LENGTH, |(next, ..)| start(*next));
            let end = end(*note).min(next - 1);
            for (step, at) in (1_u8..3).zip((start(*note) + pace..end).step_by(*pace as usize)) {
                writes.push((at, vec![(8 + channel, volume - step)]));
            }
            writes.push((end, vec![(8 + channel, 0)]));
        }
    }
    list(&[], writes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// I registri quadro per quadro, e quanti quadri dura la lista.
    fn play(list: &[u8]) -> (Vec<(u32, u8, u8)>, u32) {
        let (mut writes, mut now, mut at) = (Vec::new(), 0, 0);
        while list[at] != AGAIN {
            if list[at] >= WAIT {
                now += u32::from(list[at] - WAIT);
                at += 1;
            } else {
                writes.push((now, list[at], list[at + 1]));
                at += 2;
            }
        }
        assert_eq!(at, list.len() - 1);
        (writes, now)
    }

    #[test]
    fn given_either_list_when_playing_it_then_it_fits_a_bank_and_lasts_a_minute() {
        for list in [fm(), psg()] {
            assert!(list.len() <= 0x4000, "{} byte", list.len());
            assert_eq!(play(&list).1, LENGTH);
        }
    }

    #[test]
    fn given_the_a_at_440_hertz_when_asking_its_fm_pitch_then_the_chip_plays_it() {
        let (number, block) = fm_pitch(69);
        let played =
            f64::from(number) * 49_716.0 / f64::from(1 << 18) * 2f64.powi(i32::from(block) - 1);
        assert!((played - 440.0).abs() < 1.0, "{played}");
    }

    #[test]
    fn given_the_fm_list_when_playing_it_then_every_key_is_released_and_stays_soft() {
        let (writes, _) = play(&fm());
        for channel in 0..5 {
            let keys: Vec<bool> = writes
                .iter()
                .filter(|(_, register, _)| *register == 0x20 + channel)
                .map(|(.., value)| value & 0x10 != 0)
                .collect();
            assert!(keys.len() > 40, "{channel}");
            assert!(
                keys.chunks(2).all(|pair| pair == [true, false]),
                "{channel}"
            );
        }
        // Con i due passi in meno sotto un suono restano nei quattro bit.
        for (_, register, value) in writes {
            if (0x30..0x36).contains(&register) {
                assert!((LEAD..=13).contains(&value));
            }
        }
    }

    #[test]
    fn given_the_psg_list_when_playing_it_then_it_leaves_the_third_channel_alone_and_ends_silent() {
        let (writes, _) = play(&psg());
        assert!(
            writes
                .iter()
                .all(|(_, register, _)| matches!(register, 0..=3 | 8 | 9))
        );
        let mut volumes = writes.iter().filter(|(_, register, _)| *register >= 8);
        assert!(
            volumes
                .clone()
                .all(|(.., volume)| *volume == 0 || (3..=6).contains(volume))
        );
        assert_eq!(volumes.next_back().unwrap().2, 0);
    }
}
