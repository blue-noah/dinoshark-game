use super::*;

/// Un foglio finto: ogni casella da 16 è piena del colore della tavolozza `1 + (colonna + riga) %
/// 15`, così si vede da quale casella viene ogni quarto.
fn sheet() -> Image {
    let (width, height) = (8 * PIECE, 8 * PIECE);
    let pixels = (0..width * height)
        .map(|index| {
            let (x, y) = (index % width, index / width);
            let colour = PALETTE[(x / PIECE + y / PIECE) % 15];
            let channel = |shift: u32| u8::try_from(colour >> shift & 0xFF).unwrap_or(0);
            [channel(16), channel(8), channel(0), 255]
        })
        .collect();
    Image {
        width,
        height,
        pixels,
    }
}

/// Il colore che il foglio finto mette nella casella `(colonna, riga)`.
fn expected(column: usize, row: usize) -> u8 {
    u8::try_from(1 + (column + row) % 15).unwrap_or(0)
}

#[test]
fn given_closed_sides_when_choosing_pieces_then_every_quarter_is_full_dirt() {
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        assert_eq!(piece(0, 0, x, y), (3, 3));
    }
}

#[test]
fn given_an_open_top_when_choosing_pieces_then_only_the_upper_quarters_have_grass() {
    assert_eq!(piece(OPEN_TOP, 0, 0, 0), (3, 1));
    assert_eq!(piece(OPEN_TOP, 0, 1, 0), (3, 1));
    assert_eq!(piece(OPEN_TOP, 0, 0, 1), (3, 3));
    assert_eq!(piece(OPEN_TOP, 0, 1, 1), (3, 3));
}

#[test]
fn given_every_side_open_when_choosing_pieces_then_each_quarter_takes_its_corner() {
    let all = OPEN_TOP | OPEN_RIGHT | OPEN_BOTTOM | OPEN_LEFT;
    assert_eq!(piece(all, 0, 0, 0), (1, 1));
    assert_eq!(piece(all, 0, 1, 0), (5, 1));
    assert_eq!(piece(all, 0, 0, 1), (1, 5));
    assert_eq!(piece(all, 0, 1, 1), (5, 5));
}

#[test]
fn given_the_second_variant_when_choosing_pieces_then_full_dirt_has_stones_in_one_quarter() {
    assert_eq!(piece(0, 1, 1, 1), STONES);
    assert_eq!(piece(0, 1, 0, 0), (3, 3));
    // Su un bordo i sassi non ci vanno.
    assert_eq!(piece(OPEN_BOTTOM, 1, 1, 1), (3, 5));
}

#[test]
fn given_a_sheet_when_drawing_then_each_quarter_copies_its_piece() {
    let tile = ground(&sheet(), OPEN_TOP | OPEN_LEFT, 0).unwrap();
    assert_eq!(tile.len(), TILE);
    assert!(tile.iter().all(|row| row.len() == TILE));
    assert_eq!(tile[PIECE - 1][0], expected(1, 1));
    assert_eq!(tile[0][TILE - 1], expected(3, 1));
    assert_eq!(tile[TILE - 1][0], expected(1, 3));
    assert_eq!(tile[TILE - 1][TILE - 1], expected(3, 3));
}

#[test]
fn given_transparent_or_aliased_points_when_reading_then_they_map_to_the_palette() {
    let mut image = sheet();
    image.pixels[0] = [0, 0, 0, 0];
    image.pixels[1] = [0xB4, 0xDE, 0x5C, 255];
    assert_eq!(colour_index(&image, 0, 0), Ok(0));
    assert_eq!(colour_index(&image, 1, 0), Ok(8));
}

#[test]
fn given_a_colour_outside_the_palette_when_reading_then_it_is_an_error() {
    let mut image = sheet();
    image.pixels[0] = [1, 2, 3, 255];
    assert!(colour_index(&image, 0, 0).is_err());
    assert!(colour_index(&image, image.width, 0).is_err());
}

/// Un foglio tutto d'erba alla luce.
fn lit_sheet() -> Image {
    Image {
        width: 8 * PIECE,
        height: 8 * PIECE,
        pixels: vec![[0xB4, 0xDE, 0x5B, 255]; 64 * PIECE * PIECE],
    }
}

#[test]
fn given_an_open_top_when_drawing_then_only_the_first_row_of_grass_is_darker() {
    let tile = ground(&lit_sheet(), OPEN_TOP, 0).unwrap();
    assert!(tile[0].iter().all(|&colour| colour == GRASS));
    assert!(
        tile[1..]
            .iter()
            .flatten()
            .all(|&colour| colour == LIT_GRASS)
    );
}

#[test]
fn given_a_closed_top_when_drawing_then_the_grass_keeps_its_colour() {
    let tile = ground(&lit_sheet(), OPEN_LEFT, 0).unwrap();
    assert!(tile.iter().flatten().all(|&colour| colour == LIT_GRASS));
}

/// I punti vuoti di ogni riga, da sinistra.
fn missing(tile: &[Vec<u8>]) -> Vec<usize> {
    tile.iter()
        .map(|row| row.iter().take_while(|colour| **colour == 0).count())
        .collect()
}

#[test]
fn given_an_upper_corner_when_drawing_then_it_is_round_with_grass_down_its_side() {
    let tile = ground(&sheet(), OPEN_TOP | OPEN_LEFT, 0).unwrap();
    assert_eq!(missing(&tile)[..8], [7, 5, 3, 2, 2, 1, 1, 0]);
    assert!(missing(&tile)[8..].iter().all(|points| *points == 0));
    for (x, bottom) in DRAPE.into_iter().enumerate() {
        assert_eq!(tile[bottom][x], GRASS, "{x}");
    }
    // L'altro lato è chiuso, e resta pieno.
    assert!(tile.iter().all(|row| row[TILE - 1] != 0));
}

#[test]
fn given_an_island_when_drawing_then_its_two_sides_mirror_each_other_above() {
    let all = OPEN_TOP | OPEN_RIGHT | OPEN_BOTTOM | OPEN_LEFT;
    let tile = ground(&sheet(), all, 0).unwrap();
    for row in &tile[..TILE - 9] {
        let empty = |x: usize| row[x] == 0;
        assert!((0..TILE).all(|x| empty(x) == empty(TILE - 1 - x)));
    }
    assert_eq!(missing(&tile)[TILE - 8..TILE - 3], [1, 1, 2, 3, 4]);
}

#[test]
fn given_an_open_bottom_when_drawing_then_it_follows_the_stones_with_a_dark_edge() {
    let tile = ground(&sheet(), OPEN_BOTTOM, 0).unwrap();
    for (x, points) in BELLY.into_iter().enumerate() {
        let empty = tile.iter().rev().take_while(|row| row[x] == 0).count();
        assert_eq!(empty, points, "{x}");
        assert_eq!(tile[TILE - 1 - points][x], SHADE, "{x}");
    }
}

#[test]
fn given_the_buried_things_when_drawing_then_they_stay_inside_and_keep_their_colours_under_water() {
    let plain = ground(&sheet(), 0, 0).unwrap();
    for (index, (_, _, rows)) in BURIED.into_iter().enumerate() {
        let tile = buried(&sheet(), index).unwrap();
        assert_ne!(tile, plain);
        assert!(tile.iter().all(|row| row.len() == TILE));
        // Il copper cambia questi colori dal pelo dell'acqua in giù (ADR 0070, 0078 e 0080).
        assert!(!rows.concat().chars().any(|code| "126abce".contains(code)));
    }
}
