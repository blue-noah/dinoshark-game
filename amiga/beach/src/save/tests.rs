use core::fmt::Write as _;

use dinoshark_core::{Food, Species};

use super::*;

const TEXT: &str = "dinoshark 1\nfoods strawberry:3 kiwi:1\ncritters crab:2\nsound off\n";

#[test]
fn given_a_tally_when_saving_it_then_it_reads_back() {
    let (tally, settings) = read(TEXT.as_bytes()).unwrap();

    assert_eq!(tally.food(Food::Strawberry), 3);
    assert_eq!(tally.critter(Species::Crab), 2);
    assert!(settings.muted);
    assert_eq!(text(&tally, settings), TEXT);
    let empty = (Tally::default(), Settings::default());
    assert_eq!(read(text(&empty.0, empty.1).as_bytes()), Some(empty));
}

#[test]
fn given_the_largest_counts_when_saving_them_then_the_file_fits_what_is_read() {
    let mut full = String::from("foods");
    for food in Food::ALL {
        write!(full, " {}:{}", food.name(), u32::MAX).unwrap();
    }
    full.push_str("\ncritters");
    for species in Species::ALL {
        write!(full, " {}:{}", species.name(), u32::MAX).unwrap();
    }

    assert!(text(&Tally::from_text(&full), Settings::default()).len() < MOST_BYTES);
}

#[test]
fn given_something_else_or_a_cut_file_when_reading_it_then_there_is_no_tally() {
    assert_eq!(read(b""), None);
    assert_eq!(read(b"\xFF\xFE"), None);
    assert_eq!(read(b"altro\nfoods kiwi:1\ncritters \n"), None);
    // Senza la riga del suono è intero: è un salvataggio di prima.
    let before = TEXT.len() - "sound off\n".len();
    for cut in (0..TEXT.len()).filter(|cut| *cut != before) {
        assert_eq!(read(&TEXT.as_bytes()[..cut]), None, "{cut}");
    }
}

#[test]
fn given_a_save_from_before_the_sound_setting_when_reading_it_then_the_sound_is_on() {
    let old = TEXT.replace("sound off\n", "");

    let (tally, settings) = read(old.as_bytes()).unwrap();

    assert_eq!(tally.food(Food::Strawberry), 3);
    assert!(!settings.muted);
}
