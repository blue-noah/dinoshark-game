use super::*;
use crate::art::{MOMENTS, drawings};
use crate::copper::{self, build};
use crate::planes::Geometry;

/// Il colore a 24 bit scritto nel posto `at` della riga `row`: 0 il blu, 1 i raggi, 2 il riflesso.
fn written(words: &[u16], layout: &Layout, row: usize, at: usize) -> u32 {
    let place = layout.pool_line(row) + 2 * at;
    [8, 4, 0].into_iter().fold(0, |out, shift| {
        let high = u32::from(words[place] >> shift & 0xF);
        let low = u32::from(words[place + HALF] >> shift & 0xF);
        out << 8 | high << 4 | low
    })
}

fn beach() -> Level {
    Level::from_ascii(crate::LEVEL).unwrap()
}

/// Una lista con l'acqua del momento `moment` e lo schermo salito di `lift`.
fn shown(moment: usize, lift: i32) -> (Vec<u16>, Layout) {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, moment);
    pool.show(&mut words, &layout, (lift, true), Some(0));
    (words, layout)
}

/// La terra scritta nella lista con la luce di `moment` e lo schermo salito di `lift`.
fn soil(words: &[u16], layout: &Layout) -> Vec<u32> {
    (0..LINES)
        .map(|row| written(words, layout, row, TO_EARTH / 2))
        .collect()
}

#[test]
fn given_the_ground_when_going_down_then_it_starts_as_the_platforms_and_gets_darker() {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, 16);
    for _ in 0..2 {
        pool.show_earth(&mut words, &layout, 0);
    }
    let plain = tint(SCENERY_COLORS[EARTH - 1], MOMENTS[16].light);
    let still = soil(&words, &layout);
    assert_eq!(still[0], plain);
    assert!(still.is_sorted_by(|above, below| above >> 16 >= below >> 16));
    assert!(still[LINES - 1] >> 16 < plain >> 16);

    // Se lo schermo sale la terra scende con il livello, in due quadri.
    for _ in 0..2 {
        pool.show_earth(&mut words, &layout, 32);
    }
    let risen = soil(&words, &layout);
    assert!(risen[..28].iter().all(|colour| *colour == plain));
    assert_eq!(risen[32..], still[..LINES - 32]);

    // Poi non si scrive più, finché non cambia la luce.
    words.fill(0);
    pool.show_earth(&mut words, &layout, 32);
    assert!(words.iter().all(|word| *word == 0));
    for _ in 0..BUCKETS {
        pool.light(&MOMENTS, 30);
        pool.show_earth(&mut words, &layout, 32);
        assert!(words.iter().all(|word| *word == 0));
    }
    pool.light(&MOMENTS, 30);
    // La luce nuova arriva in due metà, non a strisce.
    for half in [1, 0] {
        pool.show_earth(&mut words, &layout, 32);
        for row in 0..LINES {
            let written = words[layout.pool_line(row) + TO_EARTH] != 0;
            assert_eq!(written, half == 0 || row >= LINES / 2, "riga {row}");
        }
    }
}

#[test]
fn given_the_list_when_finding_a_line_of_water_then_its_three_colours_are_there() {
    let (words, layout) = shown(0, 0);
    for row in 0..LINES {
        let at = layout.pool_line(row);
        let pens = [WATER, RAY, GLINTS[row % 3]];
        for (index, pen) in pens.into_iter().enumerate() {
            let register = copper::register::COLOR00 + 2 * u16::try_from(pen).unwrap();
            assert_eq!(words[at + 2 * index - 1], register, "riga {row}");
            assert_eq!(words[at + HALF + 2 * index - 1], register, "riga {row}");
        }
    }
}

#[test]
fn given_the_scenery_when_looking_for_the_water_colours_then_only_the_water_uses_them() {
    let pens = [WATER, RAY, GLINTS[0], GLINTS[1], GLINTS[2]];
    let drawn = |rows: &[&str]| {
        rows.iter()
            .flat_map(|row| row.chars())
            .filter_map(|c| c.to_digit(16))
            .any(|pen| pens.contains(&(pen as usize)))
    };
    assert!(drawings::GROUNDS.iter().all(|ground| !drawn(*ground)));
    // I ponti sulle buche hanno dei colori loro; le fasce usano quello che la terra non usa.
    assert!(drawings::BRIDGES[2..].iter().all(|bridge| !drawn(*bridge)));
    let bow = |rows: &[&str]| rows.iter().any(|row| row.contains('c'));
    assert!(!drawings::GROUNDS.iter().any(|ground| bow(*ground)));
    assert!(bow(drawings::BRIDGES[2]));
}

#[test]
fn given_the_screen_going_up_when_showing_the_water_then_it_follows_and_above_it_is_the_scenery() {
    for lift in [0, 9, 32] {
        let (words, layout) = shown(16, lift);
        for row in 0..LINES {
            let depth = i32::try_from(FIRST + row).unwrap() - TOP - lift;
            let water = written(&words, &layout, row, 0);
            let scenery = tint(SCENERY_COLORS[WATER - 1], MOMENTS[16].light);
            assert_eq!(water == scenery, depth < 7, "riga {row}, salito di {lift}");
            if depth < 8 {
                let pen = GLINTS[row % 3];
                let scenery = tint(SCENERY_COLORS[pen - 1], MOMENTS[16].light);
                assert_eq!(written(&words, &layout, row, 2), scenery, "riga {row}");
            }
        }
    }
}

#[test]
fn given_the_water_when_going_down_then_it_gets_darker_and_the_rays_fade() {
    let light = |colour: u32| (colour >> 16) + (colour >> 8 & 0xFF) + (colour & 0xFF);
    assert!(
        NOON[SURFACE..]
            .windows(2)
            .all(|pair| light(pair[0][0]) > light(pair[1][0]))
    );
    assert_ne!(NOON[20][1], NOON[20][0]);
    assert_eq!(NOON[DEPTHS - 1][1], NOON[DEPTHS - 1][0]);
}

#[test]
fn given_a_new_light_when_changing_a_bit_at_a_time_then_it_ends_as_if_done_at_once() {
    let mut slow = Pool::new(&beach());
    slow.light(&MOMENTS, 3);
    for _ in 0..=BUCKETS {
        assert_eq!(slow.moment, Some(3));
        slow.light(&MOMENTS, 30);
    }
    let mut fast = Pool::new(&beach());
    fast.light(&MOMENTS, 30);
    assert_eq!(slow.moment, Some(30));
    assert_eq!(slow.shades, fast.shades);
    assert_eq!(slow.glints, fast.glints);
    assert_eq!(slow.soil, fast.soil);
}

#[test]
fn given_a_few_frames_when_the_water_moves_then_every_line_is_renewed_and_the_glints_take_turns() {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, 16);
    let mut brightest = [0; 3];
    for frame in 0..72 {
        pool.show(&mut words, &layout, (0, true), Some(frame));
        for (pen, best) in brightest.iter_mut().enumerate() {
            let row = 24 + pen;
            let now = written(&words, &layout, row, 2) & 0xFF_0000;
            *best = now.max(*best);
        }
        // Quando un riflesso è acceso del tutto gli altri due non lo sono.
        let full = (0..3)
            .filter(|pen| written(&words, &layout, 24 + pen, 2) >> 16 > 170)
            .count();
        assert!(full <= 2, "quadro {frame}");
    }
    assert!(
        brightest.iter().all(|best| best >> 16 > 150),
        "{brightest:x?}"
    );
}

#[test]
fn given_the_level_when_scrolling_then_the_water_counts_only_while_a_pit_is_on_the_screen() {
    let level = Level::from_ascii(&format!(
        "S{}\n{}..{}",
        ".".repeat(39),
        "#".repeat(20),
        "#".repeat(18)
    ));
    let pool = Pool::new(&level.unwrap());
    let side = FINE * TILE;
    assert!(!pool.in_view(side * 10));
    assert!(pool.in_view(side * 10 + 1));
    assert!(pool.in_view(side * 22 - 1));
    assert!(!pool.in_view(side * 22));
}

#[test]
fn given_the_water_out_of_sight_when_showing_it_then_the_list_waits_until_it_is_back() {
    let (mut words, layout) = shown(0, 0);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, 30);
    let before = words.clone();
    pool.show(&mut words, &layout, (0, false), Some(1));
    assert_eq!(words, before);
    pool.show(&mut words, &layout, (0, true), Some(2));
    for row in 0..LINES {
        let at = layout.pool_line(row);
        assert_ne!(
            words[at + 2..=at + HALF + 2],
            before[at + 2..=at + HALF + 2],
            "riga {row}"
        );
    }
}

#[test]
fn given_still_waves_when_the_screen_or_the_light_change_then_the_list_ends_as_written_at_once() {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, 0);
    for (moment, lift) in [(0, 0), (0, 9), (16, 9), (16, 0)] {
        for _ in 0..BUCKETS + ROUND + 2 {
            pool.light(&MOMENTS, moment);
            pool.show(&mut words, &layout, (lift, true), None);
        }
        let (fresh, _) = shown(moment, lift);
        assert!(words == fresh, "momento {moment}, salito di {lift}");
        // Poi non si scrive più niente.
        words.fill(0);
        pool.show(&mut words, &layout, (lift, true), None);
        assert!(words.iter().all(|word| *word == 0));
        words = fresh;
    }
}

#[test]
fn given_a_bridge_over_a_pit_when_drawing_it_then_each_band_has_its_colour() {
    for lift in [0, 32] {
        let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
        let mut pool = Pool::new(&beach());
        pool.light(&MOMENTS, 0);
        pool.show_earth(&mut words, &layout, lift);
        pool.show_earth(&mut words, &layout, lift);
        let bow = |row: usize| {
            let at = layout.pool_line(row) + TO_BOW;
            (words[at], words[at + HALF])
        };
        let plain = |pen: usize| halves(tint(SCENERY_COLORS[pen - 1], MOMENTS[0].light));
        let top = usize::try_from(TOP + lift).unwrap();
        for (row, colour) in drawings::BRIDGES[0].iter().enumerate().take(22).skip(4) {
            let band = colour.bytes().next().map(crate::art::symbol).unwrap();
            assert_eq!(
                bow(top + row - FIRST),
                plain(usize::from(band)),
                "riga {row}"
            );
        }
        // Fuori dal ponte resta il colore dello scenario.
        assert_eq!(bow(LINES - 1), plain(BOW));
    }
}

#[test]
fn given_a_screen_going_up_and_down_when_drawing_a_bridge_then_its_bands_move_with_it_at_once() {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    let mut pool = Pool::new(&beach());
    pool.light(&MOMENTS, 0);
    pool.show_earth(&mut words, &layout, 0);
    pool.show_earth(&mut words, &layout, 0);
    for lift in [3, 9, 17, 40, 31, 12, 0] {
        pool.show_earth(&mut words, &layout, lift);
        let top = usize::try_from(TOP + lift).unwrap();
        for row in 0..LINES {
            let at = layout.pool_line(row) + TO_BOW;
            let wanted = pool.bows[(FIRST + row).saturating_sub(top).min(DEPTHS - 1)];
            let name = format!("riga {row}, schermo salito di {lift}");
            assert_eq!([words[at], words[at + HALF]], wanted, "{name}");
        }
    }
}

#[test]
fn given_no_bridge_over_the_pits_when_lighting_then_the_colour_of_the_bands_never_changes() {
    let mut pool = Pool::new(&beach().open_pits());
    pool.light(&MOMENTS, 0);
    assert!(pool.bows.iter().all(|colour| *colour == pool.bows[0]));
}

#[test]
fn given_any_start_and_step_when_running_down_the_water_then_every_line_is_where_it_should_be() {
    let (_, layout) = build(Geometry::new(72, 9), [0; 8], &crate::art::BEACH);
    for step in 2..=3 {
        for first in 0..step {
            let mut seen = Vec::new();
            for (rows, mut at) in layout.pool_runs(first, step) {
                for row in rows.step_by(step) {
                    assert_eq!(at, layout.pool_line(row), "riga {row}");
                    seen.push(row);
                    at += step * POOL_STEP;
                }
            }
            assert!(seen.into_iter().eq((first..LINES).step_by(step)));
        }
    }
}
