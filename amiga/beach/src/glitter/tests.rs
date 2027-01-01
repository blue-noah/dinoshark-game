use super::*;
use crate::art::{FOREST, MOMENTS};
use crate::backdrop;
use crate::copper::{self, Aim, build};
use crate::planes::Geometry;
use crate::view::Fetch;

const NIGHT: Sky = Sky::Night(0);

#[test]
fn given_the_sea_when_counting_its_colours_then_the_table_has_the_one_that_fills_each_row() {
    let source = backdrop::source(crate::place::Place::Beach);
    let (plane, bytes) = (source.len() / 4, crate::art::BACKGROUND_WIDTH / 8);
    for (row, pen) in PENS.into_iter().enumerate() {
        let start = (BEACH.bands[SEA].row + row) * bytes;
        let mut counts = [0; 16];
        for at in start..start + bytes {
            for bit in 0..8 {
                let colour = (0..4).fold(0, |all, p| {
                    all | usize::from(source[p * plane + at] >> bit & 1) << p
                });
                counts[colour] += 1;
            }
        }
        assert_eq!(counts.iter().max(), Some(&counts[pen]), "riga {row}");
    }
}

#[test]
fn given_the_day_when_the_sun_goes_down_then_the_sea_lights_up_and_then_goes_dark() {
    let at = |x, y| power(Sky::Sun(x, y), 0);
    assert_eq!(at(56, 60), 0);
    assert_eq!(at(150, 60), 0);
    assert!(at(200, 100) > 0 && at(240, 140) > at(200, 100));
    assert_eq!(at(250, BEACH.horizon + 16), 0);
    assert_eq!(power(NIGHT, 0), 0);
    assert_eq!(power(NIGHT, 256), 120);
}

#[test]
fn given_the_stripes_when_shimmering_then_they_stay_on_the_screen_and_narrow_down() {
    for less in 0..=8 {
        for x in 0..=SCREEN_WIDTH {
            for row in 0..PENS.len() {
                let edges = edges(row, x, less);
                assert!(edges.is_sorted() && edges[0] >= 0 && edges[3] <= SCREEN_WIDTH);
                assert!(edges.iter().all(|x| x % 4 == 0));
            }
        }
    }
    let width = |row| edges(row, 160, 0)[2] - edges(row, 160, 0)[1];
    assert!(width(0) > width(PENS.len() - 1));
}

/// Una striscia letta dalla lista: la riga dello schermo, il registro, l'alone, il centro e l'acqua.
type Read = (usize, u16, u32, u32, u32);

/// Le strisce accese nella lista, come le vede il copper.
fn read(words: &[u16], layout: &Layout) -> Vec<Read> {
    let twice = |half: u16| {
        [8, 4, 0].into_iter().fold(0, |all, shift| {
            all << 8 | (u32::from(half >> shift & 0xF) * 0x11)
        })
    };
    let join = |high: u16, low: u16| twice(high) & 0xF0_F0F0 | twice(low) & 0x0F_0F0F;
    (0..GLINTS)
        .filter_map(|index| {
            let at = layout.glint(index);
            let part = &words[at..at + 22];
            let register = part[2];
            if register == copper::register::NO_OP {
                return None;
            }
            for wait in [0, 4, 8, 12] {
                assert_eq!(usize::from(part[wait] >> 8), glint_line(index) + 0x2C);
                assert_eq!((part[wait + 1], part[wait + 2]), (0xFFFE, register));
            }
            // La metà bassa dell'acqua si scrive con il suo `BPLCON3`, che poi torna com'era.
            assert_eq!(part[16], copper::register::BPLCON3);
            assert_eq!(part[17] ^ part[21], 0x200);
            assert_eq!(part[18], register);
            assert_eq!(part[3], part[11]);
            Some((
                glint_line(index),
                register,
                twice(part[3]),
                twice(part[7]),
                join(part[15], part[19]),
            ))
        })
        .collect()
}

/// La lista di un tramonto con lo schermo salito di `lift` righe.
fn sunset(lift: i32) -> (Vec<u16>, Layout) {
    let geometry = Geometry::new(72, 9);
    let (mut words, mut layout) = build(geometry, [0; 8], &BEACH);
    copper::light(
        &mut words,
        &layout,
        &mut copper::Shades::default(),
        MOMENTS[28],
    );
    climb(&mut words, &mut layout, lift);
    (words, layout)
}

fn climb(words: &mut [u16], layout: &mut Layout, lift: i32) {
    let aim = Aim {
        planes: 0,
        front: Fetch::new(0),
        lift,
        background: 0,
        back: backdrop::fetches(&BEACH, 0, 0),
        ground: true,
        water: false,
    };
    copper::aim(words, layout, Geometry::new(72, 9), aim);
}

#[test]
fn given_a_place_without_the_sea_when_the_sun_is_low_then_the_list_does_not_change() {
    let (mut words, layout) = build(Geometry::new(72, 9), [0; 8], &FOREST);
    let before = words.clone();
    let mut glitter = Glitter::default();
    for power in [200, 0] {
        glitter.show(&mut words, &layout, (LOW_SUN, power), 0, Pace::All);
    }
    assert_eq!(words, before);
}

const LOW_SUN: Sky = Sky::Sun(230, 130);

/// Controlla che ogni riga accesa del mare, e solo quelle, abbia la sua striscia.
fn check(words: &[u16], layout: &Layout) {
    let sea = |line: usize| line.checked_sub(SEA_LINE + layout.sea_drop());
    let stripes = read(words, layout);
    let wanted = (0..GLINTS)
        .map(glint_line)
        .filter(|&line| sea(line).is_some_and(|row| row < PENS.len() && is_lit(row)));
    assert!(stripes.iter().map(|stripe| stripe.0).eq(wanted));
    assert!(stripes.len() > 5);
    for (line, register, rim, core, water) in stripes {
        let pen = PENS[sea(line).unwrap()];
        assert_eq!(usize::from(register), 0x180 + 2 * (16 + pen));
        assert_eq!(water, layout.colour(words, SEA, pen), "riga {line}");
        assert!(water & 0xF0_F0F0 != core & 0xF0_F0F0 && rim != core);
    }
}

#[test]
fn given_a_sunset_when_drawing_then_every_stripe_puts_the_water_back() {
    for lift in [0, 13, 32] {
        for pace in [Pace::Turns, Pace::All] {
            let (mut words, layout) = sunset(lift);
            let mut glitter = Glitter::default();
            // Sull'A1200 di serie le righe arrivano a turno.
            for frame in 0..if pace == Pace::All { 1 } else { 9 } {
                glitter.show(&mut words, &layout, (LOW_SUN, 200), frame, pace);
            }
            check(&words, &layout);

            glitter.show(&mut words, &layout, (Sky::Sun(100, 60), 0), 9, pace);
            assert_eq!(read(&words, &layout), []);
        }
    }
}

#[test]
fn given_the_stripes_when_the_screen_climbs_then_they_all_follow_the_sea_at_once() {
    let (mut words, mut layout) = sunset(0);
    let mut glitter = Glitter::default();
    for frame in 0..9 {
        glitter.show(&mut words, &layout, (LOW_SUN, 200), frame, Pace::Turns);
    }
    for lift in [1, 5, 32, 0] {
        climb(&mut words, &mut layout, lift);
        glitter.show(&mut words, &layout, (LOW_SUN, 200), 8, Pace::Wait);
        check(&words, &layout);
    }
}

#[test]
fn given_the_stock_machine_when_drawing_a_frame_then_few_rows_change() {
    let (mut words, layout) = sunset(0);
    let mut glitter = Glitter::default();
    for frame in 0..40 {
        let before = read(&words, &layout);
        glitter.show(&mut words, &layout, (LOW_SUN, 200), frame, Pace::Turns);
        let after = read(&words, &layout);
        assert!(after.iter().filter(|row| !before.contains(row)).count() <= TURN);
    }
}
