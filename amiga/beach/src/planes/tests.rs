use super::*;
use crate::art::{SCENERY_COLORS, food_stamp, tile_stamp};
use dinoshark_core::Food;

/// Il colore del punto `(x, y)` dei bitplane, con `x` dal bordo sinistro del livello.
fn colour_at(planes: &[u8], geometry: Geometry, x: i32, y: usize) -> u8 {
    let bit = usize::try_from(x + 16).unwrap();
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
fn given_a_level_when_measuring_its_planes_then_they_hold_the_level_and_a_word_more() {
    let geometry = Geometry::new(72);

    assert_eq!(geometry.row_bytes, 146);
    assert_eq!(geometry.plane_bytes(), 146 * 256);
    assert_eq!(geometry.bytes(), 146 * 256 * 6);
    assert_eq!(Geometry::new(-3).row_bytes, 42);
    assert_eq!(Geometry::new(20).row_bytes, 42);
    assert_eq!(SCENERY_COLORS.len() + 1, 1 << PLANES);
}

#[test]
fn given_a_level_when_painting_it_then_its_tiles_and_foods_sit_at_the_bottom_of_the_screen() {
    let level = Level::from_ascii("S.*.\n#==#").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];

    paint_level(&mut planes, geometry, &level);

    // Ogni casella del fondo occupa le ultime 16 righe dello schermo, punto per punto.
    for x in 0..4 {
        let stamp = tile_stamp(&level, x, 0).unwrap();
        for (row, line) in (240..256).enumerate() {
            for column in 0..16 {
                let expected = stamp_colour(stamp, column, row);
                let at = 16 * x + i32::try_from(column).unwrap();
                assert_eq!(
                    colour_at(&planes, geometry, at, line),
                    expected,
                    "({at}, {line})"
                );
            }
        }
    }
    // Il cibo in (2, 1) è centrato nella sua casella, due punti dentro.
    let food = food_stamp(Food::ALL[0]);
    for row in 0..11 {
        for column in 0..11 {
            let at = 32 + 2 + i32::try_from(column).unwrap();
            let expected = stamp_colour(food, column, row);
            assert_eq!(colour_at(&planes, geometry, at, 224 + 2 + row), expected);
        }
    }
    // Il cielo e la parola vuota a sinistra restano colore 0.
    assert_eq!(colour_at(&planes, geometry, 0, 100), 0);
    assert!((-16..0).all(|x| colour_at(&planes, geometry, x, 250) == 0));
}

/// Un disegno di prova, con le sue parole, che vive per tutto il test.
fn stamp<const WORDS: usize>(rows: &'static [&'static str; 1], left: i32, mirrored: bool) -> Stamp {
    let shift = usize::try_from(left.rem_euclid(16)).unwrap();
    let words: &'static [[PlanarWord; WORDS]; 1] =
        Box::leak(Box::new(planar(rows, shift, mirrored)));
    Stamp {
        rows,
        left,
        top: 0,
        mirrored,
        words: words.as_flattened(),
        width: WORDS,
    }
}

#[test]
fn given_a_drawing_when_making_its_words_then_mask_and_planes_follow_the_points() {
    // Il colore 5 (000101) al primo punto, il 63 al terzo, spostati di 14 punti: a cavallo di due parole.
    let words: [[PlanarWord; 2]; 1] = planar(&["5.@"], 14, false);
    assert_eq!(words[0][0], [0x0002, 0x0002, 0, 0x0002, 0, 0, 0]);
    assert_eq!(words[0][1], [0x8000; 7]);
    // Girato, il 63 passa davanti.
    let mirrored: [[PlanarWord; 1]; 1] = planar(&["5.@"], 0, true);
    assert_eq!(
        mirrored[0][0],
        [0xA000, 0xA000, 0x8000, 0xA000, 0x8000, 0x8000, 0x8000]
    );
    // I punti oltre le parole chieste si perdono.
    let short: [[PlanarWord; 1]; 1] = planar(&["5.@"], 15, false);
    assert_eq!(short[0][0], [0x0001, 0x0001, 0, 0x0001, 0, 0, 0]);
}

#[test]
fn given_a_drawing_across_words_when_painting_it_then_clear_points_keep_what_was_there() {
    let geometry = Geometry::new(4);
    let mut planes = vec![0; geometry.bytes()];
    // Otto punti nel colore 63 dal punto 10 della casella 0: a cavallo della casella 1.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        15,
        stamp::<2>(&["@@@@@@@@"], 10, false),
    );

    assert!((10..18).all(|x| colour_at(&planes, geometry, x, 0) == 63));
    assert_eq!(colour_at(&planes, geometry, 9, 0), 0);
    assert_eq!(colour_at(&planes, geometry, 18, 0), 0);

    // Un disegno girato con buchi trasparenti: dove è trasparente resta il 63.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        15,
        stamp::<2>(&["1.2....."], 10, true),
    );
    assert_eq!(colour_at(&planes, geometry, 17, 0), 1);
    assert_eq!(colour_at(&planes, geometry, 16, 0), 63);
    assert_eq!(colour_at(&planes, geometry, 15, 0), 2);

    // Cinque punti prima della casella 1: nella parola della casella 0.
    paint_stamp(&mut planes, geometry, 1, 15, stamp::<2>(&["3"], -5, false));
    assert_eq!(colour_at(&planes, geometry, 11, 0), 3);
}

#[test]
fn given_a_drawing_off_the_planes_when_painting_it_then_nothing_outside_is_written() {
    let geometry = Geometry::new(2);
    let mut planes = vec![0; geometry.bytes()];
    let point = stamp::<1>(&["1111"], 0, false);

    paint_stamp(&mut planes, geometry, -3, 0, point);
    paint_stamp(&mut planes, geometry, 0, 16, point);
    paint_stamp(&mut planes, geometry, 0, -1, point);
    paint_stamp(&mut planes, geometry, 20, 0, point);
    paint_stamp(&mut planes, geometry, 0, 0, stamp::<1>(&["...."], 0, false));

    assert!(planes.iter().all(|byte| *byte == 0));
}

#[test]
fn given_a_painted_tile_when_clearing_it_then_it_is_sky_again() {
    let level = Level::from_ascii("S*\n##").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level);
    assert!((0..16).any(|x| colour_at(&planes, geometry, 16 + x, 224 + 7) != 0));

    clear_tile(&mut planes, geometry, 1, 1);
    clear_tile(&mut planes, geometry, 0, 16);

    assert!((0..16).all(|y| (0..16).all(|x| colour_at(&planes, geometry, 16 + x, 224 + y) == 0)));
    assert!((4..12).all(|x| colour_at(&planes, geometry, x, 248) != 0));
}
