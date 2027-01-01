use alloc::vec;

use super::*;
use crate::art::{BACKCLOTHS, BEACH, FOREST, MOMENTS};
use crate::light;

const NOON: Fixed = Fixed::from_raw(Fixed::ONE.raw() / 4);

/// Come [`Heaven::show`], con il terreno scorso di `ground` quarti di punto al quadro `frames`.
fn show(heaven: &mut Heaven, planes: &mut [u32], sky: Sky, ground: i32, frames: u32) {
    heaven.show(
        planes,
        (sky, 0),
        &backdrop::fetches(&BEACH, ground, frames),
        0,
    );
}

fn sky() -> Vec<u32> {
    vec![0; LONGS]
}

/// Uno sfondo vuoto e il suo cielo.
fn start() -> (Vec<u32>, Heaven) {
    let planes = sky();
    let heaven = Heaven::new(&BEACH, &planes);
    (planes, heaven)
}

/// Il colore del punto `x` della riga `row` dei bitplane.
fn colour(planes: &[u32], x: usize, row: usize) -> usize {
    (0..PLANES).fold(0, |colour, plane| {
        let long = planes[plane * PLANE_LONGS + row * ROW_LONGS + x / 32];
        colour | usize::from(long << (x % 32) & 0x8000_0000 != 0) << plane
    })
}

fn count(planes: &[u32], wanted: usize) -> usize {
    (0..backdrop::PLANE_BYTES / ROW_BYTES)
        .flat_map(|row| (0..8 * ROW_BYTES).map(move |x| (x, row)))
        .filter(|&(x, row)| colour(planes, x, row) == wanted)
        .count()
}

fn points(rows: &[&str], tone: char) -> usize {
    rows.iter()
        .flat_map(|row| row.chars())
        .filter(|point| *point == tone)
        .count()
}

#[test]
fn given_the_shapes_when_reading_them_then_every_row_fits_one_word() {
    for row in SUN.iter().flatten().chain(MOON.iter().flatten()) {
        assert!(row.len() <= 32 && row.chars().all(|point| ".12".contains(point)));
    }
}

#[test]
fn given_an_empty_sky_when_the_sun_is_high_then_it_is_all_there() {
    let (mut planes, mut heaven) = start();
    show(
        &mut heaven,
        &mut planes,
        Sky::of_day(&BEACH, NOON, 0, false, 0),
        0,
        0,
    );
    assert_eq!(count(&planes, DISC), points(&SUN[0], '2'));
    assert_eq!(count(&planes, RIM), points(&SUN[0], '1'));
}

#[test]
fn given_a_cloud_when_the_sun_passes_behind_then_the_cloud_never_changes() {
    let mut planes = sky();
    // Una nuvola a strisce, di colore 5, su tutto lo sfondo.
    for plane in [0, 2] {
        planes[plane * PLANE_LONGS..][..PLANE_LONGS].fill(0x00FF_0F0F);
    }
    let before = planes.clone();
    let mut heaven = Heaven::new(&BEACH, &planes);
    for frames in 0..200 {
        let ground = i32::try_from(frames).unwrap() * 16;
        let progress = Fixed::from_raw(Fixed::ONE.raw() / 200 * i32::try_from(frames).unwrap());
        let sky = Sky::of_day(&BEACH, progress, 0, false, frames);
        show(&mut heaven, &mut planes, sky, ground, frames);
        for (now, then) in planes.iter().zip(&before).take(PLANE_LONGS) {
            assert_eq!(now & 0x00FF_0F0F, then & 0x00FF_0F0F);
        }
    }
    // Fuori dallo schermo non resta niente: la notte cancella il sole.
    show(&mut heaven, &mut planes, Sky::Sun(100, 900), 0, 0);
    assert_eq!(planes, before);
}

#[test]
fn given_a_scrolling_sky_when_showing_the_sun_then_it_stays_still_on_the_screen() {
    let (mut planes, mut heaven) = start();
    let left = |planes: &[u32], ground, frames| {
        let place = Place::new(&BEACH.bands, &backdrop::fetches(&BEACH, ground, frames), 0);
        let row = usize::try_from(60 + place.row(0)).unwrap();
        let first = (0..8 * ROW_BYTES)
            .find(|&x| colour(planes, x, row) != 0)
            .unwrap();
        i32::try_from(first).unwrap() - place.left[0]
    };
    for (ground, frames) in [(0, 0), (4000, 0), (4000, 1000), (9000, 7000)] {
        show(&mut heaven, &mut planes, Sky::Sun(100, 60), ground, frames);
        // La riga in mezzo al sole, e il suo primo punto.
        let edge = SUN[0][SUN[0].len() / 2].find(|point| point != '.').unwrap();
        assert_eq!(
            left(&planes, ground, frames),
            100 - 16 + i32::try_from(edge).unwrap()
        );
    }
}

#[test]
fn given_the_day_when_it_passes_then_the_sun_rises_and_sets_on_the_horizon() {
    for cloth in BACKCLOTHS {
        let y = |progress: i32| {
            let progress = Fixed::from_raw(progress << 8);
            match Sky::of_day(cloth, progress, 0, false, 0) {
                Sky::Sun(x, y) => (x, y),
                Sky::Night(_) | Sky::Empty => unreachable!(),
            }
        };
        assert_eq!(y(0).0, FROM);
        assert_eq!(y(256), (TO, cloth.horizon));
        // Al più alto sta tutto sullo schermo, anche con l'alone.
        let highest = (0..=256).map(|progress| y(progress).1).min().unwrap();
        assert!((20..60).contains(&highest), "{highest}");
        // Da lì scende sempre.
        assert!((80..256).all(|progress| y(progress + 1).1 >= y(progress).1));
    }
}

#[test]
fn given_the_forest_when_the_night_begins_then_the_sun_is_behind_the_trees() {
    let mut planes = sky();
    let mut heaven = Heaven::new(&FOREST, &planes);
    let sun = Sky::of_day(&FOREST, Fixed::ONE, SET, false, 0);
    heaven.show(&mut planes, (sun, 0), &backdrop::fetches(&FOREST, 0, 0), 0);
    assert_eq!(count(&planes, DISC) + count(&planes, RIM), 0);
}

#[test]
fn given_the_sun_on_the_horizon_when_drawing_then_the_sea_hides_the_lower_half() {
    let (mut planes, mut heaven) = start();
    show(
        &mut heaven,
        &mut planes,
        Sky::of_day(&BEACH, Fixed::ONE, 0, false, 0),
        0,
        0,
    );
    let upper = &SUN[0][..SUN[0].len() / 2];
    assert_eq!(count(&planes, DISC), points(upper, '2'));
    assert_eq!(count(&planes, RIM), points(upper, '1'));
    show(
        &mut heaven,
        &mut planes,
        Sky::of_day(&BEACH, Fixed::ONE, SET, false, 0),
        0,
        0,
    );
    assert_eq!(count(&planes, DISC) + count(&planes, RIM), 0);
}

#[test]
fn given_the_sun_has_set_when_the_moon_colours_come_then_it_is_already_gone() {
    // I colori della luna arrivano dopo che il sole è sceso tutto.
    let first =
        (1..light::NIGHT_FALL).find(|&night| light::moment(Fixed::ONE, night) >= light::MOONRISE);
    assert!(first.unwrap() > SET);
}

#[test]
fn given_a_dark_sky_when_drawing_then_the_moon_shines_and_every_star_takes_its_turn() {
    let mut missing = vec![false; STARS.len()];
    for turn in 0..u32::try_from(STARS.len()).unwrap() {
        let Sky::Night(star) = Sky::of_day(&BEACH, Fixed::ONE, 90, true, turn * TWINKLE) else {
            panic!("è notte");
        };
        missing[star] = true;
    }
    assert!(missing.into_iter().all(|seen| seen));
    let (mut planes, mut heaven) = start();
    show(&mut heaven, &mut planes, Sky::Night(1), 0, 0);
    assert_eq!(count(&planes, DISC), points(&MOON[0], '2'));
    let big = STARS.len().div_ceil(BIG);
    assert_eq!(count(&planes, STAR), 5 * big + STARS.len() - big - 1);
}

#[test]
fn given_the_stars_when_placing_them_then_they_are_above_the_hills_and_off_the_moon() {
    let (left, top) = MOON_PLACE;
    for (x, y) in STARS {
        assert!((2..86).contains(&y) && (2..318).contains(&x));
        assert!(!((left - 3..left + 29).contains(&x) && (top - 3..top + 31).contains(&y)));
    }
}

#[test]
fn given_the_backdrop_when_drawn_then_it_leaves_the_heaven_colours_alone() {
    for place in crate::place::Place::ALL {
        leaves_heaven_alone(backdrop::source(place), &place.backcloth().bands);
    }
}

fn leaves_heaven_alone(source: &[u8], bands: &[Band]) {
    let plane = source.len() / PLANES;
    let row_bytes = crate::art::BACKGROUND_WIDTH / 8;
    for (band, heavenly) in [(0, &[STAR, RIM, DISC][..]), (1, &[RIM, DISC])] {
        for at in bands[band].row * row_bytes..bands[band + 1].row * row_bytes {
            for bit in 0..8 {
                let colour = (0..PLANES).fold(0, |all, p| {
                    all | usize::from(source[p * plane + at] >> bit & 1) << p
                });
                assert!(
                    !heavenly.contains(&colour),
                    "la fascia {band} usa il colore {colour}"
                );
            }
        }
    }
}

#[test]
fn given_the_dawn_when_the_moon_leaves_then_it_has_the_colour_of_the_sky() {
    let middle = light::dawn(SUNRISE);
    assert_eq!((middle.disc, middle.rim), (middle.star, middle.star));
    assert_eq!(light::dawn(DAWN_STEPS), MOMENTS[0]);
    assert!(matches!(Sky::of_dawn(&BEACH, SUNRISE, 0), Sky::Night(_)));
    assert!(matches!(Sky::of_dawn(&BEACH, SUNRISE + 1, 0), Sky::Sun(..)));
}

#[test]
fn given_any_path_when_the_sky_moves_then_it_is_as_if_drawn_from_scratch() {
    // Uno sfondo con una nuvola che si ripete come quello vero.
    let mut clean = sky();
    for row in 40..150 {
        for column in 0..ROW_LONGS {
            if (column + 16 - MARGIN) % CLEAR_LONGS % 3 == 0 {
                clean[row * ROW_LONGS + column] = 0x0FF0_F00F;
            }
        }
    }
    let mut planes = clean.clone();
    let mut heaven = Heaven::new(&BEACH, &clean);
    for step in 0..600_i32 {
        let frames = step.unsigned_abs();
        let (ground, lift) = (step * 19, (step / 3 % 64 - 32).abs());
        let back = backdrop::fetches(&BEACH, ground, frames);
        let progress = Fixed::from_raw(Fixed::ONE.raw() / 400 * step.min(400));
        let sky = Sky::of_day(
            &BEACH,
            progress,
            frames.saturating_sub(400),
            step > 440,
            frames,
        );
        let face = face(sky, frames, 7);
        heaven.show(&mut planes, (sky, face), &back, lift);
        let mut fresh = clean.clone();
        Heaven::new(&BEACH, &clean).show(&mut fresh, (sky, face), &back, lift);
        assert!(planes == fresh, "passo {step}: {sky:?}");
    }
}

#[test]
fn given_the_sky_switched_off_and_on_when_showing_then_it_empties_and_fills_again() {
    for sky in [Sky::of_day(&BEACH, NOON, 0, false, 0), Sky::Night(3)] {
        let (mut planes, mut heaven) = start();
        let back = backdrop::fetches(&BEACH, 0, 0);
        assert!(!heaven.show(&mut planes, (Sky::Empty, 0), &back, 0));
        assert!(heaven.show(&mut planes, (sky, 0), &back, 0));
        let full = planes.clone();
        assert!(heaven.show(&mut planes, (Sky::Empty, 0), &back, 0));
        assert!(planes.iter().all(|long| *long == 0));
        // Spento, lo schermo che scorre non gli costa niente.
        assert!(!heaven.show(
            &mut planes,
            (Sky::Empty, 0),
            &backdrop::fetches(&BEACH, 900, 9),
            4
        ));
        assert!(heaven.show(&mut planes, (sky, 0), &back, 0));
        assert_eq!(planes, full);
    }
}

#[test]
fn given_the_sun_when_the_screen_climbs_and_scrolls_then_nothing_is_left_behind() {
    let clean = sky();
    let (mut planes, mut heaven) = start();
    // Salti brevi e lunghi, a ogni altezza del sole, anche a cavallo dell'orizzonte.
    for step in 0..240_u32 {
        let way = i32::try_from(step).unwrap();
        let progress = Fixed::from_raw(way * Fixed::ONE.raw() / 200).min(Fixed::ONE);
        let sun = Sky::of_day(&BEACH, progress, step.saturating_sub(200), false, step);
        let lift = [0, 3, 9, 20, 34, 41, 30, 12][(step / 2 % 8) as usize];
        let back = backdrop::fetches(&BEACH, way * 13, step);
        let face = face(sun, step, 3);
        heaven.show(&mut planes, (sun, face), &back, lift);
        let mut fresh = clean.clone();
        Heaven::new(&BEACH, &clean).show(&mut fresh, (sun, face), &back, lift);
        assert!(planes == fresh, "quadro {step}");
    }
}

#[test]
fn given_the_hours_when_they_pass_then_the_sun_turns_and_winks_and_the_moon_breathes() {
    let seen = |sky, pace| {
        let mut faces: Vec<usize> = (0..2000).map(|frames| face(sky, frames, pace)).collect();
        faces.sort_unstable();
        faces.dedup();
        faces
    };
    for pace in [1, 24] {
        assert_eq!(
            seen(Sky::Sun(100, 60), pace),
            (0..SUN.len()).collect::<Vec<_>>()
        );
    }
    assert_eq!(seen(Sky::Night(0), 1), (0..MOON.len()).collect::<Vec<_>>());
    assert_eq!(seen(Sky::Empty, 1), [0]);
    // I quadri sono tutti diversi, ma il bordo della luna non si muove.
    assert!((1..SUN.len()).all(|at| SUN[at] != SUN[at - 1]));
    let edge = |moon: &[&str]| points(moon, '.');
    assert_eq!(edge(&MOON[0]), edge(&MOON[1]));
}
