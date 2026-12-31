use dinoshark_core::{Level, Tile};

use super::*;
use crate::pantry::samples::pantry;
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
    paint_level(&mut planes, geometry, &level, pantry());
    let food = level.foods()[0].1;
    let place = Food::ALL.iter().position(|other| *other == food).unwrap();
    // Appena dipinto il livello, il cibo è da fermo.
    assert_cell(&planes, geometry, FOODS[place][0]);

    for (index, other) in Food::ALL.into_iter().enumerate() {
        serve(&mut planes, geometry, pantry(), (1, 1), (other, 3));
        assert_cell(&planes, geometry, FOODS[index][3]);
    }
    clear(&mut planes, geometry, (1, 1));

    let mut empty = vec![0; geometry.bytes()];
    let bare = Level::from_ascii("S..\n###").unwrap();
    paint_level(&mut empty, geometry, &bare, pantry());
    assert_eq!(planes, empty);
}

#[test]
fn given_a_tile_off_the_planes_when_serving_then_nothing_is_written() {
    let geometry = Geometry::new(2, 8);
    let mut planes = vec![0; geometry.bytes()];
    for tile in [(-3, 0), (60, 0), (0, 16), (0, -1)] {
        serve(&mut planes, geometry, pantry(), tile, (Food::Orange, 0));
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

/// I punti di un cibo che restano nella casella `(1, 1)`, nella metà sinistra e nella destra.
fn left_and_right(planes: &[u8], geometry: Geometry) -> [usize; 2] {
    let mut counts = [0; 2];
    for at in 0..ROWS * ROWS {
        let (x, y) = (at % ROWS, at / ROWS);
        let drawn = colour_at(planes, geometry, ROWS + x, geometry.lines - 2 * ROWS + y);
        counts[2 * x / ROWS] += usize::from(drawn != 0);
    }
    counts
}

#[test]
fn given_a_food_when_biting_it_then_it_shrinks_from_the_side_of_the_dinoshark() {
    let level = Level::from_ascii("S*.\n###").unwrap();
    let geometry = Geometry::new(level.width(), level.height());
    for (from_left, near) in [(true, 0), (false, 1)] {
        for food in Food::ALL {
            let mut planes = vec![0; geometry.bytes()];
            paint_level(&mut planes, geometry, &level, pantry());
            serve(&mut planes, geometry, pantry(), (1, 1), (food, 0));
            let whole = left_and_right(&planes, geometry);
            let mut before = whole;
            for step in 0..BITES {
                bite(&mut planes, geometry, (1, 1), step, from_left);
                let now = left_and_right(&planes, geometry);
                assert!(now[0] + now[1] < before[0] + before[1], "{food:?} {step}");
                before = now;
            }
            // Alla fine dalla sua parte non resta quasi niente, dall'altra ancora un pezzo.
            assert!(before[near] * 8 < whole[near], "{food:?} {before:?}");
            assert!(before[1 - near] > 0, "{food:?}");
        }
    }
}

#[test]
fn given_a_few_meals_when_going_on_then_each_is_bitten_three_times_and_goes_one_change_per_frame() {
    let mut table = Table::default();
    assert_eq!(table.start(7, true), None);
    assert_eq!(table.start(8, false), None);
    let mut changes = Vec::new();
    for _ in 0..20 {
        changes.extend(table.step());
    }
    for (index, from_left) in [(7, true), (8, false)] {
        let mine: Vec<Change> = changes
            .iter()
            .copied()
            .filter(|change| match change {
                Change::Bite { index: other, .. } | Change::Gone(other) => *other == index,
            })
            .collect();
        let bites = (0..BITES).map(|bite| Change::Bite {
            index,
            bite,
            from_left,
        });
        assert_eq!(mine, bites.chain([Change::Gone(index)]).collect::<Vec<_>>());
    }
    assert_eq!(changes.len(), 8);
}

#[test]
fn given_too_many_meals_when_starting_one_more_then_the_oldest_goes_at_once() {
    let mut table = Table::default();
    for index in 0..4 {
        assert_eq!(table.start(index, true), None);
        table.step();
    }
    assert_eq!(table.start(4, true), Some(Change::Gone(0)));
}

#[test]
fn given_only_the_still_foods_when_asking_for_any_frame_then_it_is_the_first() {
    let (still, moving) = source();
    assert_eq!(4 * still.len(), STILL_BYTES);
    assert_eq!(4 * moving.len(), MOVING_BYTES);
    let fixed = Pantry::new(&still, &[]);
    for food in Food::ALL {
        assert_eq!(fixed.cell(food, 5), fixed.cell(food, 0));
        assert_eq!(pantry().cell(food, 0), fixed.cell(food, 0));
        assert_eq!(pantry().cell(food, FRAMES + 2), pantry().cell(food, 2));
    }
    // Senza niente di letto non si disegna e non ci si ferma.
    assert_eq!(Pantry::new(&[], &[]).cell(Food::Carrot, 0), None);
}
