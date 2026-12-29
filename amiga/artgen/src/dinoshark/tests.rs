use super::*;
use crate::lint::{bare, lone};

/// I disegni generati da `make art`.
const DRAWINGS: &str = include_str!("../../../beach/src/art/drawings.rs");

/// Le righe della posa `name` in [`DRAWINGS`].
fn drawing(name: &str) -> Vec<&'static str> {
    let start = format!("pub const DINOSHARK_{name}:");
    DRAWINGS
        .lines()
        .skip_while(|line| !line.starts_with(&start))
        .skip(1)
        .take_while(|line| !line.starts_with("];"))
        .map(|line| line.trim().trim_matches(|c| c == '"' || c == ','))
        .collect()
}

#[test]
fn given_every_pose_when_reading_it_then_it_has_the_size_of_the_sheet() {
    for name in POSES {
        let rows = drawing(name);
        assert_eq!(rows.len(), SHEET.height, "{name}");
        assert!(rows.iter().all(|row| row.len() == SHEET.width), "{name}");
    }
}

#[test]
fn given_every_pose_when_checking_it_then_the_outline_is_closed_all_round() {
    for name in POSES {
        assert_eq!(bare(&drawing(name), b'1'), Vec::new(), "{name}");
    }
}

#[test]
fn given_every_pose_when_checking_it_then_only_the_eye_lights_and_the_nostril_are_lone() {
    for name in POSES {
        let rows = drawing(name);
        let mut symbols: Vec<u8> = lone(&rows)
            .into_iter()
            .map(|(x, y)| rows[y].as_bytes()[x])
            .collect();
        symbols.sort_unstable();
        assert_eq!(symbols, *b"334", "{name}");
    }
}

#[test]
fn given_every_pose_when_checking_it_then_the_feet_are_on_the_last_row() {
    for name in POSES {
        let last = drawing(name)[SHEET.height - 1];
        assert!(last.bytes().any(|c| c != b'.'), "{name}");
    }
}
