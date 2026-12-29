use super::*;

/// Il colore del punto `(x, y)` dello schermo.
pub fn colour_at(planes: &[u8], geometry: Geometry, x: i32, y: i32) -> u8 {
    let bit = usize::try_from(x + BLOCK).unwrap();
    let byte = usize::try_from(y).unwrap() * geometry.row_bytes + bit / 8;
    (0..PLANES).fold(0, |colour, plane| {
        let value = planes[plane * geometry.plane_bytes() + byte] >> (7 - bit % 8) & 1;
        colour | value << plane
    })
}

const PIECE: [&str; 2] = ["1.f.............5", ".c..............a"];
static PIECE_WORDS: [[Word; 2]; 2] = words(&PIECE);

#[test]
fn given_a_drawing_when_drawn_at_any_point_then_it_lands_there_and_its_holes_are_see_through() {
    let geometry = Geometry::new(10, 8);
    for x in 0..20 {
        let mut planes = vec![0; geometry.bytes()];
        fill(&mut planes, geometry, (0, 0), (8, 8), 2);

        draw(&mut planes, geometry, (x, 3), &PIECE_WORDS);

        for (row, line) in (3..).zip(PIECE) {
            for (column, point) in (x..).zip(line.bytes()) {
                let expected = if point == b'.' { 2 } else { symbol(point) };
                assert_eq!(colour_at(&planes, geometry, column, row), expected);
            }
        }
        assert_eq!(colour_at(&planes, geometry, x, 2), 2);
        assert_eq!(colour_at(&planes, geometry, x, 5), 2);
    }
}

#[test]
fn given_points_outside_the_planes_when_drawing_then_nothing_breaks() {
    let geometry = Geometry::new(10, 8);
    let mut planes = vec![0; geometry.bytes()];

    for place in [(-500, 0), (0, -9), (0, 255), (320, 0), (5000, 0)] {
        fill(&mut planes, geometry, place, (4, 8), 15);
    }

    assert_eq!(colour_at(&planes, geometry, 0, 255), 15);
}
