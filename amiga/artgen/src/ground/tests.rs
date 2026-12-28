use super::*;

/// Le righe come testo, per leggere i fallimenti.
fn text(points: &[Vec<u8>]) -> Vec<String> {
    points
        .iter()
        .map(|row| row.iter().map(|c| char::from(b'0' + c)).collect())
        .collect()
}

#[test]
fn given_the_textures_when_reading_them_then_they_are_24_square_and_use_dirt_colours() {
    for texture in TEXTURES {
        assert_eq!(texture.len(), TILE);
        for row in texture {
            assert_eq!(row.len(), TILE);
            assert!(row.bytes().all(|c| (b'2'..=b'5').contains(&c)), "{row}");
        }
    }
}

#[test]
fn given_closed_sides_when_drawing_then_the_tile_is_plain_dirt_without_outline_or_tufts() {
    let tile = ground(0, 0);
    assert_eq!(tile.len(), TILE + TUFTS);
    assert!(tile[..TUFTS].iter().flatten().all(|c| *c == 0));
    for (row, texture) in tile[TUFTS..].iter().zip(TEXTURES[0]) {
        let wanted: Vec<u8> = texture.bytes().map(|c| c - b'0').collect();
        assert_eq!(*row, wanted);
    }
}

#[test]
fn given_an_open_top_when_drawing_then_grass_with_tufts_lies_on_top() {
    let tile = ground(OPEN_TOP, 0);
    // La colonna 17 ha il ciuffo più alto: 5 righe sopra la casella, con il contorno in cima.
    assert_eq!(tile[TUFTS - 5][17], GRASS_SHADE, "{:#?}", text(&tile));
    assert_eq!(tile[TUFTS - 6][17], 0);
    // Sulla casella, l'erba con la luce, poi la terra in ombra sotto le gocce.
    assert_eq!(tile[TUFTS][8], GRASS_SHADE);
    assert_eq!(tile[TUFTS + 1][8], GRASS_LIGHT);
    assert_eq!(tile[TUFTS + 8][8], DIRT_SHADE);
    // Nessun contorno di terra sopra, né ai lati chiusi.
    assert!(
        tile[TUFTS..]
            .iter()
            .all(|row| row[0] != OUTLINE && row[TILE - 1] != OUTLINE)
    );
}

#[test]
fn given_open_sides_when_drawing_then_the_outline_follows_them_with_round_corners() {
    let tile = ground(OPEN_TOP | OPEN_RIGHT | OPEN_BOTTOM | OPEN_LEFT, 1);
    let bottom = &tile[TUFTS + TILE - 1];
    // L'angolo in basso a sinistra è tagliato di 4 punti, poi il contorno.
    assert_eq!(bottom[..4], [0, 0, 0, 0]);
    assert_eq!(bottom[4], OUTLINE);
    assert_eq!(tile[TUFTS + 12][0], OUTLINE);
    assert_eq!(tile[TUFTS + 12][TILE - 1], OUTLINE);
    // In fondo la terra è in ombra.
    assert_eq!(tile[TUFTS + TILE - 2][12], DIRT_SHADE);
    // Niente ciuffi sopra gli angoli tondi.
    assert!(
        tile[..TUFTS]
            .iter()
            .all(|row| row[..CORNER_CLEAR].iter().all(|c| *c == 0))
    );
}

#[test]
fn given_every_tile_when_looking_for_lone_points_then_only_the_textures_own_specks_remain() {
    for open in 0..16 {
        for variant in 0..VARIANTS {
            let tile = ground(open, variant);
            for y in 0..tile.len() {
                for x in 0..TILE {
                    let colour = tile[y][x];
                    if colour == 0 {
                        continue;
                    }
                    let same = [(0, 1), (2, 1), (1, 0), (1, 2)].iter().any(|&(dx, dy)| {
                        let (nx, ny) = ((x + dx).checked_sub(1), (y + dy).checked_sub(1));
                        matches!((nx, ny), (Some(nx), Some(ny)) if ny < tile.len() && nx < TILE && tile[ny][nx] == colour)
                    });
                    // Un punto solo del contorno o dell'erba sarebbe rumore.
                    assert!(
                        same || ![OUTLINE, GRASS, GRASS_LIGHT].contains(&colour),
                        "punto solo {colour} in {x},{y} della casella {open}/{variant}: {:#?}",
                        text(&tile)
                    );
                }
            }
        }
    }
}
