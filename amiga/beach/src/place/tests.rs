use std::collections::HashSet;

use dinoshark_core::{Difficulty, Food, Horizontal, Intent, Simulation, Species};

use super::*;
use crate::SCREEN_WIDTH;
use crate::art::CRITTER_WIDTH;
use crate::cast::SLOTS;
use crate::pilot::Pilot;
use crate::view::{FINE, camera, fine_point};

/// Le giornate prima di ricominciare il giro.
const ROUND: u32 = 10;

#[test]
fn given_the_days_going_by_when_choosing_where_to_play_then_every_level_comes_once_and_places_take_turns()
 {
    let levels: Vec<Level> = (0..ROUND).map(|day| level_of_day(day).unwrap()).collect();

    for (index, level) in levels.iter().enumerate() {
        assert!(!levels[..index].contains(level), "giornata {index}");
    }
    assert_eq!(levels.len(), Place::ALL.len() * LEVELS);
    assert_eq!(level_of_day(ROUND).unwrap(), levels[0]);
    for day in 0..ROUND {
        assert_ne!(Place::of_day(day), Place::of_day(day + 1));
    }
    for (index, place) in Place::ALL.into_iter().enumerate() {
        assert_eq!(place.index(), index);
    }
}

#[test]
fn given_every_level_when_measuring_it_then_it_fits_the_planes_of_all() {
    for day in 0..ROUND {
        for difficulty in Difficulty::ALL {
            let level = difficulty.level(level_of_day(day).unwrap());
            let (own, all) = (Geometry::of(&level), geometry());
            assert_eq!(own.row_bytes, all.row_bytes, "giornata {day}");
            assert!(own.lines <= all.lines, "giornata {day}");
        }
    }
}

#[test]
fn given_every_level_when_listing_who_lives_there_then_the_bank_has_them_all() {
    for day in 0..ROUND {
        for (_, species) in level_of_day(day).unwrap().critters() {
            assert!(RESIDENTS.contains(species), "giornata {day}: {species:?}");
        }
    }
    let distinct: HashSet<Species> = RESIDENTS.into_iter().collect();
    assert_eq!(distinct.len(), RESIDENTS.len());
}

#[test]
fn given_a_level_when_looking_at_its_foods_then_they_grow_in_its_place() {
    for day in 0..ROUND {
        let orchard = Place::of_day(day).orchard();
        let here = |food: &Food| orchard.foods(food.color()).contains(food);
        let level = level_of_day(day).unwrap();
        assert!(level.foods().iter().all(|(_, food)| here(food)), "{day}");
    }
}

#[test]
fn given_the_backcloths_when_reading_them_then_only_the_beach_has_the_sea() {
    assert!(Place::Beach.backcloth().sea);
    assert!(!Place::Forest.backcloth().sea);
}

/// Un giocatore: fermo, il pilota automatico o uno a caso, diverso per ogni numero.
enum Player {
    Still,
    Pilot(Pilot),
    Wanderer { seed: u32, left: u32, now: Intent },
}

impl Player {
    fn intent(&mut self, simulation: &Simulation) -> Intent {
        match self {
            Self::Still => Intent::default(),
            Self::Pilot(pilot) => pilot.intent(simulation),
            Self::Wanderer { seed, left, now } => {
                if *left == 0 {
                    let mut roll = |sides: u32| {
                        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        (*seed >> 16) % sides
                    };
                    let way = match roll(8) {
                        0..5 => Horizontal::Right,
                        5..7 => Horizontal::Left,
                        _ => Horizontal::Still,
                    };
                    *now = Intent::new(way, roll(2) == 0);
                    *left = 4 + roll(40);
                }
                *left -= 1;
                *now
            }
        }
    }
}

/// Gli animaletti che si vedono quando sono più degli sprite, in tutta una giornata.
fn crowds(level: &Level, difficulty: Difficulty, player: &mut Player) -> Vec<Vec<usize>> {
    let half = FINE * i32::try_from(CRITTER_WIDTH).unwrap() / 2;
    let screen = FINE * SCREEN_WIDTH;
    let mut crowds = Vec::new();
    let mut day = Simulation::new(difficulty.level(level.clone()), difficulty.tuning());
    for _ in 0..3600 {
        if day.day_over() {
            break;
        }
        let scroll = camera(fine_point(day.dinoshark().position).0, level.width());
        // I primi tre punti del disegno, al bordo dello schermo, non si notano.
        let near = half - 3 * FINE;
        let seen = |x: i32| (-near..screen + near).contains(&(x - scroll));
        let critters = day.critters().iter().enumerate();
        let here: Vec<usize> = critters
            .filter(|(_, critter)| seen(fine_point(critter.position).0))
            .map(|(index, _)| index)
            .collect();
        if here.len() > SLOTS {
            crowds.push(here);
        }
        let intent = player.intent(&day);
        day.step(intent);
    }
    crowds
}

fn all_crowds(level: &Level, wanderers: u32) -> Vec<Vec<usize>> {
    let mut all = Vec::new();
    for difficulty in Difficulty::ALL {
        all.extend(crowds(level, difficulty, &mut Player::Still));
        all.extend(crowds(
            level,
            difficulty,
            &mut Player::Pilot(Pilot::default()),
        ));
        for seed in 0..wanderers {
            let mut player = Player::Wanderer {
                seed,
                left: 0,
                now: Intent::default(),
            };
            all.extend(crowds(level, difficulty, &mut player));
        }
    }
    all
}

#[test]
fn given_every_level_when_playing_it_in_many_ways_then_every_critter_on_the_screen_has_its_sprite()
{
    for day in 0..ROUND {
        let crowds = all_crowds(&level_of_day(day).unwrap(), 12);
        assert!(crowds.is_empty(), "giornata {day}: {:?}", crowds[0]);
    }
}

#[test]
#[ignore = "calcola la tabella degli animaletti da lasciare fuori, in mezzo minuto"]
fn leave_out() {
    for day in 0..ROUND {
        let place = Place::of_day(day);
        let whole = Level::from_ascii(place.levels()[turn(day)]).unwrap();
        let count = whole.critters().len();
        let mut crowds: HashSet<u32> = HashSet::new();
        let mut away = 0_u32;
        loop {
            let out: Vec<usize> = (0..count).filter(|index| away >> index & 1 == 1).collect();
            let kept: Vec<usize> = (0..count).filter(|index| !out.contains(index)).collect();
            let before = crowds.len();
            let level = whole.clone().without_critters(&out);
            crowds.extend(all_crowds(&level, 24).into_iter().map(|crowd| {
                crowd
                    .into_iter()
                    .fold(0, |all, index| all | 1 << kept[index])
            }));
            if crowds.len() == before {
                println!("giornata {day}: via {out:?} di {count}");
                break;
            }
            // Il gruppo più piccolo che lascia in ogni folla solo quelli che hanno uno sprite.
            let slots = u32::try_from(SLOTS).unwrap();
            away = (0..1_u32 << count)
                .filter(|away| {
                    crowds
                        .iter()
                        .all(|crowd| (crowd & !away).count_ones() <= slots)
                })
                .min_by_key(|away| away.count_ones())
                .unwrap();
        }
    }
}
