use dinoshark_core::Species;

use super::*;
use crate::lint::{bare, lone};

/// La luminosità di un colore, come la vede l'occhio (Rec. 601).
fn luma(colour: Colour) -> u32 {
    let [_, red, green, blue] = colour.to_be_bytes().map(u32::from);
    299 * red + 587 * green + 114 * blue
}

#[test]
fn given_every_species_when_looking_for_its_drawings_then_it_is_drawn_calm_and_demonic() {
    let names: Vec<&str> = CRITTERS.iter().map(|critter| critter.name).collect();
    for species in Species::ALL.map(Species::name) {
        for name in [species.to_owned(), format!("{species}_demon")] {
            assert!(names.contains(&name.as_str()), "{name}");
        }
    }
    assert_eq!(names.len(), Species::ALL.len() * 2);
}

#[test]
fn given_every_critter_when_reading_it_then_it_is_a_tile_in_three_colours_standing_on_the_floor() {
    for critter in CRITTERS {
        for row in critter.rows {
            assert_eq!(row.len(), SIZE, "{}", critter.name);
            assert!(
                row.bytes().all(|c| b".123".contains(&c)),
                "{}: {row}",
                critter.name
            );
        }
        for symbol in b"123" {
            assert!(
                critter
                    .rows
                    .iter()
                    .any(|row| row.as_bytes().contains(symbol)),
                "{}",
                critter.name
            );
        }
        assert!(
            critter.rows[SIZE - 1].bytes().any(|c| c != b'.'),
            "{}",
            critter.name
        );
    }
}

#[test]
fn given_every_critter_when_comparing_its_colours_then_the_outline_is_the_darkest() {
    for critter in CRITTERS {
        let [outline, body, detail] = critter.colours.map(luma);
        assert!(outline < body && outline < detail, "{}", critter.name);
    }
}

#[test]
fn given_every_critter_when_linting_then_only_details_stand_alone() {
    for critter in CRITTERS {
        for (x, y) in lone(&critter.rows) {
            assert_eq!(
                critter.rows[y].as_bytes()[x],
                b'3',
                "{} ({x}, {y})",
                critter.name
            );
        }
    }
}

#[test]
fn given_every_critter_when_linting_then_the_outline_closes_it_but_where_details_shine() {
    for critter in CRITTERS {
        for (x, y) in bare(&critter.rows, b'1') {
            assert!(critter.bare, "{} ({x}, {y})", critter.name);
            assert_eq!(
                critter.rows[y].as_bytes()[x],
                b'3',
                "{} ({x}, {y})",
                critter.name
            );
        }
    }
}

#[test]
fn given_a_demon_when_comparing_it_with_its_calm_self_then_it_looks_different() {
    for pair in CRITTERS.chunks(2) {
        assert_eq!(format!("{}_demon", pair[0].name), pair[1].name);
        assert_ne!(pair[0].rows, pair[1].rows, "{}", pair[0].name);
        assert_ne!(pair[0].colours, pair[1].colours, "{}", pair[0].name);
    }
}
