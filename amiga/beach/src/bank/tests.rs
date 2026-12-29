use super::*;

/// Ogni quadro della serie: dove comincia, quante righe ha e i suoi due pezzi.
fn entries() -> Vec<(usize, usize, [&'static [u16]; PIECES])> {
    let mut all = Vec::new();
    for pose in Pose::ALL {
        for facing_right in [true, false] {
            all.push((
                dinoshark(pose, facing_right),
                ROWS,
                Gallery.dinoshark(pose, facing_right),
            ));
        }
    }
    for pair in 0..CRITTER_PAIRS {
        for creature in Creature::ALL {
            for demonic in [false, true] {
                for frame in 0..creature.frames() {
                    for facing_right in [true, false] {
                        all.push((
                            critter(pair, creature, demonic, frame, facing_right),
                            creature.size().1,
                            Gallery.creature(creature, demonic, frame, facing_right),
                        ));
                    }
                }
            }
        }
    }
    all
}

#[test]
fn given_the_bank_when_laying_it_out_then_every_frame_has_its_own_aligned_place() {
    let mut entries = entries();
    entries.sort_by_key(|entry| entry.0);
    let mut end = 0;
    for (at, rows, _) in &entries {
        // Gli sprite si leggono a 64 bit: ogni pezzo comincia a un multiplo di 8 byte.
        assert_eq!(at % 4, 0);
        assert!(*at >= end, "{at} prima di {end}");
        end = at + entry(*rows);
    }
    assert_eq!(end, BLANK);
    // Meno di 220 KB di Chip.
    const { assert!(2 * WORDS < 220 * 1024) };
}

#[test]
fn given_a_filled_bank_when_reading_a_frame_then_it_is_switched_off_with_its_drawing_after() {
    let mut words = vec![0xFFFF; WORDS];
    fill(&mut words);
    for (at, rows, pieces) in entries() {
        let mut start = at;
        for piece in pieces {
            let length = sprite::words(rows);
            let block = &words[start..start + length];
            assert_eq!(block[..8], [0; 8]);
            assert_eq!(&block[8..8 + piece.len()], piece);
            assert_eq!(block[8 + piece.len()..], [0; 8]);
            start += length;
        }
    }
    assert!(words[BLANK..].iter().all(|word| *word == 0));
}

#[test]
fn given_two_pairs_when_finding_the_same_frame_then_each_has_its_own_copy() {
    let first = critter(0, Creature::Frog, true, 2, false);
    let second = critter(1, Creature::Frog, true, 2, false);
    assert_eq!(second - first, PAIR_WORDS);
    // I quadri ricominciano dopo l'ultimo.
    assert_eq!(
        critter(2, Creature::Eagle, false, 5, true),
        critter(2, Creature::Eagle, false, 1, true)
    );
}

#[test]
fn given_a_frame_when_moving_it_then_only_its_control_words_change() {
    let mut words = vec![0; WORDS];
    fill(&mut words);
    let before = words.clone();
    let at = critter(1, Creature::Opossum, false, 3, true);
    move_to(&mut words, at, 28, (10, 20), true);
    let changed: Vec<usize> = (0..WORDS).filter(|&i| words[i] != before[i]).collect();
    assert_eq!(changed, [at, at + 4]);
}
