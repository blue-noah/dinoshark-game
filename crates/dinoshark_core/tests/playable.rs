//! Ogni livello del gioco si può finire (ADR 0023): una ricerca sulle mosse di un giocatore, con
//! la simulazione vera, arriva al letto. Le mosse cambiano ogni pochi passi, come
//! le dita di una bambina, e gli stati quasi uguali si visitano una volta sola.

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use dinoshark_core::{Difficulty, Food, Horizontal, Intent, Level, Simulation, Tile, Tuning};
use glam::Vec2;

/// Quanti passi dura una mossa: un sesto di secondo.
const MOVE_TICKS: usize = 10;
/// Le mosse provate: camminare o stare fermi, con o senza il salto premuto. Tenere il salto per
/// più mosse di fila fa un salto alto; lasciarlo lo accorcia.
const MOVES: [Intent; 6] = [
    Intent {
        horizontal: Horizontal::Right,
        jump: false,
    },
    Intent {
        horizontal: Horizontal::Right,
        jump: true,
    },
    Intent {
        horizontal: Horizontal::Left,
        jump: false,
    },
    Intent {
        horizontal: Horizontal::Left,
        jump: true,
    },
    Intent {
        horizontal: Horizontal::Still,
        jump: false,
    },
    Intent {
        horizontal: Horizontal::Still,
        jump: true,
    },
];
/// Oltre questi stati la ricerca si arrende: il livello è troppo difficile.
const MAX_STATES: usize = 200_000;

/// Lo stato del dinoshark a grana grossa: un quarto di casella, velocità arrotondate, il tasto
/// del salto. Due stati con la stessa chiave si comportano quasi allo stesso modo.
#[allow(clippy::cast_possible_truncation, reason = "livelli piccoli")]
fn key(simulation: &Simulation, jump_held: bool) -> (i32, i32, i32, i32, bool, bool) {
    let dinoshark = simulation.dinoshark();
    (
        (dinoshark.position.x.to_f32() * 4.0).round() as i32,
        (dinoshark.position.y.to_f32() * 4.0).round() as i32,
        dinoshark.velocity.x.to_f32().round() as i32,
        (dinoshark.velocity.y.to_f32() / 2.0).round() as i32,
        dinoshark.grounded,
        jump_held,
    )
}

/// Uno stato da esplorare: si prova prima quello più avanti, e a pari strada quello arrivato con
/// meno mosse.
struct Node {
    simulation: Simulation,
    progress: i32,
    moves: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Node {}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.progress, Reverse(self.moves)).cmp(&(other.progress, Reverse(other.moves)))
    }
}

/// Quante mosse servono per arrivare a `goal`, se la ricerca ci arriva: la prima strada trovata,
/// non per forza la più corta. Si prova prima lo stato con `progress` più alto.
fn search(
    level: Level,
    tuning: Tuning,
    progress: impl Fn(&Simulation) -> f32,
    goal: impl Fn(&Simulation) -> bool,
) -> Option<usize> {
    #[allow(clippy::cast_possible_truncation, reason = "livelli piccoli")]
    let node = |simulation: Simulation, moves| Node {
        progress: (progress(&simulation) * 4.0).round() as i32,
        simulation,
        moves,
    };
    let start = Simulation::new(level, tuning);
    let mut seen = HashSet::from([key(&start, false)]);
    let mut frontier = BinaryHeap::from([node(start, 0)]);
    while let Some(Node {
        simulation, moves, ..
    }) = frontier.pop()
    {
        for intent in MOVES {
            let mut next = simulation.clone();
            for _ in 0..MOVE_TICKS {
                next.step(intent);
            }
            if goal(&next) {
                return Some(moves + 1);
            }
            if seen.insert(key(&next, intent.jump)) {
                if seen.len() > MAX_STATES {
                    return None;
                }
                frontier.push(node(next, moves + 1));
            }
        }
    }
    None
}

/// Le mosse per arrivare al letto: più si va a destra, meglio è.
fn solve(level: Level) -> Option<usize> {
    solve_at(level, Difficulty::Normal)
}

/// Come [`solve`], alla difficoltà `difficulty`.
fn solve_at(level: Level, difficulty: Difficulty) -> Option<usize> {
    search(
        difficulty.level(level),
        difficulty.tuning(),
        |simulation| simulation.dinoshark().position.x.to_f32(),
        Simulation::day_over,
    )
}

/// Le mosse per mangiare il cibo `index` del livello: più ci si avvicina, meglio è. Finché i cibi
/// di un livello sono meno dei tipi di cibo, ognuno è di un tipo diverso e il pasto dice quale è
/// stato mangiato.
fn feast(level: Level, index: usize) -> Option<usize> {
    let (tile, food) = level.foods()[index];
    let target = tile.as_vec2() + Vec2::new(0.5, 0.0);
    search(
        level,
        Tuning::default(),
        |simulation| -simulation.dinoshark().position.to_vec2().distance(target),
        |simulation| simulation.meal().contains(&food),
    )
}

fn levels() -> Vec<(PathBuf, Level)> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/levels");
    let mut levels: Vec<(PathBuf, Level)> = fs::read_dir(&directory)
        .expect("cartella dei livelli")
        .map(|entry| {
            let path = entry.expect("voce della cartella").path();
            let text = fs::read_to_string(&path).expect("livello leggibile");
            (path, Level::from_ascii(&text).expect("livello valido"))
        })
        .collect();
    levels.sort_by(|a, b| a.0.cmp(&b.0));
    assert_ne!(levels.len(), 0);
    levels
}

#[test]
fn given_every_level_file_in_the_repository_when_playing_it_then_the_bed_can_be_reached() {
    for (path, level) in levels() {
        assert!(
            solve(level).is_some(),
            "{}: il letto non si raggiunge",
            path.display()
        );
    }
}

#[test]
fn given_every_level_with_its_pits_bridged_when_playing_it_then_nobody_falls_and_the_bed_is_reached()
 {
    for (path, level) in levels() {
        let level = level.bridge_pits();
        for pit in level.pits() {
            for x in pit.left..pit.right {
                assert_eq!(level.tile(x, pit.top), Tile::Bridge, "{}", path.display());
            }
        }
        assert!(
            solve(level).is_some(),
            "{}: il letto non si raggiunge",
            path.display()
        );
    }
}

#[test]
fn given_every_level_in_the_hard_game_when_playing_it_then_the_bed_can_be_reached() {
    for (path, level) in levels() {
        assert!(
            solve_at(level, Difficulty::Hard).is_some(),
            "{}: il letto non si raggiunge",
            path.display()
        );
    }
}

#[test]
fn given_every_level_file_in_the_repository_when_playing_it_then_every_food_can_be_eaten() {
    for (path, level) in levels() {
        assert!(level.foods().len() < Food::ALL.len(), "{}", path.display());
        for index in 0..level.foods().len() {
            let tile = level.foods()[index].0;
            assert!(
                feast(level.clone(), index).is_some(),
                "{}: il cibo in {tile} non si raggiunge",
                path.display()
            );
        }
    }
}

#[test]
fn given_a_food_out_of_reach_when_playing_then_the_search_gives_up() {
    let level = Level::from_ascii("..*..\n.....\n.....\n.....\nS...B\n#####").unwrap();

    assert_eq!(feast(level, 0), None);
}

#[test]
fn given_a_bed_behind_a_wall_too_high_when_playing_then_the_search_gives_up() {
    let level = Level::from_ascii("....#\n....#\n....#\n....#\nS...#B\n######").unwrap();

    assert_eq!(solve(level), None);
}

#[test]
fn given_a_bed_beyond_a_small_step_when_playing_then_it_takes_a_few_moves() {
    let level = Level::from_ascii("......\nS..#.B\n######").unwrap();

    let moves = solve(level).unwrap();

    assert!((2..=8).contains(&moves), "{moves}");
}

#[test]
fn given_every_level_when_nobody_plays_for_a_minute_then_the_dinoshark_is_never_pushed() {
    for (path, level) in levels() {
        for difficulty in Difficulty::ALL {
            let level = difficulty.level(level.clone());
            let start = level.start();
            let mut simulation = Simulation::new(level, difficulty.tuning());

            for _ in 0..60 * 60 {
                simulation.step(Intent::default());
            }

            assert_eq!(
                simulation.dinoshark().position,
                start,
                "{}, {}: qualcuno arriva alla partenza",
                path.display(),
                difficulty.name()
            );
        }
    }
}
