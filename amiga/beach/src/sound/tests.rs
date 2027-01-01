use alloc::vec::Vec;

use dinoshark_core::Food;

use super::*;

const CUES: [Cue; 9] = [
    Cue::Jump,
    Cue::Eat(Rainbow::Violet),
    Cue::Bounce,
    Cue::Purify,
    Cue::Bump,
    Cue::Push,
    Cue::Fall,
    Cue::Plate,
    Cue::Lullaby,
];

/// Quanto suona un canale, in hertz.
fn hertz(tone: Tone) -> f64 {
    f64::from(CLOCK) / (f64::from(tone.period) * 2.0 * f64::from(tone.words))
}

fn quiet(tones: [Tone; CHANNELS]) -> bool {
    tones.iter().all(|tone| tone.volume == 0)
}

#[test]
fn given_the_waves_when_looping_them_then_each_one_is_balanced_and_starts_from_zero() {
    let waves = waves().map(u8::cast_signed);
    let mut at = 0;
    for (turn, (place, words)) in TURNS.into_iter().zip(PLACES) {
        let turn = turn as usize;
        assert_eq!((place, 2 * usize::from(words)), (at, turn));
        let wave = &waves[at..at + turn];
        assert_eq!(wave[0], 0);
        assert_eq!(wave.iter().map(|level| i32::from(*level)).sum::<i32>(), 0);
        assert!(wave.iter().any(|level| *level > 80), "{turn}: troppo piano");
        at += turn;
    }
    assert_eq!(at, WAVE_BYTES);
}

#[test]
fn given_every_sound_when_playing_it_then_paula_can_follow_and_it_ends_in_silence() {
    for cue in CUES {
        let mut band = Band::new(false);
        band.play(cue);
        let mut heard = false;
        for _ in 0..120 {
            for tone in band.step() {
                assert!(u32::from(tone.period) >= SHORTEST, "{cue:?}: {tone:?}");
                assert!(u32::from(tone.volume) <= LOUDEST);
                assert!(tone.wave + 2 * usize::from(tone.words) <= WAVE_BYTES);
                assert_eq!(tone.wave % 2, 0);
                heard |= tone.volume > 0;
            }
        }
        assert!(heard, "{cue:?}");
        assert!(quiet(band.step()), "{cue:?}");
    }
}

#[test]
fn given_a_jump_when_playing_it_then_it_rises_and_fades_on_both_sides() {
    let mut band = Band::new(false);
    band.play(Cue::Jump);

    let heard: Vec<[Tone; CHANNELS]> = (0..7).map(|_| band.step()).collect();

    assert!((hertz(heard[0][0]) - 330.0).abs() < 5.0);
    assert!(
        heard
            .windows(2)
            .all(|two| two[1][0].period < two[0][0].period)
    );
    assert!(
        heard
            .windows(2)
            .all(|two| two[1][0].volume < two[0][0].volume)
    );
    assert!(
        heard
            .iter()
            .all(|tones| tones[0] == tones[1] && tones[2] == SILENCE)
    );
}

#[test]
fn given_the_tune_when_it_ends_then_it_starts_again_the_same() {
    let mut band = Band::new(false);
    band.start_tune();
    // La prima volta manca la coda delle ultime note: si confrontano le due dopo.
    for _ in 0..TUNE {
        band.step();
    }

    let second: Vec<_> = (0..TUNE).map(|_| band.step()).collect();
    let third: Vec<_> = (0..TUNE).map(|_| band.step()).collect();

    assert_eq!(second, third);
    assert!((hertz(second[0][TUNE_CHANNEL]) - 523.25).abs() < 5.0);
    assert!((hertz(second[0][BASS_CHANNEL]) - 130.8).abs() < 2.0);
}

#[test]
fn given_the_score_when_reading_it_then_a_quarter_lasts_nineteen_frames_and_nothing_is_late() {
    let score = &SCORE;

    assert!(score.is_sorted_by_key(|(at, ..)| *at));
    assert!(score.last().unwrap().0 < TUNE);
    let bass: Vec<u32> = score
        .iter()
        .filter(|(_, channel, _)| *channel == BASS_CHANNEL)
        .map(|(at, ..)| *at)
        .collect();
    assert_eq!(bass[..5], [0, 19, 38, 57, 76]);
}

#[test]
fn given_the_sound_off_when_playing_then_nothing_is_heard_until_it_is_on_again() {
    let mut band = Band::new(true);
    band.start_tune();
    band.play(Cue::Plate);
    assert!((0..100).all(|_| quiet(band.step())));

    band.toggle();
    assert!((0..40).any(|_| !quiet(band.step())));

    band.toggle();
    assert!(band.muted());
    assert!(quiet(band.step()));
}

#[test]
fn given_the_tune_when_stopping_it_then_it_fades_away() {
    let mut band = Band::new(false);
    band.start_tune();
    band.step();
    band.stop_tune();

    assert!(!quiet(band.step()));
    assert!((0..100).map(|_| band.step()).last().is_some_and(quiet));
}

#[test]
fn given_too_many_sounds_when_playing_then_the_extra_notes_are_lost() {
    let mut band = Band::new(false);
    for _ in 0..10 {
        band.play(Cue::Lullaby);
    }

    assert!(band.waiting.iter().all(Option::is_some));
}

#[test]
fn given_what_happens_in_a_day_when_asking_its_sound_then_only_landing_is_silent() {
    let level = dinoshark_core::Level::from_ascii(crate::LEVEL).unwrap();
    let tile = level.foods()[0].0;
    let events = [
        (Event::Jumped, Some(Cue::Jump)),
        (Event::Landed, None),
        (Event::FellInPit, Some(Cue::Fall)),
        (Event::ReachedBed, Some(Cue::Lullaby)),
        (
            Event::Ate(Food::Strawberry),
            Some(Cue::Eat(Food::Strawberry.color())),
        ),
        (Event::Bumped(tile), Some(Cue::Bump)),
        (Event::Purified(0), Some(Cue::Purify)),
        (Event::Bounced, Some(Cue::Bounce)),
        (Event::Pushed, Some(Cue::Push)),
    ];
    for (event, cue) in events {
        assert_eq!(Cue::of(event), cue);
    }
}

#[test]
fn given_the_music_of_the_day_when_it_ends_then_it_starts_again_the_same_and_stays_quiet() {
    let mut band = Band::new(false);
    band.start_day();
    for _ in 0..DAY {
        band.step();
    }

    let second: Vec<_> = (0..DAY).map(|_| band.step()).collect();
    let third: Vec<_> = (0..DAY).map(|_| band.step()).collect();

    assert_eq!(second, third);
    for tone in second.iter().flatten() {
        assert!(
            u32::from(tone.period) >= SHORTEST && tone.volume <= 8,
            "{tone:?}"
        );
    }
    // Ogni canale ha la sua parte, anche quello che risponde solo nelle pause; la prima nota è il basso in do.
    for channel in 0..CHANNELS {
        let heard = second.iter().filter(|tones| tones[channel].volume > 0);
        assert!(heard.count() > DAY as usize / 10, "{channel}");
    }
    assert!((hertz(second[0][BASS_CHANNEL]) - 130.8).abs() < 2.0);
}

#[test]
fn given_a_sound_during_the_day_when_playing_it_then_the_melody_goes_on_more_softly() {
    // All'inizio del ritornello suonano tutti.
    let chorus = day::frame(u32::from(day::CHORUS), FRAMES) + 1;
    let (mut alone, mut covered) = (Band::new(false), Band::new(false));
    for band in [&mut alone, &mut covered] {
        band.start_day();
        for _ in 0..chorus {
            band.step();
        }
    }

    covered.play(Cue::Push);
    let (before, during) = (alone.step(), covered.step());

    assert_eq!(during[ANSWER_CHANNEL], during[CHORD_CHANNEL]);
    assert!(during[CHORD_CHANNEL].volume > 20);
    for channel in [TUNE_CHANNEL, BASS_CHANNEL] {
        assert_eq!(during[channel].period, before[channel].period);
        assert_eq!(during[channel].volume, before[channel].volume.div_ceil(2));
    }
    // Finito il suono torna tutto com'era.
    for _ in 0..50 {
        alone.step();
        covered.step();
    }
    assert!((0..200).all(|_| alone.step() == covered.step()));
}
