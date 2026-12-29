use dinoshark_core::Level;

use super::*;

/// La serie della spiaggia, con le specie ripetute come nei livelli.
fn bank() -> Bank {
    Bank::new([Species::Imp, Species::Crab, Species::Imp, Species::Snail])
}

/// Ogni quadro della serie: dove comincia, quante righe ha e i suoi due pezzi.
fn entries(bank: &Bank) -> Vec<(usize, usize, [&'static [u16]; PIECES])> {
    let mut all = Vec::new();
    for facing_right in [true, false] {
        for pose in Pose::ALL {
            all.push((
                dinoshark(pose, facing_right),
                ROWS,
                Gallery.dinoshark(pose, facing_right),
            ));
        }
        for species in [Species::Imp, Species::Crab, Species::Snail] {
            for demonic in [false, true] {
                let kind = Kind { species, demonic };
                for frame in 0..CRITTER_FRAMES {
                    all.push((
                        bank.critter(kind, frame, facing_right),
                        CRITTER_ROWS,
                        Gallery.critter(kind, frame, facing_right),
                    ));
                }
            }
        }
    }
    all
}

#[test]
fn given_the_bank_when_laying_it_out_then_every_frame_has_its_own_aligned_place() {
    let bank = bank();
    let mut entries = entries(&bank);
    entries.sort_by_key(|entry| entry.0);
    let mut end = BLANK_WORDS;
    for (at, rows, _) in &entries {
        // Gli sprite si leggono a 64 bit: ogni pezzo comincia a un multiplo di 8 byte.
        assert_eq!(at % 4, 0);
        assert_eq!(*at, end);
        end = at + entry(*rows);
    }
    assert_eq!(end, bank.words());
}

#[test]
fn given_every_level_when_sizing_its_bank_then_it_stays_under_160_kilobytes() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    let mut levels = 0;
    for file in std::fs::read_dir(folder).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let level = Level::from_ascii(&text).unwrap();
        let bank = Bank::new(level.critters().iter().map(|(_, species)| *species));
        assert!(2 * bank.words() < 160 * 1024);
        levels += 1;
    }
    assert_eq!(levels, 15);
}

#[test]
fn given_a_filled_bank_when_reading_a_frame_then_it_is_switched_off_with_its_drawing_after() {
    let bank = bank();
    let mut words = vec![0xFFFF; bank.words()];
    bank.fill(&mut words);
    for (at, rows, pieces) in entries(&bank) {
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
    assert!(words[BLANK..BLANK_WORDS].iter().all(|word| *word == 0));
}

#[test]
fn given_a_species_outside_the_level_when_finding_it_then_the_sprite_is_blank() {
    let penguin = Kind {
        species: Species::Penguin,
        demonic: true,
    };
    assert_eq!(bank().critter(penguin, 3, true), BLANK);
}

#[test]
fn given_a_frame_after_the_last_when_finding_it_then_they_start_again() {
    let bank = bank();
    let crab = Kind {
        species: Species::Crab,
        demonic: true,
    };
    assert_eq!(
        bank.critter(crab, CRITTER_FRAMES + 2, false),
        bank.critter(crab, 2, false)
    );
}

#[test]
fn given_a_frame_when_moving_it_then_only_its_control_words_change() {
    let bank = bank();
    let mut words = vec![0; bank.words()];
    bank.fill(&mut words);
    let before = words.clone();
    let snail = Kind {
        species: Species::Snail,
        demonic: false,
    };
    let at = bank.critter(snail, 3, true);
    move_to(&mut words, at, CRITTER_ROWS, (10, 20), true);
    let changed: Vec<usize> = (0..words.len())
        .filter(|&i| words[i] != before[i])
        .collect();
    assert_eq!(changed, [at, at + 4]);
}
