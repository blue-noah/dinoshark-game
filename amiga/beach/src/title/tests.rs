use std::collections::HashSet;

use super::source::{PICTURE, STEPS};
use super::*;

const FIRE: Stick = Stick {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: true,
};
const RIGHT: Stick = Stick {
    right: true,
    fire: false,
    ..FIRE
};
const LEFT: Stick = Stick {
    left: true,
    fire: false,
    ..FIRE
};
const DOWN: Stick = Stick {
    down: true,
    fire: false,
    ..FIRE
};
const NOTHING: Stick = Stick {
    fire: false,
    ..FIRE
};

/// Le attese della lista come riga e punto, con le righe dopo la 255 contate avanti.
fn waits(words: &[u16]) -> Vec<(u16, u16)> {
    let mut lines = Vec::new();
    let mut wrapped = false;
    for pair in words
        .as_chunks::<2>()
        .0
        .iter()
        .filter(|pair| pair[0] & 1 == 1)
    {
        let row = pair[0] >> 8;
        let row = if wrapped { row + 256 } else { row };
        wrapped |= pair[0] >> 8 == 0xFF;
        lines.push((row, pair[0] & 0xFE));
    }
    lines
}

/// I colori a 24 bit mostrati in un quadro: esegue la lista come il copper, e a ogni riga prende i
/// posti che i bitplane usano.
fn shown(words: &[u16]) -> HashSet<u32> {
    let mut colours = [0_u32; 256];
    let mut bank = 0;
    let mut low = false;
    let mut seen = HashSet::new();
    let mut line = 0;
    let mut show = |upto: usize, colours: &[u32; 256], line: &mut usize| {
        while *line < upto.min(LINES) {
            for x in 0..320 {
                seen.insert(colours[usize::from(index(x, *line))]);
            }
            *line += 1;
        }
    };
    let mut beams = waits(words).into_iter();
    for pair in words.as_chunks::<2>().0 {
        if pair[0] & 1 == 1 {
            let (row, _) = beams.next().unwrap();
            show(
                (usize::from(row) + 1).saturating_sub(TOP),
                &colours,
                &mut line,
            );
            continue;
        }
        match pair[0] {
            register::BPLCON3 => {
                bank = usize::from(pair[1] >> 13);
                low = pair[1] & LOCT != 0;
            }
            at @ 0x180..0x1C0 => {
                let index = 32 * bank + usize::from(at - 0x180) / 2;
                let value = u32::from(pair[1]);
                let spread = (value & 0xF00) << 8 | (value & 0xF0) << 4 | value & 0xF;
                colours[index] = if low {
                    colours[index] & 0xF0_F0F0 | spread
                } else {
                    spread << 4 | spread
                };
            }
            _ => {}
        }
    }
    show(LINES, &colours, &mut line);
    seen
}

/// Il posto della tavolozza di un punto della schermata.
fn index(x: usize, y: usize) -> u8 {
    (0..PLANES).fold(0, |all, plane| {
        let byte = PICTURE[plane * PLANE_BYTES + y * ROW_BYTES + x / 8];
        all | (byte >> (7 - x % 8) & 1) << plane
    })
}

#[test]
fn given_the_list_when_reading_its_waits_then_the_beam_never_goes_back() {
    let (words, _) = build(0x1000);

    let lines = waits(&words);

    assert!(lines.is_sorted_by(|a, b| a < b), "{lines:?}");
    assert_eq!(lines.last(), Some(&(0x1FF, 0xFE)));
}

#[test]
fn given_a_line_when_counting_its_moves_then_they_fit_before_the_next_wait() {
    let (words, _) = build(0x1000);
    let mut since = None;
    let mut beam = waits(&words).into_iter();

    for pair in words.as_chunks::<2>().0 {
        if pair[0] & 1 == 1 {
            let (row, across) = beam.next().unwrap();
            let now = u32::from(row) * 227 + u32::from(across);
            if let Some((start, moves)) = since {
                // Una `MOVE` costa quattro cicli; un quinto in più per i bitplane.
                assert!(start + moves * 5 <= now, "riga {row}: {moves} scritture");
            }
            since = Some((now, 0_u32));
        } else if let Some((_, moves)) = &mut since {
            *moves += 1;
        }
    }
}

#[test]
fn given_a_frame_when_counting_its_colours_then_they_are_many_more_than_the_palette() {
    let (mut words, layout) = build(0x1000);
    layout.light(&mut words, &Shades::default(), 60);

    let colours = shown(&words).len();

    assert!(colours > 400, "{colours}");
}

#[test]
fn given_two_frames_when_lighting_them_then_the_list_stays_as_long_and_only_the_colours_change() {
    let (blank, layout) = build(0x1000);
    let shades = Shades::default();
    let (mut one, mut two) = (blank.clone(), blank.clone());

    layout.light(&mut one, &shades, 10);
    layout.light(&mut two, &shades, 40);

    assert_ne!(one, two);
    for words in [&one, &two] {
        for (before, after) in blank
            .as_chunks::<2>()
            .0
            .iter()
            .zip(words.as_chunks::<2>().0)
        {
            assert_eq!(before[0], after[0]);
        }
    }
}

#[test]
fn given_any_time_when_lighting_then_every_table_is_wide_enough() {
    let (mut words, layout) = build(0x1000);
    let shades = Shades::default();

    for frame in (0..5000).step_by(7).chain([50 * 60 * 60 * 24]) {
        layout.light(&mut words, &shades, frame);
    }
}

#[test]
fn given_a_fast_machine_when_going_on_frame_by_frame_then_it_shows_the_same_as_starting_there() {
    let (mut words, layout) = build(0x1000);
    let shades = Shades::default();
    let mut whole = words.clone();
    layout.light(&mut words, &shades, 0);

    for frame in 1..700 {
        layout.live(&mut words, &shades, frame, true);
        layout.light(&mut whole, &shades, frame);
        assert!(words == whole, "quadro {frame}");
    }
}

#[test]
fn given_a_slow_machine_when_going_on_then_it_does_about_half_the_work_and_is_a_frame_behind() {
    let (mut words, layout) = build(0x1000);
    let shades = Shades::default();
    let mut whole = words.clone();
    layout.light(&mut words, &shades, 0);

    for frame in 1..200 {
        layout.live(&mut words, &shades, frame, false);
    }

    // Al quadro 199, dispari, il mare è quello del 198 e il resto è di adesso.
    layout.light(&mut whole, &shades, 199);
    layout.sea(&mut whole, &shades, 198);
    assert_eq!(words, whole);
}

#[test]
fn given_two_colours_when_mixing_then_it_goes_from_one_to_the_other() {
    assert_eq!(mix(0x10_2030, 0xF0_E0D0, 0), 0x10_2030);
    assert_eq!(mix(0x10_2030, 0xF0_E0D0, 128), 0x80_8080);
    assert_eq!(mix(0x10_2030, 0xF0_E0D0, 256), 0xF0_E0D0);
    assert_eq!(mix(0x10_2030, 0xF0_E0D0, 900), 0xF0_E0D0);
}

#[test]
fn given_a_whole_turn_when_waving_then_it_goes_down_and_up_again() {
    assert_eq!([0, 64, 128, 192, 256].map(wave), [256, 128, 0, 128, 256]);
}

#[test]
fn given_a_difficulty_when_writing_its_label_then_only_the_label_changes() {
    let mut planes = PICTURE[..BYTES].to_vec();

    write_label(&mut planes, &PICTURE[BYTES..], Difficulty::Easy);
    assert_eq!(planes, PICTURE[..BYTES], "la schermata nasce già facile");

    write_label(&mut planes, &PICTURE[BYTES..], Difficulty::Hard);
    let changed: Vec<usize> = (0..BYTES)
        .filter(|at| planes[*at] != PICTURE[*at])
        .map(|at| at % PLANE_BYTES)
        .collect();
    assert_ne!(changed.len(), 0);
    for at in changed {
        assert!((LABEL_TOP..LABEL_TOP + LABEL_ROWS).contains(&(at / ROW_BYTES)));
        assert!((LABEL_LEFT..LABEL_LEFT + LABEL_BYTES).contains(&(at % ROW_BYTES)));
    }
}

#[test]
fn given_fire_when_pressed_then_the_game_begins_easy_after_the_leap() {
    let mut title = Title::default();
    assert_eq!(title.step(NOTHING), Step::Stay);
    assert_eq!(title.step(FIRE), Step::Stay);

    let waited = (1..1000).find(|_| title.step(NOTHING) == Step::Begin);

    assert_eq!(waited, Some(LEAP));
    assert_eq!(title.difficulty, Difficulty::Easy);
}

#[test]
fn given_fire_held_since_before_when_the_title_appears_then_it_waits_for_a_new_press() {
    let mut title = Title::default();

    for _ in 0..200 {
        assert_eq!(title.step(FIRE), Step::Stay);
    }
}

#[test]
fn given_left_and_right_when_pressed_then_the_difficulty_changes_once_for_each_press() {
    let mut title = Title::default();
    title.step(NOTHING);

    assert_eq!(title.step(RIGHT), Step::Relabel);
    assert_eq!(title.step(RIGHT), Step::Stay);
    assert_eq!(title.difficulty, Difficulty::Normal);
    title.step(NOTHING);
    assert_eq!(title.step(LEFT), Step::Relabel);
    assert_eq!(title.difficulty, Difficulty::Easy);
}

#[test]
fn given_a_long_wait_when_watching_then_everybody_stays_on_the_screen() {
    let mut title = Title::default();
    let mut twinkles = HashSet::new();
    let mut last: Option<i32> = None;
    for _ in 0..4000 {
        title.step(NOTHING);
        let (_, _, (x, y)) = title.dinoshark();
        assert!((44..=204).contains(&x) && y == 171);
        if let Some(last) = last {
            assert!((x - last).abs() <= 1, "un passo troppo lungo");
        }
        last = Some(x);
        for (_, (x, y)) in [title.crab(), title.boat()] {
            assert!((0..=272).contains(&x) && (0..=216).contains(&y));
        }
        if let Some((art, (x, y))) = title.twinkle() {
            assert!((0..305).contains(&x) && (0..241).contains(&y));
            twinkles.insert(art);
        }
    }
    assert_eq!(twinkles.len(), TWINKLES.len());
}

#[test]
fn given_start_pressed_when_leaping_then_the_dinoshark_goes_up_and_lands_where_it_was() {
    let mut title = Title::default();
    for _ in 0..50 {
        title.step(NOTHING);
    }
    title.step(FIRE);
    let (_, _, (start, _)) = title.dinoshark();
    let mut highest = 171;
    for _ in 0..LEAP {
        title.step(NOTHING);
        let (_, _, (x, y)) = title.dinoshark();
        assert_eq!(x, start);
        highest = highest.min(y);
    }
    assert!((125..140).contains(&highest), "{highest}");
    assert_eq!(title.dinoshark(), (Pose::Stand, true, (start, 171)));
    assert!(title.begun());
}

#[test]
fn given_down_when_pressed_then_the_sound_changes_once() {
    let mut title = Title::default();
    title.step(NOTHING);

    assert_eq!(title.step(DOWN), Step::Sound);
    assert_eq!(title.step(DOWN), Step::Stay);
}

#[test]
fn given_the_sound_when_drawing_its_icon_then_on_is_the_one_of_the_picture() {
    let mut planes = PICTURE[..BYTES].to_vec();

    draw_sound(&mut planes, &PICTURE[BYTES..], false);
    assert_eq!(planes, PICTURE[..BYTES]);
    draw_sound(&mut planes, &PICTURE[BYTES..], true);
    assert_ne!(planes, PICTURE[..BYTES]);
    draw_sound(&mut planes, &PICTURE[BYTES..], false);
    assert_eq!(planes, PICTURE[..BYTES]);
}

/// I bitplane della schermata, a parole.
fn plane_words() -> Vec<u16> {
    let pairs = PICTURE[..BYTES].as_chunks::<2>().0;
    pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect()
}

#[test]
fn given_the_letters_when_they_sway_then_they_follow_the_wave_and_come_back_as_they_were() {
    let start = plane_words();
    let mut planes = start.clone();
    let mut swaying = Swaying::default();
    let mut highest = 0;

    for frame in 0..1400 {
        swaying.step(&mut planes, STEPS, frame);
        for (letter, height) in swaying.heights.into_iter().enumerate() {
            let at = (frame as usize + 2 * SWAY_AT.len() - FOLLOW * letter) % SWAY_AT.len();
            // All'inizio devono raggiungere l'onda; poi restano indietro di un punto al massimo.
            assert!(frame < 40 || (SWAY_AT[at] - height).abs() <= 1);
            highest = highest.max(height);
        }
    }
    assert_eq!(highest, SWAY);
    assert_ne!(planes, start);

    // Rimessa ogni lettera al suo posto, i bitplane sono quelli di prima.
    let steps = usize::try_from(2 * SWAY).unwrap();
    for (letter, height) in swaying.heights.into_iter().enumerate() {
        for higher in height.min(0)..height.max(0) {
            let step = usize::try_from(higher + SWAY).unwrap();
            flip(&mut planes, STEPS, letter * steps + step);
        }
    }
    assert_eq!(planes, start);
}

#[test]
fn given_the_letters_when_they_sway_then_only_the_rows_of_the_title_change() {
    let start = plane_words();
    let mut planes = start.clone();
    let mut swaying = Swaying::default();
    for frame in 0..70 {
        swaying.step(&mut planes, STEPS, frame);
    }

    for (index, (before, after)) in start.iter().zip(&planes).enumerate() {
        let row = 2 * index % PLANE_BYTES / ROW_BYTES;
        assert!(before == after || (20..110).contains(&row), "riga {row}");
    }
}

#[test]
fn given_the_screen_gone_when_forgetting_its_tables_then_no_memory_is_left_behind() {
    let (mut shades, (_, mut layout)) = (Shades::default(), build(0x1_0000));
    assert!(shades.letters.iter().all(|letter| letter.capacity() > 0));

    shades.forget();
    layout.forget();

    assert!(shades.letters.iter().all(|letter| letter.capacity() == 0));
    assert_eq!(shades.start.capacity() + layout.palette.capacity(), 0);
    let slots = layout
        .letters
        .iter()
        .chain(&layout.start)
        .chain(&layout.sea);
    assert!(slots.into_iter().all(|slots| slots.capacity() == 0));
}
