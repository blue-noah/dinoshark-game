use dinoshark_core::Level;

use super::*;
use crate::art;

/// La serie della spiaggia, con le specie ripetute come nei livelli.
fn bank() -> Bank {
    Bank::new([Species::Imp, Species::Crab, Species::Imp, Species::Snail]).with_effects()
}

/// Riempie `words` come fa il gioco: prima il programma, poi ogni specie letta dal disco.
fn fill(bank: &Bank, words: &mut [u16]) {
    words[..BLANK_WORDS].fill(0);
    words[bank.effects_at()..].fill(0);
    for part in 0..FIXED_PARTS {
        bank.fill_part(words, part);
    }
    for (index, species) in bank.species().iter().enumerate() {
        words[Bank::raw(index)].copy_from_slice(&gallery::critters(*species));
        for part in 0..SPECIES_PARTS {
            Bank::spread(words, index, part);
        }
    }
}

/// I due pezzi del disegno `art`, nel verso dato.
fn pieces<const ROWS: usize>(art: &[&str; ROWS], facing_right: bool) -> [Vec<u16>; PIECES] {
    [0, 2].map(|shift| {
        sprite::data(art, facing_right, shift)
            .as_flattened()
            .to_vec()
    })
}

/// Ogni quadro della serie: dove comincia, quante righe ha e i suoi due pezzi.
fn entries(bank: &Bank) -> Vec<(usize, usize, [Vec<u16>; PIECES])> {
    let mut all = Vec::new();
    for facing_right in [true, false] {
        for pose in Pose::ALL {
            all.push((
                dinoshark(pose, facing_right),
                ROWS,
                pieces(pose.drawing(), facing_right),
            ));
        }
        for species in [Species::Imp, Species::Crab, Species::Snail] {
            for demonic in [false, true] {
                let kind = Kind { species, demonic };
                for frame in 0..CRITTER_FRAMES {
                    all.push((
                        bank.critter(kind, frame, facing_right),
                        CRITTER_ROWS,
                        pieces(art::critter(species, demonic)[frame], facing_right),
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
    let entries = entries(&bank);
    let mut places: Vec<(usize, usize)> =
        entries.iter().map(|(at, rows, _)| (*at, *rows)).collect();
    places.extend(effects().map(|(one, frame)| (bank.effect(one, frame), one.rows())));
    places.sort_unstable();
    let mut end = BLANK_WORDS;
    for (at, rows) in &places {
        // Gli sprite si leggono a 64 bit: ogni pezzo comincia a un multiplo di 8 byte.
        assert_eq!(at % 4, 0);
        assert_eq!(*at, end);
        end = at + entry(*rows);
    }
    assert_eq!(end, bank.words());
}

#[test]
fn given_every_level_when_sizing_its_bank_then_it_stays_under_190_kilobytes() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    let mut levels = 0;
    for file in std::fs::read_dir(folder).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let level = Level::from_ascii(&text).unwrap();
        let bank = Bank::new(level.critters().iter().map(|(_, species)| *species)).with_effects();
        assert!(2 * bank.words() < 190 * 1024);
        levels += 1;
    }
    assert_eq!(levels, 15);
}

#[test]
fn given_a_filled_bank_when_reading_a_frame_then_it_is_switched_off_with_its_drawing_after() {
    let bank = bank();
    let mut words = vec![0xFFFF; bank.words()];
    fill(&bank, &mut words);
    for (at, rows, pieces) in entries(&bank) {
        let mut start = at;
        for piece in pieces {
            let length = sprite::words(rows);
            let block = &words[start..start + length];
            assert_eq!(block[..8], [0; 8]);
            assert_eq!(block[8..8 + piece.len()], piece);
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
    fill(&bank, &mut words);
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

#[test]
fn given_a_bank_without_effects_when_looking_for_one_then_the_sprite_is_blank() {
    let plain = Bank::new([Species::Crab]);
    assert_eq!(plain.effect(Effect::Bubble, 1), BLANK);
    let full = plain.clone().with_effects();
    assert_eq!(plain.words(), full.effect(Effect::Burst, 0));
    let mut words = vec![0xFFFF; full.words()];
    fill(&full, &mut words);
    let bubble = full.effect(Effect::Bubble, 1);
    assert!(
        words[bubble..bubble + effect_words(Effect::Bubble)]
            .iter()
            .any(|word| *word != 0)
    );
}

#[test]
fn given_a_critter_leaving_from_the_top_when_cropping_it_then_the_rest_stays_and_the_drawing_comes_back()
 {
    let mut words: Vec<u16> = (0..).take(sprite::words(CRITTER_ROWS)).collect();
    let before = words.clone();
    // Fin dove il chipset ci arriva non cambia niente.
    let (start, covered) = crop(&mut words, 0, CRITTER_ROWS, (40, -sprite::ABOVE), false);
    assert_eq!((start, covered), (0, None));
    words.clone_from(&before);

    let (start, covered) = crop(&mut words, 0, CRITTER_ROWS, (40, -sprite::ABOVE - 5), false);
    assert_eq!(start, 5 * sprite::ROW_WORDS);
    let rows = i32::try_from(CRITTER_ROWS).unwrap();
    let [first, second] = sprite::control(40, -sprite::ABOVE, rows - 5);
    assert_eq!((words[start], words[start + 4]), (first, second));
    // Dopo il controllo viene la riga numero 5 del disegno.
    let data = start + sprite::CONTROL_WORDS;
    assert_eq!(words[data..], before[data..]);
    uncover(&mut words, covered.unwrap());
    assert_eq!(words, before);
}
