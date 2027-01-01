use super::*;
use crate::art::{SCENERY_COLORS, tile_stamp};
use crate::pantry::samples::pantry;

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
    let geometry = Geometry::new(72, 9);

    // Il margine di 64 punti, 72 caselle da 32 punti (36 blocchi da 64) e un blocco in più; tutte
    // le 9 righe di caselle, 288 righe.
    assert_eq!(geometry.row_bytes, 304);
    assert_eq!(geometry.lines, 288);
    assert_eq!(geometry.plane_bytes(), 304 * 288);
    assert_eq!(geometry.bytes(), 304 * 288 * 4);
    assert_eq!(geometry.room(), 32);
    // Almeno quanto lo schermo, 10 caselle e 256 righe, e sempre a blocchi interi di 8 byte.
    assert_eq!(Geometry::new(-3, 8).row_bytes, 56);
    assert_eq!(Geometry::new(10, 8).row_bytes, 56);
    assert_eq!(Geometry::new(11, 8).row_bytes, 64);
    assert_eq!(Geometry::new(4, 2).lines, 256);
    assert_eq!(Geometry::new(4, 2).room(), 0);
    assert_eq!(SCENERY_COLORS.len() + 1, 1 << PLANES);
}

#[test]
fn given_a_level_when_measuring_its_planes_then_they_have_room_for_the_highest_jump() {
    let level = Level::from_ascii(crate::LEVEL).unwrap();
    let geometry = Geometry::of(&level);
    let bare = Geometry::new(level.width(), level.height());

    assert_eq!(geometry.lines, bare.lines + 32);
    assert_eq!(geometry.row_bytes, bare.row_bytes);
    assert_eq!(geometry.room(), 64);
    // Quattro caselle sopra la piattaforma più alta, anche un ponte, e non meno del livello.
    let bridge = Level::from_ascii("...\n.=.\n...\n...\n...\n...\nS..\n###").unwrap();
    assert_eq!(Geometry::of(&bridge).lines, 11 * 32);
    let empty = Level::from_ascii(&("...\n".repeat(10) + "S..\n###")).unwrap();
    assert_eq!(Geometry::of(&empty).lines, 12 * 32);
    // Un livello basso sta tutto nello schermo, con il cielo che c'è già.
    let low = Level::from_ascii("S\n#").unwrap();
    assert_eq!(Geometry::of(&low).room(), 0);
}

#[test]
fn given_a_level_when_painting_it_then_its_tiles_sit_at_the_bottom_of_the_screen() {
    let level = Level::from_ascii("S.*.\n#==#").unwrap();
    let geometry = Geometry::new(level.width(), level.height());
    let mut planes = vec![0; geometry.bytes()];

    paint_level(&mut planes, geometry, &level, pantry());

    // Ogni casella del fondo occupa le ultime 32 righe dello schermo, punto per punto.
    for x in 0..4 {
        let stamp = match level.tile(x, 0) {
            Tile::Bridge => bridge_stamp(&level, x, 0, true),
            _ => tile_stamp(&level, x, 0, true).unwrap(),
        };
        for (row, line) in (224..256).enumerate() {
            for column in 0..32 {
                // Dove il ponte è trasparente si vede l'acqua della buca.
                let expected = match stamp_colour(stamp, column, row) {
                    0 => stamp_colour(water_stamp(x, 0), column, row),
                    colour => colour,
                };
                let at = 32 * x + i32::try_from(column).unwrap();
                assert_eq!(
                    colour_at(&planes, geometry, at, line),
                    expected,
                    "({at}, {line})"
                );
            }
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
    let geometry = Geometry::new(4, 8);
    // La riga 7 del livello comincia alla prima riga dello schermo.
    let mut planes = vec![0; geometry.bytes()];
    // Otto punti nel colore 15 dal punto 10 della casella 0: a cavallo di due parole.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        7,
        stamp::<2>(&["ffffffff"], 10, false),
    );

    assert!((10..18).all(|x| colour_at(&planes, geometry, x, 0) == 15));
    assert_eq!(colour_at(&planes, geometry, 9, 0), 0);
    assert_eq!(colour_at(&planes, geometry, 18, 0), 0);

    // Un disegno girato con buchi trasparenti: dove è trasparente resta il 15.
    paint_stamp(
        &mut planes,
        geometry,
        0,
        7,
        stamp::<2>(&["1.2....."], 10, true),
    );
    assert_eq!(colour_at(&planes, geometry, 17, 0), 1);
    assert_eq!(colour_at(&planes, geometry, 16, 0), 15);
    assert_eq!(colour_at(&planes, geometry, 15, 0), 2);

    // Nella casella dispari 1, che comincia al punto 32; e sette punti prima della casella 3, che
    // comincia al 96.
    paint_stamp(
        &mut planes,
        geometry,
        1,
        7,
        stamp::<2>(&["4...4"], 0, false),
    );
    assert_eq!(colour_at(&planes, geometry, 32, 0), 4);
    assert_eq!(colour_at(&planes, geometry, 36, 0), 4);
    paint_stamp(&mut planes, geometry, 3, 7, stamp::<2>(&["3"], -7, false));
    assert_eq!(colour_at(&planes, geometry, 89, 0), 3);
}

#[test]
fn given_a_drawing_off_the_planes_when_painting_it_then_nothing_outside_is_written() {
    let geometry = Geometry::new(2, 8);
    let mut planes = vec![0; geometry.bytes()];
    let point = stamp::<1>(&["1111"], 0, false);

    paint_stamp(&mut planes, geometry, -3, 0, point);
    paint_stamp(&mut planes, geometry, 0, 16, point);
    paint_stamp(&mut planes, geometry, 0, -1, point);
    paint_stamp(&mut planes, geometry, 30, 0, point);
    paint_stamp(&mut planes, geometry, 0, 0, stamp::<1>(&["...."], 0, false));

    assert!(planes.iter().all(|byte| *byte == 0));
}

/// Controlla che la casella `(x, y)` del livello mostri `stamp`, dalla riga `from` in giù.
fn assert_tile(planes: &[u8], geometry: Geometry, (x, y): (i32, i32), stamp: Stamp, from: usize) {
    let top = geometry.lines - 32 * usize::try_from(y + 1).unwrap();
    for row in from..32 {
        for column in 0..32 {
            let at = 32 * x + i32::try_from(column).unwrap();
            assert_eq!(
                colour_at(planes, geometry, at, top + row),
                stamp_colour(stamp, column, row),
                "({x}, {y}), punto ({column}, {row})"
            );
        }
    }
}

#[test]
fn given_a_level_with_pits_when_painting_it_then_they_hold_water_and_the_bridges_pass_over_it() {
    let level = Level::from_ascii("S........\n##..##==#\n##..##..#").unwrap();
    let geometry = Geometry::of(&level);
    let mut planes = vec![0; geometry.bytes()];

    paint_level(&mut planes, geometry, &level, pantry());

    for (x, y) in [(2, 1), (3, 1), (2, 0), (3, 0), (6, 0), (7, 0)] {
        assert_tile(&planes, geometry, (x, y), water_stamp(x, 1 - y), 0);
    }
    // Sotto il ponte, che copre le righe in alto della sua casella, si vede l'acqua.
    let bridge = bridge_stamp(&level, 6, 1, true);
    for x in [6, 7] {
        assert_tile(&planes, geometry, (x, 1), water_stamp(x, 0), 28);
    }
    let top = geometry.lines - 64;
    assert_eq!(
        colour_at(&planes, geometry, 32 * 6 + 20, top + 10),
        stamp_colour(bridge, 20, 10)
    );
}

#[test]
fn given_every_level_when_filling_its_pits_then_no_food_and_no_bed_is_in_the_water() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let level = Level::from_ascii(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for pit in level.pits() {
            // I disegni dell'acqua sono due, in cima e sotto: una buca più profonda li ripeterebbe.
            assert!(pit.top <= 1, "{}", path.display());
            let wet = |x: i32, y: i32| (pit.left..pit.right).contains(&x) && y <= pit.top;
            assert!(!level.foods().iter().any(|(tile, _)| wet(tile.x, tile.y)));
            assert_eq!(crate::bed::tile(&level).filter(|(x, y)| wet(*x, *y)), None);
        }
    }
}

#[test]
fn given_a_level_when_painting_more_parts_than_it_has_then_nothing_changes() {
    let level = Level::from_ascii(crate::LEVEL).unwrap();
    let geometry = Geometry::of(&level);
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level, pantry());
    let done = planes.clone();
    let pits = level.pits();

    paint_part(
        &mut planes,
        geometry,
        (&level, &pits, true),
        pantry(),
        level_parts(&level, &pits),
    );

    assert!(planes == done);
}
