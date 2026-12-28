use super::*;

const ROWS: [&[&str]; 8] = [
    &GROUND,
    &GRASS_TOP,
    &BRIDGE,
    &BED,
    &FRUIT,
    &DINOSHARK,
    &CRITTER,
    &["0123456789abcdef"],
];

#[test]
fn given_every_drawing_when_reading_it_then_rows_are_sixteen_points_of_known_characters() {
    for drawing in ROWS {
        for row in drawing {
            assert_eq!(row.len(), 16, "{row}");
            assert!(
                row.bytes().all(|c| c == b'.' || c.is_ascii_hexdigit()),
                "{row}"
            );
        }
    }
}

#[test]
fn given_the_sprites_when_reading_their_colours_then_only_three_are_used() {
    for row in DINOSHARK.iter().chain(CRITTER.iter()) {
        assert!(row.bytes().all(|c| digit(c) <= 3), "{row}");
    }
}

#[test]
fn given_digits_when_reading_them_then_they_are_hexadecimal() {
    let values: Vec<u8> = "0123456789abcdef.x".bytes().map(digit).collect();
    assert_eq!(
        values,
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 0]
    );
}

#[test]
fn given_the_sky_when_going_down_then_it_lightens_from_the_top_to_the_horizon_and_below() {
    assert_eq!(sky(0), SKY_TOP);
    assert_eq!(sky(HORIZON_LINE), SKY_HORIZON);
    assert_eq!(sky(SCREEN_HEIGHT), SKY_BOTTOM);
    assert_eq!(sky(HORIZON_LINE / 2), 0x84_B1DC);
    let blues: Vec<u32> = (0..SCREEN_HEIGHT).map(|line| sky(line) & 0xFF).collect();
    assert!(blues.windows(2).all(|pair| pair[0] <= pair[1]), "{blues:?}");
}

#[test]
fn given_a_level_when_looking_at_its_tiles_then_grass_grows_only_on_top() {
    let level = Level::from_ascii("S..B\n#=..\n##..").unwrap();

    assert_eq!(look(&level, 0, 1), Look::Grass);
    assert_eq!(look(&level, 0, 0), Look::Ground);
    assert_eq!(look(&level, 1, 0), Look::Grass);
    assert_eq!(look(&level, 1, 1), Look::Bridge);
    assert_eq!(look(&level, 3, 2), Look::Bed);
    assert_eq!(look(&level, 2, 2), Look::Empty);
}

#[test]
fn given_each_look_when_reading_a_point_then_it_comes_from_its_drawing() {
    assert_eq!(pixel(Look::Empty, 5, 5), 0);
    assert_eq!(pixel(Look::Grass, 1, 0), 6);
    assert_eq!(pixel(Look::Grass, 3, 3), 4);
    assert_eq!(pixel(Look::Grass, 2, 4), 3);
    assert_eq!(pixel(Look::Ground, 2, 4), 3);
    assert_eq!(pixel(Look::Ground, 0, 0), 2);
    assert_eq!(pixel(Look::Bridge, 0, 5), 12);
    assert_eq!(pixel(Look::Bridge, 0, 6), 0);
    assert_eq!(pixel(Look::Bed, 6, 8), 13);
    assert_eq!(pixel(Look::Fruit, 4, 7), 14);
}

#[test]
fn given_a_colour_when_splitting_it_then_the_high_and_low_nibbles_go_apart() {
    assert_eq!(halves(0x12_3456), (0x135, 0x246));
    assert_eq!(halves(0xFF_FFFF), (0xFFF, 0xFFF));
    assert_eq!(halves(0), (0, 0));
}
