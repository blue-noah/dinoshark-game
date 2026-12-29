use dinoshark_core::{Level, Tile};

use super::*;
use crate::planes::paint_level;

/// Il colore del punto `(x, y)` dei bitplane, con `x` dal bordo sinistro del livello.
fn colour_at(planes: &[u8], geometry: Geometry, x: usize, y: usize) -> u8 {
    let bit = x + BLOCK.unsigned_abs() as usize;
    let byte = y * geometry.row_bytes + bit / 8;
    (0..PLANES).fold(0, |colour, plane| {
        let value = planes[plane * geometry.plane_bytes() + byte] >> (7 - bit % 8) & 1;
        colour | value << plane
    })
}

/// La casella `(1, 1)` dei bitplane di un livello di due righe è il disegno `rows`.
fn assert_cell(planes: &[u8], geometry: Geometry, rows: &[&str; ROWS]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, point) in row.bytes().enumerate() {
            let drawn = colour_at(planes, geometry, ROWS + x, geometry.lines - 2 * ROWS + y);
            assert_eq!(drawn, symbol(point), "({x}, {y})");
        }
    }
}

#[test]
fn given_every_food_when_reading_its_frames_then_they_fill_a_tile_and_move() {
    for frames in FOODS {
        for frame in frames {
            for row in frame {
                assert_eq!(row.len(), ROWS);
                assert!(
                    row.bytes()
                        .all(|c| c == b'.' || (1..=15).contains(&symbol(c)))
                );
            }
        }
        // Qualche quadro dura il doppio, ma il movimento si vede.
        let mut different = frames.to_vec();
        different.sort_unstable();
        different.dedup();
        assert!(different.len() >= 4, "{}", different.len());
    }
}

#[test]
fn given_a_level_when_serving_and_clearing_a_food_then_only_its_tile_changes() {
    let level = Level::from_ascii("S*.\n###").unwrap();
    let geometry = Geometry::new(level.width(), level.height());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level);
    let food = level.foods()[0].1;
    let place = Food::ALL.iter().position(|other| *other == food).unwrap();
    // Appena dipinto il livello, il cibo è da fermo.
    assert_cell(&planes, geometry, FOODS[place][0]);

    for (index, other) in Food::ALL.into_iter().enumerate() {
        serve(&mut planes, geometry, (1, 1), other, 3);
        assert_cell(&planes, geometry, FOODS[index][3]);
    }
    clear(&mut planes, geometry, (1, 1));

    let mut empty = vec![0; geometry.bytes()];
    let bare = Level::from_ascii("S..\n###").unwrap();
    paint_level(&mut empty, geometry, &bare);
    assert_eq!(planes, empty);
}

#[test]
fn given_a_tile_off_the_planes_when_serving_then_nothing_is_written() {
    let geometry = Geometry::new(2, 8);
    let mut planes = vec![0; geometry.bytes()];
    for tile in [(-3, 0), (60, 0), (0, 16), (0, -1)] {
        serve(&mut planes, geometry, tile, Food::Orange, 0);
    }
    assert!(planes.iter().all(|byte| *byte == 0));
}

#[test]
fn given_the_foods_when_taking_turns_then_each_goes_through_all_its_frames_in_order() {
    for index in 0..13 {
        let shown: Vec<usize> = (0..PACE * 8).filter_map(|time| turn(index, time)).collect();
        assert_eq!(shown.len(), FRAMES);
        for pair in shown.windows(2) {
            assert_eq!(pair[1], (pair[0] + 1) % FRAMES);
        }
    }
    // Due cibi vicini non si muovono insieme.
    assert_ne!(turn(0, 0), turn(1, 0));
}

#[test]
fn given_every_level_when_looking_around_its_foods_then_their_tiles_are_all_theirs() {
    // Un cibo riscrive tutta la sua casella: il letto, più largo della sua, non ci deve entrare.
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    for file in std::fs::read_dir(folder).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        let level = Level::from_ascii(&text).unwrap();
        for (tile, _) in level.foods() {
            assert_eq!(level.tile(tile.x, tile.y), Tile::Empty);
            for side in [-1, 1] {
                assert_ne!(level.tile(tile.x + side, tile.y), Tile::Bed);
            }
        }
    }
}
