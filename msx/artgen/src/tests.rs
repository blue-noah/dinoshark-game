use dinoshark_amiga_beach::art::{BEACH, FOREST, MOMENTS};
use dinoshark_amiga_beach::place::Place;
use dinoshark_core::{Food, Level};

use crate::palette::{
    CREATURES, DINOSHARK, PICTURE_FIRST, Picture, SCENERY, SIGNS, SKY, SKY_FIRST, STARS_FIRST,
    bytes, sky_step,
};
use crate::scenery::{earth, water_colour};
use crate::shade::{PARTS, along, blend, tone};
use crate::sheet::{BYTES, Sheet};
use crate::tones::{SET, codes, paint, palette, split};

/// Un disegno di `width` × `height` punti, tutti del colore `code`.
fn block(width: usize, height: usize, code: u8) -> Vec<Vec<u8>> {
    vec![vec![code; width]; height]
}

#[test]
fn given_the_lines_of_the_sky_when_going_down_then_the_steps_grow_and_stop_at_the_last() {
    // Una riga sola di ogni gruppo di quattro: dentro il gruppo i gradini si mescolano.
    let steps: Vec<u8> = (0..256)
        .step_by(4)
        .map(|line| sky_step(&BEACH, 0, line))
        .collect();

    assert_eq!(steps[0], 0);
    assert!(steps.is_sorted());
    assert_eq!(steps.last(), Some(&(SKY - 1)));
}

#[test]
fn given_the_same_colour_twice_when_placing_it_then_it_takes_one_place_but_another_haze_takes_another()
 {
    let mut picture = Picture::new(&BEACH);

    assert_eq!(picture.place(0x12_3456, 0), Ok(PICTURE_FIRST));
    assert_eq!(picture.place(0x12_3456, 0), Ok(PICTURE_FIRST));
    assert_eq!(picture.place(0x12_3456, 64), Ok(PICTURE_FIRST + 1));
    assert_eq!(picture.len(), 2);
}

#[test]
fn given_more_colours_than_places_when_placing_them_then_the_sprites_keep_theirs() {
    let mut picture = Picture::new(&BEACH);
    let places = u32::from(DINOSHARK * 16 - PICTURE_FIRST);

    for colour in 0..places {
        assert!(picture.place(colour, 0).is_ok());
    }

    assert!(picture.place(places, 0).is_err());
}

#[test]
fn given_the_day_when_it_becomes_night_then_the_light_changes_everything_but_the_signs() {
    let mut picture = Picture::new(&BEACH);
    picture.sprites(CREATURES, 1, vec![0xFF_FFFF]);
    let (noon, night) = (picture.at(MOMENTS.len() / 3), picture.at(MOMENTS.len() - 1));
    let set = |palette: &[u32; 256], set: u8| {
        let first = usize::from(set) * 16;
        palette[first..first + 16].to_vec()
    };

    assert_eq!(set(&noon, SIGNS), set(&night, SIGNS));
    for changed in [SCENERY, CREATURES] {
        assert_ne!(set(&noon, changed), set(&night, changed));
    }
}

#[test]
fn given_the_day_when_looking_for_the_stars_then_they_have_the_colour_of_the_sky_around_them() {
    let noon = Picture::new(&BEACH).at(0);

    assert_eq!(noon[usize::from(STARS_FIRST)], noon[usize::from(SKY_FIRST)]);
}

#[test]
fn given_a_palette_when_writing_it_then_every_channel_has_five_bits() {
    let mut palette = [0; 256];
    palette[1] = 0xFF_8000;

    let bytes = bytes(&palette);

    assert_eq!(bytes.len(), 768);
    assert_eq!(bytes[3..6], [31, 16, 0]);
}

#[test]
fn given_a_drawing_taller_than_a_sprite_when_cutting_it_then_the_pieces_cover_it_all() {
    let mut sheet = Sheet::default();

    let pieces: Vec<_> = sheet
        .cut(&block(48, 40, 3))
        .into_iter()
        .map(|cut| sheet.piece(cut))
        .collect();

    let places: Vec<_> = pieces
        .iter()
        .map(|piece| (piece.left, piece.top, piece.tall))
        .collect();
    let expected = [0, 16, 32].map(|left| [(left, 0, true), (left, 32, false)]);
    assert_eq!(places, expected.concat());
}

#[test]
fn given_empty_columns_and_lines_when_cutting_then_they_take_no_sprite() {
    let mut drawing = block(48, 32, 0);
    drawing[20][40] = 1;
    let mut sheet = Sheet::default();

    let cuts = sheet.cut(&drawing);

    let piece = sheet.piece(cuts[0]);
    assert_eq!(cuts.len(), 1);
    assert_eq!((piece.left, piece.top, piece.tall), (32, 20, false));
}

#[test]
fn given_two_equal_drawings_when_cutting_them_then_they_share_the_same_place() {
    let mut sheet = Sheet::default();
    let (first, second) = (sheet.cut(&block(16, 16, 5)), sheet.cut(&block(16, 16, 5)));

    assert_eq!(sheet.piece(first[0]), sheet.piece(second[0]));
    assert_eq!(sheet.rows(), 1);
}

#[test]
fn given_a_sheet_when_writing_it_then_every_piece_is_where_it_says() {
    let mut sheet = Sheet::default();
    sheet.cut(&block(16, 32, 7));
    let cut = sheet.cut(&block(16, 16, 9))[0];

    let below = [7; 256 * 32];
    let bytes = sheet.bytes(&below).unwrap();
    let piece = sheet.piece(cut);
    let at = usize::from(piece.row) * 16 * 128 + usize::from(piece.column) * 8;

    assert_eq!(bytes.len(), BYTES);
    assert_eq!(bytes[0], 0x77);
    assert_eq!(bytes[at..at + 8], [0x99; 8]);
    // Le caselle sotto finiscono dove cominciano le tabelle degli sprite.
    assert_eq!(bytes[216 * 256..248 * 256], below);
    assert!(bytes[248 * 256..].iter().all(|byte| *byte == 0));
}

#[test]
fn given_too_many_drawings_when_writing_the_sheet_then_it_says_so() {
    let mut sheet = Sheet::default();
    for number in 0..=16 * 31_usize {
        let mut drawing = block(16, 16, 1);
        for (bit, point) in drawing[0].iter_mut().enumerate() {
            *point = if number >> bit & 1 == 1 { 2 } else { 1 };
        }
        sheet.cut(&drawing);
    }

    assert!(sheet.bytes(&[]).is_err());
}

#[test]
fn given_a_point_between_two_tones_when_shading_a_square_then_both_are_there_in_proportion() {
    let square = |at| {
        (0..PARTS)
            .map(|point| tone(at, 64, 2, (point % 4, point / 4)))
            .sum::<usize>()
    };

    assert_eq!([0, 16, 32, 64, 99].map(square), [0, 4, 8, PARTS, PARTS]);
}

#[test]
fn given_two_colours_when_blending_them_then_the_ends_are_those_colours() {
    let (from, to) = (0x10_2030, 0xF0_E0D0);

    assert_eq!(blend(from, to, 0, 5), from);
    assert_eq!(blend(from, to, 4, 5), to);
    assert_eq!(blend(from, to, 0, 1), from);
}

#[test]
fn given_some_stops_when_looking_along_them_then_outside_the_colour_stays_the_same() {
    let stops = [(10, 0x00_0000), (20, 0x64_6464)];

    assert_eq!(along(&stops, 0), 0x00_0000);
    assert_eq!(along(&stops, 15), 0x32_3232);
    assert_eq!(along(&stops, 99), 0x64_6464);
    assert_eq!(along(&[], 5), 0);
}

#[test]
fn given_the_ground_when_going_down_then_only_the_flat_earth_changes_and_gets_darker() {
    let light = |depth| {
        let colour = earth(2, 0, depth % 32, depth).unwrap();
        (colour >> 16) + (colour >> 8 & 0xFF) + (colour & 0xFF)
    };

    assert!(light(0) > light(32) && light(32) > light(63));
    assert_eq!(earth(4, 0, 0, 0), None);
}

#[test]
fn given_the_edges_of_a_tile_of_earth_when_another_follows_then_the_patches_go_on() {
    for y in 0..32 {
        assert_eq!(earth(2, 0, y, 40), earth(2, 32, y, 40));
    }
}

#[test]
fn given_the_water_of_a_pit_when_going_down_then_it_gets_darker_and_the_rays_are_lighter() {
    let blue = |depth| water_colour(14, 0, depth).unwrap();

    assert!(blue(8) & 0xFF > blue(60) & 0xFF);
    assert!(water_colour(1, 0, 20).unwrap() >> 16 > blue(20) >> 16);
    assert_eq!(water_colour(0, 0, 20), None);
}

/// Il contorno, un blu, un rosso, un verde e un giallo.
const INKS: [u32; SET] = {
    let mut inks = [0; SET];
    inks[0] = 0x32_2C43;
    inks[1] = 0x98_CAD6;
    inks[2] = 0xC8_283C;
    inks[3] = 0x53_B339;
    inks[4] = 0xFF_D23F;
    inks
};

/// Un quadrato di `code` con il contorno.
fn ball(code: u8) -> Vec<Vec<u8>> {
    let mut drawing = block(20, 20, code);
    for at in 0..20 {
        for (x, y) in [(at, 0), (at, 19), (0, at), (19, at)] {
            drawing[y][x] = 1;
        }
    }
    drawing[0][0] = 0;
    drawing
}

#[test]
fn given_a_flat_drawing_when_painting_it_then_the_light_comes_from_above_and_the_outline_stays() {
    let light = |colour: u32| (colour >> 16) + (colour >> 8 & 0xFF) + (colour & 0xFF);
    for code in 2..6 {
        let painted = &paint(&[ball(code)], &INKS, 5)[0];

        assert_eq!(painted[0][0], None);
        assert_eq!(painted[0][5], Some(INKS[0]));
        let (lit, dim) = (painted[1][1].unwrap(), painted[18][18].unwrap());
        assert!(light(lit) > light(dim), "{code}");
        assert!(palette([painted], SET).len() > 3);
    }
}

#[test]
fn given_few_points_or_one_tone_when_painting_then_the_colour_stays_as_it_was() {
    let mut drawing = block(8, 8, 0);
    drawing[3][3] = 3;
    assert_eq!(paint(&[drawing], &INKS, 5)[0][3][3], Some(INKS[2]));

    let painted = paint(&[ball(3)], &INKS, 1);
    assert_eq!(palette(&painted, SET), [INKS[0], INKS[2]]);
}

#[test]
fn given_a_set_that_starts_later_when_writing_the_codes_then_they_start_there() {
    let painted = paint(&[ball(2)], &INKS, 1);
    let colours = palette(&painted, SET);

    let codes = codes(&painted[0], &colours, 3);

    assert_eq!((codes[0][0], codes[0][1], codes[5][5]), (0, 3, 4));
}

#[test]
fn given_drawings_of_two_kinds_when_splitting_them_then_each_kind_has_its_colours() {
    let items = [3, 2, 3, 2].map(|code| paint(&[ball(code)], &INKS, 5));

    let (colours, places) = split(&items);

    assert_eq!(places[0], places[2]);
    assert_eq!(places[1], places[3]);
    assert_ne!(places[0], places[1]);
    assert!(
        colours
            .iter()
            .all(|colours| (2..=SET).contains(&colours.len()))
    );
}

#[test]
fn given_the_two_places_when_painting_the_sky_then_each_has_its_horizon() {
    let last = |cloth| (0..256).find(|line| sky_step(cloth, 0, *line) == SKY - 1);

    assert!(last(&FOREST) < last(&BEACH));
    assert_ne!(Picture::new(&FOREST).at(0)[usize::from(SKY_FIRST) + 9], 0);
}

#[test]
fn given_any_level_just_read_when_looking_at_its_foods_then_their_number_is_their_place() {
    // Su MSX il menu del posto si conta da qui (`World::food`).
    for level in Place::ALL.iter().flat_map(|place| place.levels()) {
        let level = Level::from_ascii(level).unwrap();
        let foods = level.foods();

        assert!(foods.len() <= Food::ALL.len());
        for (place, (_, food)) in foods.iter().enumerate() {
            assert_eq!(food.index(), place);
        }
    }
}
