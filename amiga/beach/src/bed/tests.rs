use dinoshark_core::Tile;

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

/// Il letto nella casella `(1, 1)` è il quadro `frame`.
fn assert_bed(planes: &[u8], geometry: Geometry, frame: usize) {
    for (y, row) in BED[frame].iter().enumerate() {
        for (x, point) in row.bytes().enumerate() {
            let drawn = colour_at(planes, geometry, 32 - 8 + x, geometry.lines - 32 - ROWS + y);
            assert_eq!(drawn, symbol(point), "quadro {frame}, ({x}, {y})");
        }
    }
}

#[test]
fn given_the_bed_when_reading_its_frames_then_they_stand_on_the_ground_and_all_differ() {
    for (index, frame) in BED.iter().enumerate() {
        for row in *frame {
            assert_eq!(row.len(), 48);
            assert!(
                row.bytes()
                    .all(|c| c == b'.' || (1..=15).contains(&symbol(c)))
            );
        }
        assert!(frame[ROWS - 1].bytes().any(|c| c != b'.'), "{index}");
        assert!(!BED[index + 1..].contains(frame), "{index}");
    }
}

#[test]
fn given_a_level_when_making_the_bed_then_each_frame_replaces_the_one_before() {
    let level = Level::from_ascii("...\nSB.\n###").unwrap();
    let geometry = Geometry::new(level.width(), level.height());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level, pantry());
    let painted = planes.clone();
    assert_bed(&planes, geometry, 0);

    for frame in (0..FRAMES).rev() {
        make(&mut planes, geometry, (1, 1), frame);
        assert_bed(&planes, geometry, frame);
    }
    assert_eq!(planes, painted);
}

#[test]
fn given_ground_above_the_foot_of_the_bed_when_making_it_then_the_ground_stays() {
    let level = Level::from_ascii("#..\nSB.\n###").unwrap();
    let geometry = Geometry::new(level.width(), level.height());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level, pantry());
    let bare = Level::from_ascii("#..\nS..\n###").unwrap();
    let mut ground = vec![0; geometry.bytes()];
    paint_level(&mut ground, geometry, &bare, pantry());

    for y in 0..32 {
        for x in 0..32 {
            let y = geometry.lines - 96 + y;
            assert_eq!(
                colour_at(&planes, geometry, x, y),
                colour_at(&ground, geometry, x, y)
            );
        }
    }
}

#[test]
fn given_a_tile_off_the_planes_when_making_the_bed_then_nothing_is_written() {
    let geometry = Geometry::new(2, 8);
    let mut planes = vec![0; geometry.bytes()];
    for tile in [(-3, 0), (60, 0), (0, 7), (0, 16), (0, -1)] {
        make(&mut planes, geometry, tile, 0);
    }
    assert!(planes.iter().all(|byte| *byte == 0));
}

#[test]
fn given_the_time_when_taking_turns_then_the_bed_goes_through_its_frames_in_order() {
    let shown: Vec<usize> = (0..PACE * 9).filter_map(turn).collect();
    assert_eq!(shown, [0, 1, 2, 3, 4, 5, 6, 7, 0]);
}

#[test]
fn given_every_level_when_looking_around_its_bed_then_there_is_room_for_it() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/levels");
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let level = Level::from_ascii(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let (x, y) = tile(&level).unwrap();
        assert_eq!(level.tile(x, y), Tile::Bed);
        // Il letto sporge ai lati, e la luna della testiera sale nella casella sopra e in quella
        // alla sua destra; dopo il letto il livello continua, se no lo schermo lo taglia.
        assert!(x + 1 < level.width(), "{}", path.display());
        for (x, y) in [(x - 1, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
            assert_eq!(
                level.tile(x, y),
                Tile::Empty,
                "{}: {x}, {y}",
                path.display()
            );
        }
    }
}
