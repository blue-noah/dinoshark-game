use std::collections::HashSet;

use dinoshark_core::{Difficulty, Food, Horizontal, Intent, Simulation, Species};

use super::*;
use crate::SCREEN_WIDTH;
use crate::art::{CRITTER_ROWS, CRITTER_WIDTH};
use crate::cast::{Cast, Kind, Reuses, Shown, cast};
use crate::copper::reuses;
use crate::pilot::Pilot;
use crate::view::{FINE, camera, fine_point, lift};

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

/// Uno schermo in cui qualche animaletto non ha avuto il suo sprite: chi si vede, con il suo numero, e dov'è il
/// dinoshark.
struct Crowd {
    seen: Vec<(usize, Shown)>,
    near: i32,
}

impl Crowd {
    /// Il primo di quelli che `keep` tiene che resta senza sprite. Chi spunta appena dal bordo non si nota.
    fn lost(&self, lines: &Reuses, keep: impl Fn(usize) -> bool) -> Option<usize> {
        let kept = || self.seen.iter().filter(|(index, _)| keep(*index));
        let Cast { slots, again } = cast(kept().map(|(_, it)| *it), self.near, lines);
        let again = again.iter().flatten().map(|(it, _)| it);
        let here: Vec<&Shown> = slots.iter().flatten().chain(again).collect();
        let edge = 3 * FINE;
        let width = FINE * i32::try_from(CRITTER_WIDTH).unwrap();
        let clear = edge - width..FINE * SCREEN_WIDTH - edge;
        let lost = |it: &Shown| !here.iter().any(|other| (other.x, other.y) == (it.x, it.y));
        kept()
            .find(|(_, it)| clear.contains(&it.x) && lost(it))
            .map(|(index, _)| *index)
    }
}

/// Gli schermi affollati di tutta una giornata, guardati come li guarda il gioco.
fn crowds(level: &Level, place: Place, difficulty: Difficulty, player: &mut Player) -> Vec<Crowd> {
    let (width, height) = (
        FINE * i32::try_from(CRITTER_WIDTH).unwrap(),
        i32::try_from(CRITTER_ROWS).unwrap(),
    );
    let lines = reuses(place.backcloth());
    let mut crowds = Vec::new();
    let mut day = Simulation::new(difficulty.level(level.clone()), difficulty.tuning());
    for _ in 0..3600 {
        if day.day_over() {
            break;
        }
        let (x, feet) = fine_point(day.dinoshark().position);
        let scroll = camera(x, level.width());
        let lift = lift(feet - 32, geometry().room());
        let critters = day.critters().iter().enumerate();
        let seen = critters.filter_map(|(index, critter)| {
            let (x, feet) = fine_point(critter.position);
            let (x, y) = (x - scroll - width / 2, feet + lift - height);
            let on = (-width..FINE * SCREEN_WIDTH).contains(&x)
                && (-height..crate::SCREEN_HEIGHT).contains(&y);
            on.then_some((
                index,
                Shown {
                    kind: Kind {
                        species: critter.species,
                        demonic: critter.demonic,
                    },
                    frame: 0,
                    x,
                    y,
                    facing_right: true,
                },
            ))
        });
        let crowd = Crowd {
            seen: seen.collect(),
            near: x - scroll - width / 2,
        };
        if crowd.lost(&lines, |_| true).is_some() {
            crowds.push(crowd);
        }
        let intent = player.intent(&day);
        day.step(intent);
    }
    crowds
}

fn all_crowds(level: &Level, place: Place, wanderers: u32) -> Vec<Crowd> {
    let mut all = Vec::new();
    for difficulty in Difficulty::ALL {
        let still = [Player::Still, Player::Pilot(Pilot::default())];
        let wanderers = (0..wanderers).map(|seed| Player::Wanderer {
            seed,
            left: 0,
            now: Intent::default(),
        });
        for mut player in still.into_iter().chain(wanderers) {
            all.extend(crowds(level, place, difficulty, &mut player));
        }
    }
    all
}

#[test]
fn given_every_level_when_playing_it_in_many_ways_then_every_critter_on_the_screen_has_its_sprite()
{
    for day in 0..ROUND {
        let crowds = all_crowds(&level_of_day(day).unwrap(), Place::of_day(day), 12);
        let first = crowds.first().map(|crowd| &crowd.seen);
        assert!(crowds.is_empty(), "giornata {day}: {first:?}");
    }
}

#[test]
#[ignore = "calcola la tabella degli animaletti da lasciare fuori: va lanciata con --release"]
fn leave_out() {
    for day in 0..ROUND {
        let place = Place::of_day(day);
        let lines = reuses(place.backcloth());
        let whole = Level::from_ascii(place.levels()[turn(day)]).unwrap();
        let count = whole.critters().len();
        let mut groups: Vec<u32> = (0..1 << count).collect();
        groups.sort_by_key(|away| away.count_ones());
        let mut crowds: Vec<Crowd> = Vec::new();
        let mut away = 0_u32;
        loop {
            let out: Vec<usize> = (0..count).filter(|index| away >> index & 1 == 1).collect();
            let kept: Vec<usize> = (0..count).filter(|index| !out.contains(index)).collect();
            let level = whole.clone().without_critters(&out);
            let mut new = all_crowds(&level, place, 24);
            if new.is_empty() {
                println!("giornata {day}: via {out:?} di {count}");
                break;
            }
            for crowd in &mut new {
                for (index, _) in &mut crowd.seen {
                    *index = kept[*index];
                }
            }
            // Ne basta una ogni tanto: sono quasi uguali.
            crowds.extend(new.into_iter().step_by(7));
            // Il gruppo più piccolo che lascia in ogni folla solo chi ha uno sprite.
            away = *groups
                .iter()
                .find(|away| {
                    let keep = |index: usize| *away >> index & 1 == 0;
                    crowds
                        .iter()
                        .all(|crowd| crowd.lost(&lines, keep).is_none())
                })
                .unwrap();
        }
    }
}
