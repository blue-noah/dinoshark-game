use super::*;

/// Le righe di un disegno sono tutte larghe `width` e fatte di simboli dell'alfabeto.
fn assert_drawing(rows: &[&str], width: usize, height: usize) {
    assert_eq!(rows.len(), height);
    for row in rows {
        assert_eq!(row.len(), width, "{row}");
        assert!(row.bytes().all(|c| ALPHABET.contains(&c)), "{row}");
    }
}

#[test]
fn given_every_scenery_drawing_when_reading_it_then_it_has_its_size_and_known_symbols() {
    // Le caselle di terra stanno tutte nella loro casella: l'erba di Sunny Land non sporge.
    for ground in drawings::GROUNDS {
        assert_drawing(ground, 32, 32);
    }
    assert_drawing(drawings::BRIDGES[0], 32, 32);
    assert_drawing(drawings::BRIDGES[1], 32, 32);
    // Ogni combinazione di lati liberi ha la sua casella; la seconda variante cambia almeno la
    // terra piena, con i sassi.
    let first = &drawings::GROUNDS[..16];
    for (index, ground) in first.iter().enumerate() {
        assert!(!first[index + 1..].contains(ground), "{index}");
    }
    assert_ne!(drawings::GROUNDS[0], drawings::GROUNDS[16]);
}

/// Il livello del gioco.
fn beach() -> Level {
    Level::from_ascii(crate::LEVEL).unwrap()
}

#[test]
fn given_the_beach_when_stamping_its_earth_then_every_outer_corner_is_round() {
    let level = beach();
    let clear = |stamp: Stamp, x: usize, y: usize| symbol(stamp.rows[y].as_bytes()[x]) == 0;
    let mut corners = 0;
    for (x, y) in (0..level.width()).flat_map(|x| (0..level.height()).map(move |y| (x, y))) {
        if level.tile(x, y) != Tile::Solid {
            continue;
        }
        let stamp = tile_stamp(&level, x, y, true).unwrap();
        let open = open_sides(&level, x, y);
        for (sides, left, top) in [
            (OPEN_TOP | OPEN_LEFT, 0, 0),
            (OPEN_TOP | OPEN_RIGHT, 31, 0),
            (OPEN_BOTTOM | OPEN_LEFT, 0, 31),
            (OPEN_BOTTOM | OPEN_RIGHT, 31, 31),
        ] {
            let corner = open & sides == sides;
            corners += usize::from(corner);
            // Il fondo segue i sassi: lì un punto può mancare anche in mezzo.
            if corner || open & OPEN_BOTTOM == 0 {
                assert_eq!(clear(stamp, left, top), corner, "({x}, {y})");
            }
        }
    }
    assert!(corners > 20, "{corners}");
}

#[test]
fn given_the_beach_when_stamping_its_earth_then_every_find_is_there_and_only_in_full_earth() {
    let level = beach();
    let finds = &drawings::GROUNDS[BURIED..];
    let mut seen = vec![0; finds.len()];
    for (x, y) in (0..level.width()).flat_map(|x| (0..level.height()).map(move |y| (x, y))) {
        let Some(stamp) = tile_stamp(&level, x, y, true) else {
            continue;
        };
        if let Some(find) = finds.iter().position(|find| find[..] == *stamp.rows) {
            assert_eq!(open_sides(&level, x, y), 0);
            seen[find] += 1;
        }
    }
    assert!(seen.iter().all(|times| *times > 0), "{seen:?}");
}

#[test]
fn given_earth_far_from_the_sea_when_stamping_it_then_only_the_shells_are_missing() {
    let level = beach();
    let shell = &drawings::GROUNDS[BURIED + SHELL][..];
    for (x, y) in (0..level.width()).flat_map(|x| (0..level.height()).map(move |y| (x, y))) {
        let [near, far] = [true, false].map(|sea| tile_stamp(&level, x, y, sea));
        let Some((near, far)) = near.zip(far) else {
            continue;
        };
        assert_ne!(far.rows[..], *shell, "({x}, {y})");
        assert!(
            near.rows == far.rows || near.rows[..] == *shell,
            "({x}, {y})"
        );
    }
}

#[test]
fn given_every_pose_when_reading_it_then_it_is_forty_eight_points_wide_in_the_sprite_colours() {
    let most = u8::try_from(SPRITE_COLORS.len()).unwrap();
    for pose in Pose::ALL {
        for row in pose.drawing() {
            assert_eq!(row.len(), 48, "{pose:?}");
            assert!(row.bytes().all(|c| symbol(c) <= most), "{pose:?}: {row}");
        }
    }
    // Le zampe toccano l'ultima riga: il disegno poggia dove poggia il dinoshark.
    for pose in Pose::ALL {
        assert!(pose.drawing()[31].bytes().any(|c| c != b'.'), "{pose:?}");
    }
    // Le pose sono tutte diverse.
    for (index, pose) in Pose::ALL.into_iter().enumerate() {
        for other in &Pose::ALL[index + 1..] {
            assert_ne!(pose.drawing(), other.drawing(), "{pose:?} {other:?}");
        }
    }
}

#[test]
fn given_every_critter_when_reading_its_frames_then_they_are_in_the_sprite_colours_and_move() {
    for species in Species::ALL {
        for demonic in [false, true] {
            let frames = critter(species, demonic);
            for frame in frames {
                for row in frame {
                    assert_eq!(row.len(), CRITTER_WIDTH, "{species:?}");
                    assert!(
                        row.bytes()
                            .all(|c| (1..=15).contains(&symbol(c)) || c == b'.'),
                        "{species:?} {row}"
                    );
                }
            }
            // Almeno un quadro tocca terra, e ogni quadro è diverso dal prossimo.
            assert!(
                frames
                    .iter()
                    .any(|frame| frame[CRITTER_ROWS - 1].bytes().any(|c| c != b'.'))
            );
            for index in 0..CRITTER_FRAMES {
                assert_ne!(
                    frames[index],
                    frames[(index + 1) % CRITTER_FRAMES],
                    "{species:?} {index}"
                );
            }
        }
        assert_ne!(critter(species, false), critter(species, true));
    }
    const { assert!(CRITTER_WIDTH <= crate::sprite::WIDTH) };
}

#[test]
fn given_time_and_place_when_choosing_a_frame_then_walkers_follow_the_road_and_the_imp_the_time() {
    let crab = |x, right| critter_frame(Species::Crab, x, right, 99);
    assert_eq!([0, 2, 3, 23, 24].map(|x| crab(x, true)), [0, 0, 1, 7, 0]);
    // Verso sinistra i passi vanno avanti lo stesso.
    assert_eq!([24, 21, 18].map(|x| crab(x, false)), [0, 1, 2]);
    assert_eq!(crab(-3, true), 7);
    let imp = |time| critter_frame(Species::Imp, 50, true, time);
    assert_eq!([0, 3, 4, 31, 32].map(imp), [0, 0, 1, 7, 0]);
}

#[test]
fn given_symbols_when_reading_them_then_they_count_from_dot_to_at() {
    let values: Vec<u8> = ".19afgzAZ#@!0".bytes().map(symbol).collect();
    assert_eq!(values, [0, 1, 9, 10, 15, 16, 35, 36, 61, 62, 63, 0, 0]);
}

#[test]
fn given_the_ground_when_choosing_variants_then_both_appear_without_a_regular_pattern() {
    let variants: Vec<usize> = (0..20).map(|x| ground_variant(x, 3)).collect();
    assert!(variants.contains(&0) && variants.contains(&1));
    // Non si alternano una sì e una no.
    assert!(variants.windows(2).any(|pair| pair[0] == pair[1]));
    assert_eq!(ground_variant(-7, -2), ground_variant(-7, -2));
}

#[test]
fn given_a_level_when_finding_open_sides_then_only_free_neighbours_count_and_below_is_ground() {
    let level = Level::from_ascii("S..B\n#=..\n##..").unwrap();

    // Fuori dal livello, ai lati, il mondo continua: a sinistra della colonna 0 è solido.
    assert_eq!(open_sides(&level, 0, 1), OPEN_TOP | OPEN_RIGHT);
    assert_eq!(open_sides(&level, 0, 0), 0);
    assert_eq!(open_sides(&level, 1, 0), OPEN_TOP | OPEN_RIGHT);
}

/// Il disegno di un timbro, dove sta e se è girato.
fn placed(stamp: Option<Stamp>) -> Option<(&'static [&'static str], i32, i32, bool)> {
    stamp.map(|stamp| (stamp.rows, stamp.left, stamp.top, stamp.mirrored))
}

#[test]
fn given_a_level_when_stamping_its_tiles_then_each_gets_its_drawing_and_place() {
    let level = Level::from_ascii("S....\n===B.\n#####").unwrap();
    let ground = 16 * ground_variant(0, 0) + usize::from(open_sides(&level, 0, 0));
    let [bridge, bridge_end, ..]: [&[&str]; 4] = drawings::BRIDGES.map(|tile| &tile[..]);

    assert_eq!(
        placed(tile_stamp(&level, 0, 0, true)),
        Some((&drawings::GROUNDS[ground][..], 0, 0, false))
    );
    assert_eq!(
        placed(tile_stamp(&level, 0, 1, true)),
        Some((bridge_end, 0, 0, false))
    );
    assert_eq!(
        placed(tile_stamp(&level, 1, 1, true)),
        Some((bridge, 0, 0, false))
    );
    assert_eq!(
        placed(tile_stamp(&level, 2, 1, true)),
        Some((bridge_end, 0, 0, true))
    );
    // Il letto si disegna a parte.
    assert_eq!(tile_stamp(&level, 3, 1, true), None);
    assert_eq!(tile_stamp(&level, 4, 1, true), None);
}

#[test]
fn given_every_stamp_when_reading_its_words_then_they_are_its_drawing_made_ready() {
    let level = Level::from_ascii("S....\n===B.\n#####").unwrap();
    let stamps = (0..5)
        .flat_map(|x| (0..2).map(move |y| (x, y)))
        .filter_map(|(x, y)| tile_stamp(&level, x, y, true));
    for stamp in stamps {
        for (parity, words) in stamp.words.into_iter().enumerate() {
            // Nei bitplane le caselle cominciano all'inizio di una parola, pari o dispari.
            let start = 16 + TILE * i32::try_from(parity).unwrap() + stamp.left;
            let shift = usize::try_from(start.rem_euclid(16)).unwrap();
            let rows = stamp.rows.len();
            assert_eq!(words.len(), rows * stamp.width);
            for (row, text) in stamp.rows.iter().enumerate() {
                for (column, point) in text.bytes().enumerate() {
                    let source = if stamp.mirrored {
                        text.len() - 1 - column
                    } else {
                        column
                    };
                    let colour = symbol(text.as_bytes()[source]);
                    let bit = shift + column;
                    let word = words[row * stamp.width + bit / 16];
                    let mask = 0x8000 >> (bit % 16);
                    assert_eq!(word[0] & mask != 0, colour != 0, "{point}");
                    for plane in 0..PLANES {
                        assert_eq!(word[1 + plane] & mask != 0, colour >> plane & 1 == 1);
                    }
                }
            }
        }
    }
}

#[test]
fn given_a_colour_when_splitting_it_then_the_high_and_low_nibbles_go_apart() {
    assert_eq!(halves(0x12_3456), (0x135, 0x246));
    assert_eq!(halves(0xFF_FFFF), (0xFFF, 0xFFF));
    assert_eq!(halves(0), (0, 0));
}
