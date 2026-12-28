use super::*;
use crate::art::{SCENERY_COLORS, food_stamp, tile_stamp};
use dinoshark_core::Food;

/// Il colore del punto `(x, y)` dei bitplane, con `x` dal bordo sinistro del livello.
fn colour_at(planes: &[u8], geometry: Geometry, x: i32, y: usize) -> u8 {
    let bit = usize::try_from(x + crate::view::BLOCK).unwrap();
    let byte = y * geometry.row_bytes + bit / 8;
    (0..PLANES).fold(0, |colour, plane| {
        let value = planes[plane * geometry.plane_bytes() + byte] >> (7 - bit % 8) & 1;
        colour | value << plane
    })
}

/// Il colore del punto `(x, y)` di un disegno, girato se serve.
fn stamp_colour(stamp: Stamp, x: usize, y: usize) -> u8 {
    let row = stamp.rows[y].as_bytes();
    let column = if stamp.mirrored { row.len() - 1 - x } else { x };
    symbol(row[column])
}

#[test]
fn given_a_level_when_measuring_its_planes_then_they_hold_the_level_and_a_block_more() {
    let geometry = Geometry::new(72);

    // Il margine di 64 punti, 72 caselle da 24 punti (27 blocchi da 64) e un blocco in più.
    assert_eq!(geometry.row_bytes, 232);
    assert_eq!(geometry.plane_bytes(), 232 * 256);
    assert_eq!(geometry.bytes(), 232 * 256 * 4);
    // Almeno quanto lo schermo, 14 caselle, e sempre a blocchi interi di 8 byte.
    assert_eq!(Geometry::new(-3).row_bytes, 64);
    assert_eq!(Geometry::new(16).row_bytes, 64);
    assert_eq!(Geometry::new(17).row_bytes, 72);
    assert_eq!(SCENERY_COLORS.len() + 1, 1 << PLANES);
}

#[test]
fn given_a_level_when_painting_it_then_its_tiles_and_foods_sit_at_the_bottom_of_the_screen() {
    let level = Level::from_ascii("S.*.\n#==#").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];

    paint_level(&mut planes, geometry, &level);

    // Ogni casella del fondo occupa le ultime 24 righe dello schermo, punto per punto: le pari e
    // le dispari, che cominciano a metà di una parola.
    for x in 0..4 {
        let stamp = tile_stamp(&level, x, 0).unwrap();
        // La terra comincia con le righe dei ciuffi, sopra la casella.
        let above = usize::try_from(-stamp.top).unwrap();
        for (row, line) in (232..256).enumerate() {
            for column in 0..24 {
                let expected = stamp_colour(stamp, column, row + above);
                let at = 24 * x + i32::try_from(column).unwrap();
                assert_eq!(
                    colour_at(&planes, geometry, at, line),
                    expected,
                    "({at}, {line})"
                );
            }
        }
    }
    // Il cibo in (2, 1) è centrato nella sua casella, tre punti dentro.
    let food = food_stamp(Food::ALL[0]);
    for row in 0..18 {
        for column in 0..18 {
            let at = 48 + 3 + i32::try_from(column).unwrap();
            let expected = stamp_colour(food, column, row);
            assert_eq!(colour_at(&planes, geometry, at, 208 + 3 + row), expected);
        }
    }
    // Il cielo e la parola vuota a sinistra restano colore 0.
    assert_eq!(colour_at(&planes, geometry, 0, 100), 0);
    assert!((-64..0).all(|x| colour_at(&planes, geometry, x, 250) == 0));
}

/// Un disegno di prova, con le sue parole per le caselle pari e dispari, che vive per tutto il test.
fn stamp<const WORDS: usize>(rows: &'static [&'static str; 1], left: i32, mirrored: bool) -> Stamp {
    let shift = |tile: i32| usize::try_from((16 + tile + left).rem_euclid(16)).unwrap();
    let words: &'static [[[PlanarWord; WORDS]; 1]; 2] = Box::leak(Box::new([
        planar(rows, shift(0), mirrored),
        planar(rows, shift(TILE), mirrored),
    ]));
    Stamp {
        rows,
        left,
        top: 0,
        mirrored,
        words: [words[0].as_flattened(), words[1].as_flattened()],
        width: WORDS,
    }
}

#[test]
fn given_a_drawing_when_making_its_words_then_mask_and_planes_follow_the_points() {
    // Il colore 5 (0101) al primo punto, il 15 al terzo, spostati di 14 punti: a cavallo di due parole.
    let words: [[PlanarWord; 2]; 1] = planar(&["5.f"], 14, false);
    assert_eq!(words[0][0], [0x0002, 0x0002, 0, 0x0002, 0]);
    assert_eq!(words[0][1], [0x8000; 5]);
    // Girato, il 15 passa davanti.
    let mirrored: [[PlanarWord; 1]; 1] = planar(&["5.f"], 0, true);
    assert_eq!(mirrored[0][0], [0xA000, 0xA000, 0x8000, 0xA000, 0x8000]);
    // I punti oltre le parole chieste si perdono.
    let short: [[PlanarWord; 1]; 1] = planar(&["5.f"], 15, false);
    assert_eq!(short[0][0], [0x0001, 0x0001, 0, 0x0001, 0]);
}

#[test]
fn given_a_drawing_across_words_when_painting_it_then_clear_points_keep_what_was_there() {
    let geometry = Geometry::new(4);
    // La riga 9 del livello comincia alla riga 16 dello schermo.
    let mut planes = vec![0; geometry.bytes()];
    // Otto punti nel colore 15 dal punto 10 della casella 0: a cavallo di due parole.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        9,
        stamp::<2>(&["ffffffff"], 10, false),
    );

    assert!((10..18).all(|x| colour_at(&planes, geometry, x, 16) == 15));
    assert_eq!(colour_at(&planes, geometry, 9, 16), 0);
    assert_eq!(colour_at(&planes, geometry, 18, 16), 0);

    // Un disegno girato con buchi trasparenti: dove è trasparente resta il 15.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        9,
        stamp::<2>(&["1.2....."], 10, true),
    );
    assert_eq!(colour_at(&planes, geometry, 17, 16), 1);
    assert_eq!(colour_at(&planes, geometry, 16, 16), 15);
    assert_eq!(colour_at(&planes, geometry, 15, 16), 2);

    // Nella casella dispari 1, che comincia al punto 24, a metà di una parola; e sette punti prima
    // della casella 3, che comincia al 72.
    paint_stamp(
        &mut planes,
        geometry,
        1,
        9,
        stamp::<2>(&["4...4"], 0, false),
    );
    assert_eq!(colour_at(&planes, geometry, 24, 16), 4);
    assert_eq!(colour_at(&planes, geometry, 28, 16), 4);
    paint_stamp(&mut planes, geometry, 3, 9, stamp::<2>(&["3"], -7, false));
    assert_eq!(colour_at(&planes, geometry, 65, 16), 3);
}

#[test]
fn given_a_drawing_off_the_planes_when_painting_it_then_nothing_outside_is_written() {
    let geometry = Geometry::new(2);
    let mut planes = vec![0; geometry.bytes()];
    let point = stamp::<1>(&["1111"], 0, false);

    paint_stamp(&mut planes, geometry, -3, 0, point);
    paint_stamp(&mut planes, geometry, 0, 16, point);
    paint_stamp(&mut planes, geometry, 0, -1, point);
    paint_stamp(&mut planes, geometry, 30, 0, point);
    paint_stamp(&mut planes, geometry, 0, 0, stamp::<1>(&["...."], 0, false));

    assert!(planes.iter().all(|byte| *byte == 0));
}

#[test]
fn given_a_painted_food_when_erasing_it_then_only_its_points_are_sky_again() {
    let level = Level::from_ascii("S*\n##").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level);
    let food = food_stamp(level.foods()[0].1);
    assert!((0..24).any(|x| colour_at(&planes, geometry, 24 + x, 208 + 10) != 0));
    // Un punto della stessa casella dopo il cibo, nella stessa parola dei bitplane.
    paint_stamp(&mut planes, geometry, 1, 1, stamp::<2>(&["7"], 20, false));

    let before: Vec<Vec<u8>> = (0..24)
        .map(|y| {
            (0..24)
                .map(|x| colour_at(&planes, geometry, 24 + x, 208 + y))
                .collect()
        })
        .collect();

    erase_stamp(&mut planes, geometry, 1, 1, food);

    // Dove c'era il cibo torna il cielo; il resto, come i ciuffi della terra sotto, resta.
    for y in 0..24i32 {
        for x in 0..24i32 {
            let (fx, fy) = (x - food.left, y - food.top);
            let covered = (0..18).contains(&fx)
                && (0..18).contains(&fy)
                && stamp_colour(food, fx.unsigned_abs() as usize, fy.unsigned_abs() as usize) != 0;
            let wanted = if covered {
                0
            } else {
                before[y.unsigned_abs() as usize][x.unsigned_abs() as usize]
            };
            let line = 208 + usize::try_from(y).unwrap();
            assert_eq!(
                colour_at(&planes, geometry, 24 + x, line),
                wanted,
                "({x}, {y})"
            );
        }
    }
    assert_eq!(colour_at(&planes, geometry, 44, 208), 7);
    assert!((4..12).all(|x| colour_at(&planes, geometry, x, 248) != 0));
}
