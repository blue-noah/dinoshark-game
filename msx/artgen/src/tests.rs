use dinoshark_amiga_beach::art::MOMENTS;

use crate::palette::{
    CREATURES, PICTURE_FIRST, Picture, SCENERY, SIGNS, SKY, SKY_FIRST, STARS_FIRST, bytes, sky_step,
};
use crate::sheet::{BYTES, Sheet};

/// Un disegno di `width` × `height` punti, tutti del colore `code`.
fn block(width: usize, height: usize, code: u8) -> Vec<Vec<u8>> {
    vec![vec![code; width]; height]
}

#[test]
fn given_the_lines_of_the_sky_when_going_down_then_the_steps_grow_and_stop_at_the_last() {
    let steps: Vec<u8> = (0..256).map(sky_step).collect();

    assert_eq!(steps[0], 0);
    assert!(steps.is_sorted());
    assert_eq!(steps[255], SKY - 1);
}

#[test]
fn given_the_same_colour_twice_when_placing_it_then_it_takes_one_place_but_another_haze_takes_another()
 {
    let mut picture = Picture::default();

    assert_eq!(picture.place(0x12_3456, 0), Ok(PICTURE_FIRST));
    assert_eq!(picture.place(0x12_3456, 0), Ok(PICTURE_FIRST));
    assert_eq!(picture.place(0x12_3456, 64), Ok(PICTURE_FIRST + 1));
    assert_eq!(picture.len(), 2);
}

#[test]
fn given_more_colours_than_places_when_placing_them_then_the_sprites_keep_theirs() {
    let mut picture = Picture::default();
    let places = u32::from(SIGNS * 16 - PICTURE_FIRST);

    for colour in 0..places {
        assert!(picture.place(colour, 0).is_ok());
    }

    assert!(picture.place(places, 0).is_err());
}

#[test]
fn given_the_day_when_it_becomes_night_then_the_light_changes_everything_but_the_signs() {
    let picture = Picture::default();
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
    let noon = Picture::default().at(0);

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

    let bytes = sheet.bytes().unwrap();
    let piece = sheet.piece(cut);
    let at = usize::from(piece.row) * 16 * 128 + usize::from(piece.column) * 8;

    assert_eq!(bytes.len(), BYTES);
    assert_eq!(bytes[0], 0x77);
    assert_eq!(bytes[at..at + 8], [0x99; 8]);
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

    assert!(sheet.bytes().is_err());
}
