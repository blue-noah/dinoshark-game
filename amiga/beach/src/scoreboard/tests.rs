use dinoshark_core::Level;

use super::*;
use crate::LEVEL;
use crate::ink::tests::colour_at;

fn tally(foods: &[(Food, u32)], critters: &[(Species, u32)]) -> Tally {
    let row = |entries: Vec<String>| entries.join(" ");
    Tally::from_text(&format!(
        "foods {}\ncritters {}\n",
        row(foods
            .iter()
            .map(|(food, n)| format!("{}:{n}", food.name()))
            .collect()),
        row(critters
            .iter()
            .map(|(one, n)| format!("{}:{n}", one.name()))
            .collect()),
    ))
}

/// I primi `foods` cibi e le prime `critters` specie, `count` volte ognuno.
fn day(foods: usize, critters: usize, count: u32) -> Tally {
    let foods: Vec<_> = Food::ALL
        .into_iter()
        .take(foods)
        .map(|one| (one, count))
        .collect();
    let critters: Vec<_> = Species::ALL
        .into_iter()
        .take(critters)
        .map(|one| (one, count))
        .collect();
    tally(&foods, &critters)
}

fn painted(board: &Board) -> Vec<u8> {
    // Come dopo un riepilogo di ieri: i bitplane sono sporchi.
    let mut planes = vec![0xA5; geometry().bytes()];
    for piece in 0..PIECES {
        board.paint(&mut planes, piece);
    }
    planes
}

/// Guarda tutto il riepilogo: i quadri che dura e quello che si è disegnato. Il fuoco è premuto nei
/// quadri per cui `fire` dice di sì.
fn watch(board: &Board, fire: impl Fn(u32) -> bool) -> (u32, Vec<(u32, Task)>) {
    let mut evening = Evening::default();
    let mut tasks = Vec::new();
    for frame in 1..5000 {
        let task = evening.step(board, fire(frame));
        if task != Task::Nothing {
            tasks.push((frame, task));
        }
        if evening.done() {
            return (frame, tasks);
        }
    }
    panic!("il riepilogo non finisce mai");
}

#[test]
fn given_any_day_when_laying_it_out_then_everything_is_on_the_panel_and_nothing_overlaps() {
    for foods in 0..=Food::ALL.len() {
        for critters in 0..=Species::ALL.len() {
            let board = Board::new(&Tally::default(), &day(foods, critters, 1));

            assert_eq!(board.entries.len(), foods.min(18) + critters.min(SLOTS));
            assert!(board.day_top >= SUN_ROWS);
            assert!(board.total_top + TOTAL_ROWS <= SCREEN_HEIGHT);
            let size = |entry: &Entry| match entry.item {
                Item::Food(_) => FOOD_CELL,
                Item::Critter(_) => CRITTER_CELL,
            };
            for (index, one) in board.entries.iter().enumerate() {
                let (width, height) = size(one);
                assert!(one.x >= PANEL_LEFT + FRAME);
                assert!(one.x + width <= SCREEN_WIDTH - PANEL_LEFT - FRAME);
                assert!(one.y >= board.day_top + FRAME);
                assert!(one.y + height <= board.total_top - GAP - FRAME);
                for other in &board.entries[..index] {
                    let (other_width, other_height) = size(other);
                    let apart = other.x + other_width <= one.x
                        || one.x + width <= other.x
                        || other.y + other_height <= one.y;
                    assert!(apart, "{one:?} {other:?}");
                }
            }
        }
    }
}

#[test]
fn given_the_level_when_eating_everything_then_the_board_has_room_for_all_of_it() {
    let level = Level::from_ascii(LEVEL).unwrap();
    let mut foods: Vec<Food> = level.foods().iter().map(|(_, food)| *food).collect();
    foods.sort_by_key(|food| food.index());
    foods.dedup();
    let mut species: Vec<Species> = level.critters().iter().map(|(_, one)| *one).collect();
    species.sort_by_key(|one| one.index());
    species.dedup();

    assert!(foods.len() <= FOODS_IN_ROW * FOOD_ROWS);
    assert!(species.len() <= SLOTS);
}

#[test]
fn given_an_empty_day_when_laying_it_out_then_the_dinoshark_sits_in_the_middle() {
    let board = Board::new(&Tally::default(), &Tally::default());

    let (x, y) = board.guest(48, 32).unwrap();

    assert_eq!(x, 136);
    assert!(y > board.day_top && y + 32 < board.total_top - GAP);
    let full = Board::new(&Tally::default(), &day(1, 0, 1));
    assert_eq!(full.guest(48, 32), None);
}

#[test]
fn given_dirty_planes_when_painting_then_the_panels_are_whole_and_around_them_there_is_the_sky() {
    let board = Board::new(&day(3, 1, 40), &day(4, 2, 1));
    let planes = painted(&board);
    let at = |x, y| colour_at(&planes, geometry(), x, y);

    for y in 0..SCREEN_HEIGHT {
        assert_eq!((at(0, y), at(319, y)), (0, 0), "{y}");
    }
    assert_eq!(at(PANEL_LEFT, board.day_top + 40), 1);
    assert_eq!(at(311, board.day_top + 40), 1);
    assert_eq!(at(100, board.day_top + 20), 15);
    assert_eq!(at(140, board.total_top + 24), TOTAL_COLOUR);
    // L'angolo del cartello è tondo.
    assert_eq!(at(PANEL_LEFT, board.total_top), 0);
}

#[test]
fn given_a_board_when_showing_and_counting_then_only_the_panels_change() {
    let board = Board::new(&day(3, 1, 9000), &day(18, 3, 99));
    let before = painted(&board);
    let mut planes = before.clone();
    for index in 0..board.entries.len() {
        board.show(&mut planes, crate::pantry::samples::pantry(), index);
    }
    board.total(&mut planes, Total::Foods, u32::MAX);
    board.total(&mut planes, Total::Critters, u32::MAX);

    assert_ne!(planes, before);
    for y in 0..SCREEN_HEIGHT {
        for x in 0..SCREEN_WIDTH {
            let inside = (PANEL_LEFT + FRAME..SCREEN_WIDTH - PANEL_LEFT - FRAME).contains(&x)
                && ((board.day_top + FRAME..board.total_top - GAP - FRAME).contains(&y)
                    || (board.total_top + FRAME..board.total_top + TOTAL_ROWS - FRAME)
                        .contains(&y));
            if !inside {
                let same = |planes: &[u8]| colour_at(planes, geometry(), x, y);
                assert_eq!(same(&planes), same(&before), "({x}, {y})");
            }
        }
    }
}

#[test]
fn given_a_total_that_grows_when_writing_it_then_nothing_is_left_of_the_old_one() {
    let board = Board::new(&Tally::default(), &Tally::default());
    let clean = painted(&board);
    for (old, new) in [(8, 11), (99, 100), (1888, 9111)] {
        let mut once = clean.clone();
        board.total(&mut once, Total::Critters, new);
        let mut twice = clean.clone();
        board.total(&mut twice, Total::Critters, old);
        board.total(&mut twice, Total::Critters, new);

        assert_eq!(once, twice, "{old} {new}");
    }
}

#[test]
fn given_a_day_when_nobody_presses_then_the_pieces_come_one_by_one_and_the_counts_add_up() {
    let board = Board::new(&day(2, 1, 10), &day(2, 1, 3));

    let (frames, tasks) = watch(&board, |_| false);

    let items: Vec<_> = tasks
        .iter()
        .filter(|(_, task)| matches!(task, Task::Item(_)))
        .collect();
    assert_eq!(items.len(), 3);
    assert_eq!(items[0], &(FIRST_ITEM, Task::Item(0)));
    assert_eq!(items[1], &(FIRST_ITEM + ITEM_PACE, Task::Item(1)));
    let last = |which| {
        let values = tasks.iter().filter_map(|(_, task)| match task {
            Task::Total(one, value) if *one == which => Some(*value),
            _ => None,
        });
        let values: Vec<u32> = values.collect();
        assert!(values.is_sorted());
        values.last().copied()
    };
    assert_eq!(last(Total::Foods), Some(26));
    assert_eq!(last(Total::Critters), Some(13));
    assert!(frames > HOLD);
}

#[test]
fn given_a_press_when_watching_then_it_shows_everything_and_a_later_one_goes_on() {
    let board = Board::new(&Tally::default(), &day(14, 3, 1));
    let first = FIRST_ITEM + 5;

    let (frames, tasks) = watch(&board, |frame| frame == first || frame == first + 80);

    assert_eq!(tasks.len(), 14 + 3 + 2);
    assert!(tasks.last().unwrap().0 < first + 25);
    assert_eq!(frames, first + 80);
}

#[test]
fn given_early_held_or_hasty_presses_when_watching_then_they_do_not_count() {
    let board = Board::new(&Tally::default(), &day(3, 1, 1));
    let (alone, _) = watch(&board, |_| false);

    // Tenuto premuto da prima, o premuto prima della prima figura.
    assert_eq!(watch(&board, |_| true).0, alone);
    assert_eq!(watch(&board, |frame| frame == FIRST_ITEM - 1).0, alone);
    // Due pressioni di fila: la seconda non salta il riepilogo.
    let first = FIRST_ITEM + 2;
    let (hasty, _) = watch(&board, |frame| frame == first || frame == first + 10);
    assert!(hasty > first + HOLD);
}

#[test]
fn given_an_empty_day_when_watching_then_there_is_nothing_to_draw_and_it_still_ends() {
    let board = Board::new(&day(3, 1, 1), &Tally::default());

    let (frames, tasks) = watch(&board, |_| false);

    assert_eq!(tasks, []);
    assert_eq!(frames, 1 + HOLD);
}

#[test]
fn given_a_new_piece_when_it_appears_then_it_hops_and_settles() {
    let board = Board::new(&Tally::default(), &day(0, 2, 1));
    let mut evening = Evening::default();
    let mut hops = Vec::new();
    for _ in 0..FIRST_ITEM + 13 {
        evening.step(&board, false);
        hops.extend(evening.hop(0));
        assert_eq!(evening.hop(1), None);
    }

    assert!(hops.iter().any(|hop| *hop < 0));
    assert_eq!(hops.last(), Some(&0));
    evening.step(&board, false);
    assert_eq!((evening.hop(0), evening.hop(1)), (Some(0), Some(HOP[0])));
}

#[test]
fn given_the_evening_when_it_appears_then_only_its_first_frame_is_the_first() {
    let board = Board::new(&Tally::default(), &Tally::default());
    let mut evening = Evening::default();
    for first in [true, false, false] {
        evening.step(&board, false);
        assert_eq!(evening.first(), first);
    }
}

#[test]
fn given_the_drawings_when_reading_them_then_they_use_the_scenery_colours_and_are_even() {
    let digits = DIGITS.iter().map(|rows| &rows[..]);
    let others = [&SUN[..], &HEART, &BASKET, &STAR, &DAY_PANEL, &TOTAL_PANEL];
    for rows in digits.chain(others) {
        for row in rows {
            assert_eq!(row.len(), rows[0].len(), "{row}");
            assert!(
                row.bytes()
                    .all(|point| point == b'.' || point.is_ascii_hexdigit())
            );
        }
    }
    // Le fasce che si ripetono sono tutte uguali.
    for panel in [&DAY_PANEL, &TOTAL_PANEL] {
        for row in &panel[..] {
            let middle = &row.as_bytes()[8..16];
            assert!(middle.iter().all(|point| *point == middle[0]), "{row}");
        }
        assert!(panel[8..16].iter().all(|row| *row == panel[8]));
    }
}
