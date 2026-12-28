use super::*;
use crate::art::PALETTE;

/// Il colore del punto `(x, y)` dei bitplane, con `x` dal bordo sinistro del livello.
fn colour_at(planes: &[u8], geometry: Geometry, x: usize, y: usize) -> u8 {
    let bit = x + 16;
    let byte = y * geometry.row_bytes + bit / 8;
    (0..PLANES).fold(0, |colour, plane| {
        let value = planes[plane * geometry.plane_bytes() + byte] >> (7 - bit % 8) & 1;
        colour | value << plane
    })
}

#[test]
fn given_a_level_when_measuring_its_planes_then_they_hold_the_level_and_a_word_more() {
    let geometry = Geometry::new(72);

    assert_eq!(geometry.row_bytes, 146);
    assert_eq!(geometry.plane_bytes(), 146 * 256);
    assert_eq!(geometry.bytes(), 146 * 256 * 4);
    assert_eq!(Geometry::new(-3).row_bytes, 42);
    assert_eq!(Geometry::new(20).row_bytes, 42);
}

#[test]
fn given_a_level_when_painting_it_then_its_tiles_sit_at_the_bottom_of_the_screen() {
    let level = Level::from_ascii("S.*B\n#=..").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];

    paint_level(&mut planes, geometry, &level);

    // La casella (0, 0) occupa le ultime 16 righe dello schermo: erba in cima, il ponte accanto.
    assert_eq!(colour_at(&planes, geometry, 1, 240), 6);
    assert_eq!(colour_at(&planes, geometry, 0, 243), 4);
    assert_eq!(colour_at(&planes, geometry, 16, 240), 7);
    assert_eq!(colour_at(&planes, geometry, 16, 245), 12);
    assert_eq!(colour_at(&planes, geometry, 16, 246), 0);
    // La riga sopra: la frutta in (2, 1) e il letto in (3, 1).
    assert_eq!(colour_at(&planes, geometry, 32 + 4, 224 + 7), 14);
    assert_eq!(colour_at(&planes, geometry, 48 + 6, 224 + 8), 13);
    // Il cielo e la parola vuota a sinistra restano colore 0.
    assert_eq!(colour_at(&planes, geometry, 0, 100), 0);
    assert!(planes[..2].iter().all(|byte| *byte == 0));
    assert_eq!(PALETTE.len(), 1 << PLANES);
}

#[test]
fn given_a_painted_tile_when_painting_it_empty_then_it_is_sky_again() {
    let level = Level::from_ascii("S*\n##").unwrap();
    let geometry = Geometry::new(level.width());
    let mut planes = vec![0; geometry.bytes()];
    paint_level(&mut planes, geometry, &level);
    assert_eq!(colour_at(&planes, geometry, 16 + 4, 224 + 7), 14);

    paint_tile(&mut planes, geometry, 1, 1, Look::Empty);

    assert!((0..16).all(|y| (0..16).all(|x| colour_at(&planes, geometry, 16 + x, 224 + y) == 0)));
}

#[test]
fn given_a_tile_off_the_screen_when_painting_it_then_nothing_is_written() {
    let geometry = Geometry::new(2);
    let mut planes = vec![0; geometry.bytes()];

    paint_tile(&mut planes, geometry, 0, 16, Look::Ground);
    paint_tile(&mut planes, geometry, -2, 0, Look::Ground);

    assert!(planes.iter().all(|byte| *byte == 0));
}
