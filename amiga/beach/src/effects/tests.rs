use dinoshark_core::{Difficulty, Event, Horizontal, Intent, Tuning};

use super::*;
use crate::LEVEL;
use crate::pilot::Pilot;
use crate::view::fine_point;

fn pair(effect: Effect) -> Vec<u16> {
    vec![0; 2 * sprite::words(effect.rows())]
}

/// Il colore del punto `(x, y)` di una coppia agganciata.
fn colour_at(pair: &[u16], rows: usize, x: usize, y: usize) -> u8 {
    (0..4).fold(0, |colour, plane| {
        let start = plane / 2 * sprite::words(rows) + sprite::CONTROL_WORDS;
        let word = pair[start + y * sprite::ROW_WORDS + 4 * (plane % 2) + x / 16];
        colour | u8::try_from(word >> (15 - x % 16) & 1).unwrap() << plane
    })
}

fn colours(pair: &[u16], rows: usize) -> Vec<u8> {
    let mut all: Vec<u8> = (0..rows * sprite::WIDTH)
        .map(|at| colour_at(pair, rows, at % sprite::WIDTH, at / sprite::WIDTH))
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

#[test]
fn given_every_effect_when_writing_it_then_its_drawing_stays_clear_of_the_control_words() {
    for effect in Effect::ALL.into_iter().skip(1) {
        for frame in 0..effect.frames() {
            let mut pair = pair(effect);
            effect.write(&mut pair, frame);

            let rows = effect.rows();
            assert!(colours(&pair, rows).contains(&3), "{effect:?} {frame}");
            for piece in pair.chunks(sprite::words(rows)) {
                assert_eq!(piece[..sprite::CONTROL_WORDS], [0; 8]);
                assert_eq!(piece[piece.len() - sprite::CONTROL_WORDS..], [0; 8]);
            }
        }
    }
}

#[test]
fn given_a_colour_when_dyeing_the_stars_then_only_the_outline_and_the_heart_keep_theirs() {
    for frame in 0..Effect::Burst.frames() {
        let mut pair = pair(Effect::Burst);
        // Un colore dopo l'altro sullo stesso disegno: di quello prima non resta niente.
        for (colour, dye_colour) in [
            (Rainbow::Red, 7),
            (Rainbow::Orange, 9),
            (Rainbow::Yellow, 10),
            (Rainbow::Green, 15),
            (Rainbow::Blue, 4),
            (Rainbow::Violet, 6),
        ] {
            dye(&mut pair, frame, colour);
            let mut found = colours(&pair, Effect::Burst.rows());
            found.retain(|colour| ![0, 1, 3].contains(colour));
            assert_eq!(found, [dye_colour], "{frame}");
        }
    }
}

/// Dove sono i piedi del dinoshark, `x` in quarti di punto.
fn feet(simulation: &Simulation) -> (i32, i32) {
    fine_point(simulation.dinoshark().position)
}

fn day() -> Simulation {
    let difficulty = Difficulty::Normal;
    let level = difficulty.level(Level::from_ascii(LEVEL).unwrap());
    Simulation::new(level, difficulty.tuning())
}

#[test]
fn given_a_meal_when_time_passes_then_every_frame_of_the_stars_is_dyed_before_it_is_shown() {
    let simulation = day();
    let mut effects = Effects::default();
    let mut ready = Vec::new();
    effects.eat(true, Rainbow::Red);
    let mut shown = Vec::new();

    for _ in 0..40 {
        effects.step();
        ready.extend(effects.dyeing().map(|(frame, _)| frame));
        let [_, _, burst] = effects.day(feet(&simulation));
        if let Some(burst) = burst {
            assert!(ready.contains(&burst.frame), "{}", burst.frame);
            shown.push(burst.frame);
        }
    }

    shown.dedup();
    assert_eq!(shown, [0, 1, 2, 3, 4]);
    assert_eq!(ready, [0, 1, 2, 3, 4]);
}

#[test]
fn given_a_fall_when_the_dinoshark_enters_the_water_then_it_splashes_sinks_and_comes_back_in_a_bubble()
 {
    let mut simulation = day();
    let mut effects = Effects::new(simulation.level());
    let (mut splashes, mut hidden, mut before) = (0, 0, false);
    let mut rescued = None;

    for tick in 0..2000 {
        // Corre a destra senza mai saltare: finisce in una buca.
        let events = simulation.step(Intent::new(Horizontal::Right, false));
        if events.contains(&Event::FellInPit) {
            effects.rescue();
            rescued = Some(tick);
            break;
        }
        effects.watch(simulation.dinoshark());
        let [bubble, splash, _] = effects.day(feet(&simulation));
        assert_eq!(bubble, None);
        splashes += u32::from(splash.is_some() && !before);
        before = splash.is_some();
        hidden += u32::from(!effects.visible(&simulation));
        effects.step();
    }

    assert!(rescued.is_some());
    assert_eq!(splashes, 1);
    // Sotto la superficie sparisce per un po', e poi torna nella bolla, che alla fine scoppia.
    assert!(hidden > 5, "{hidden}");
    assert!(effects.visible(&simulation));
    let mut frames = Vec::new();
    while let [Some(bubble), ..] = effects.day(feet(&simulation)) {
        frames.push(bubble.frame);
        effects.step();
    }
    assert_eq!(frames.len(), 44);
    assert_eq!((frames[0], frames[43]), (0, 2));

    effects.reset();
    assert_eq!(effects.day(feet(&simulation)), [None; 3]);
}

#[test]
fn given_a_push_when_the_dinoshark_is_shielded_then_it_blinks_and_then_stays() {
    let level = Level::from_ascii("S..G....\n########").unwrap();
    let mut simulation = Simulation::new(level, Tuning::default());
    let effects = Effects::default();
    let mut seen = Vec::new();

    for _ in 0..400 {
        let pushed = simulation
            .step(Intent::new(Horizontal::Right, false))
            .contains(&Event::Pushed);
        if pushed || !seen.is_empty() {
            seen.push(effects.visible(&simulation));
        }
        if seen.len() == 70 {
            break;
        }
    }

    let hidden = seen.iter().filter(|visible| !**visible).count();
    assert_eq!(seen.len(), 70);
    assert!((30..=40).contains(&hidden), "{hidden}");
}

#[test]
fn given_the_night_when_it_goes_on_then_the_dinoshark_hops_in_and_the_cap_and_the_dreams_follow() {
    let from = (100 * FINE, 192);
    let Night::Hop(pose, start) = night(0, (5, 1), from) else {
        panic!("all'inizio salta");
    };
    assert_eq!((pose, start), (Pose::Jump, from));
    let Night::Hop(pose, end) = night(HOP - 1, (5, 1), from) else {
        panic!("salta ancora");
    };
    assert_eq!(pose, Pose::Fall);
    // L'angolo del letto: comincia 8 punti prima della sua casella e sale di una casella e mezza.
    let corner = (5 * TILE - 8, crate::SCREEN_HEIGHT - TILE - 48);
    let landing = (corner.0 + LANDING.0, corner.1 + LANDING.1);
    assert!((end.0 - FINE * landing.0).abs() <= 4 * FINE && (end.1 - landing.1).abs() <= 8);

    let mut lowest = i32::MAX;
    for time in HOP..400 {
        let Night::Asleep(asleep, [cap, dream]) = night(time, (5, 1), from) else {
            panic!("dorme");
        };
        assert_eq!(asleep.place, (FINE * corner.0, corner.1 + 1));
        assert_eq!(cap.is_some(), time >= CAP_FROM);
        assert_eq!(dream.is_some(), time >= DREAM_FROM);
        if let Some(cap) = cap {
            // Non entra mai nella testa, che col respiro scende di un punto.
            let above = corner.1 + CAP.1 + i32::try_from(asleep.frame).unwrap() - cap.place.1;
            assert!((0..=28).contains(&above), "{time}: {above}");
            lowest = lowest.min(above);
        }
        for scene in [Some(asleep), cap, dream].into_iter().flatten() {
            assert!(scene.frame < scene.effect.frames());
        }
    }
    assert_eq!(lowest, 0);
}

#[test]
fn given_the_beach_when_the_pilot_plays_a_day_then_every_effect_finds_a_free_pair() {
    let mut simulation = day();
    let mut effects = Effects::new(simulation.level());
    let mut pilot = Pilot::default();
    let (mut wanted, mut crowded) = (0, 0);

    while !simulation.day_over() {
        let intent = pilot.intent(&simulation);
        for event in simulation.step(intent) {
            if let Event::Ate(food) = event {
                effects.eat(true, food.color());
            }
        }
        effects.step();
        let scenes = effects.day(feet(&simulation));
        let scenes = scenes.iter().flatten().count();
        let (x, _) = feet(&simulation);
        let scroll = crate::view::camera(x, simulation.level().width());
        let critters = simulation.critters().iter().filter(|critter| {
            let (x, _) = fine_point(critter.position);
            (-16 * FINE..(crate::SCREEN_WIDTH + 16) * FINE).contains(&(x - scroll))
        });
        wanted += scenes;
        crowded += scenes.saturating_sub(3 - critters.count().min(3));
    }

    assert!(wanted > 100, "{wanted}");
    assert!(crowded * 10 < wanted, "{crowded} su {wanted}");
}

#[test]
fn given_the_dinoshark_beside_a_food_when_it_eats_then_the_bites_start_on_its_side() {
    assert!(from_left(Fixed::from_int(4), 4));
    assert!(!from_left(Fixed::from_int(5), 4));
}

#[test]
fn given_the_stars_when_the_dinoshark_runs_then_they_follow_it_a_little_and_then_stay_behind() {
    let mut simulation = day();
    let mut effects = Effects::default();
    effects.eat(true, Rainbow::Blue);
    let mut offsets = Vec::new();
    let mut places = Vec::new();

    for _ in 0..19 {
        simulation.step(Intent::new(Horizontal::Right, false));
        effects.watch(simulation.dinoshark());
        effects.step();
        let [_, _, burst] = effects.day(feet(&simulation));
        let burst = burst.unwrap();
        let (x, _) = feet(&simulation);
        offsets.push(burst.place.0 - x);
        places.push(burst.place.0);
    }

    assert!(offsets[..6].iter().all(|offset| *offset == offsets[0]));
    assert!(places[6..].iter().all(|place| *place == places[6]));
    assert!(offsets[18] < offsets[0]);
}
