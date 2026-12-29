use super::*;

/// Un foglio finto di due quadri 2 × 1: il primo con il contorno e un punto trasparente, il
/// secondo con il blu e l'azzurro dell'opossum.
fn image() -> Image {
    let colour = |colour: Colour| {
        let channel = |shift: u32| u8::try_from(colour >> shift & 0xFF).unwrap_or(0);
        [channel(16), channel(8), channel(0), 255]
    };
    Image {
        width: 4,
        height: 1,
        pixels: vec![
            colour(PALETTE[0]),
            [0, 0, 0, 0],
            colour(PALETTE[3]),
            colour(PALETTE[4]),
        ],
    }
}

const SHEET: Sheet = Sheet {
    name: "TEST",
    file: "test.png",
    width: 2,
    height: 1,
    frames: 2,
    demon: &[(4, 2), (5, 6)],
};

#[test]
fn given_a_sheet_when_cutting_its_frames_then_each_holds_its_palette_indices() {
    let frames = frames(&image(), &SHEET).unwrap();
    assert_eq!(frames, vec![vec![vec![1, 0]], vec![vec![4, 5]]]);
}

#[test]
fn given_a_frame_when_making_it_demonic_then_only_the_listed_colours_change() {
    assert_eq!(demonic(&SHEET, &[vec![1, 0, 4, 5]]), vec![vec![1, 0, 2, 6]]);
}

#[test]
fn given_a_sheet_too_small_or_with_foreign_colours_when_cutting_then_it_is_an_error() {
    let small = Sheet { frames: 3, ..SHEET };
    assert!(frames(&image(), &small).is_err());
    let mut foreign = image();
    foreign.pixels[0] = [1, 2, 3, 255];
    assert!(frames(&foreign, &SHEET).is_err());
}

#[test]
fn given_the_palette_when_reading_it_then_its_colours_are_all_different() {
    for (index, colour) in PALETTE.iter().enumerate() {
        assert!(!PALETTE[index + 1..].contains(colour), "{colour:06X}");
    }
}

#[test]
fn given_the_sheets_when_reading_them_then_demons_swap_colours_inside_the_palette() {
    for sheet in SHEETS {
        assert!(sheet.width <= 64, "{}", sheet.name);
        for (from, to) in sheet.demon {
            assert!((1..=15).contains(from) && (1..=15).contains(to));
            assert_ne!(from, to);
        }
    }
}
