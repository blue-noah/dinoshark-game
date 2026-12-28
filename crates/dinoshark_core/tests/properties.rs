//! Invarianti del movimento, verificati su sequenze di intent casuali (ADR 0004).

use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use dinoshark_core::{Horizontal, Intent, Level, Simulation, Tuning};
use proptest::prelude::*;

/// Tutti i livelli del gioco, letti una volta sola.
static LEVELS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/levels");
    let mut paths: Vec<_> = fs::read_dir(directory)
        .expect("cartella dei livelli")
        .map(|entry| entry.expect("voce della cartella").path())
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| fs::read_to_string(path).expect("livello leggibile"))
        .collect()
});

fn intent() -> impl Strategy<Value = (Intent, usize)> {
    let horizontal = prop_oneof![
        Just(Horizontal::Left),
        Just(Horizontal::Still),
        Just(Horizontal::Right)
    ];
    (horizontal, any::<bool>(), 1usize..40)
        .prop_map(|(horizontal, jump, ticks)| (Intent::new(horizontal, jump), ticks))
}

/// Il corpo del dinoshark non è dentro alcuna casella solida.
fn overlaps_solid(simulation: &Simulation, tuning: &Tuning) -> bool {
    let margin = 1e-3;
    let position = simulation.dinoshark().position;
    let half = tuning.body_size.x / 2.0;
    let (left, right) = (position.x - half + margin, position.x + half - margin);
    let (bottom, top) = (
        position.y + margin,
        position.y + tuning.body_size.y - margin,
    );
    #[allow(clippy::cast_possible_truncation)]
    let tiles = |min: f32, max: f32| (min.floor() as i32)..=(max.floor() as i32);
    tiles(left, right).any(|x| tiles(bottom, top).any(|y| simulation.level().is_solid(x, y)))
}

proptest! {
    #[test]
    fn given_any_sequence_of_intents_when_playing_then_the_dinoshark_never_enters_a_solid_tile_nor_leaves_the_world(
        intents in prop::collection::vec(intent(), 1..60),
        which in 0..15usize
    ) {
        let tuning = Tuning::default();
        let level = Level::from_ascii(&LEVELS[which % LEVELS.len()]).unwrap();
        let width = level.width();
        let mut simulation = Simulation::new(level, tuning);

        for (intent, ticks) in intents {
            for _ in 0..ticks {
                simulation.step(intent);
                let position = simulation.dinoshark().position;
                prop_assert!(!overlaps_solid(&simulation, &tuning), "dentro un blocco a {position}");
                prop_assert!(position.is_finite());
                prop_assert!(position.x >= tuning.body_size.x / 2.0 - 1e-3);
                #[allow(clippy::cast_precision_loss)]
                let right_wall = width as f32 - tuning.body_size.x / 2.0 + 1e-3;
                prop_assert!(position.x <= right_wall);
                #[allow(clippy::cast_precision_loss)]
                let deepest = -(tuning.pit_depth as f32);
                prop_assert!(position.y >= deepest, "il dinoshark non torna dalla buca: {position}");
            }
        }
    }
}

/// Un caso trovato dal test qui sopra sulla neve: dopo aver rimbalzato su un animaletto sotto una
/// piattaforma, il dinoshark che risaliva veniva spinto di lato dentro la piattaforma.
#[test]
fn given_a_bounce_under_a_platform_in_the_snow_when_rising_then_the_dinoshark_stays_out_of_it() {
    use Horizontal::{Left, Right, Still};
    let steps = [
        (Left, false, 16),
        (Left, false, 28),
        (Left, false, 24),
        (Left, false, 21),
        (Left, false, 17),
        (Left, false, 39),
        (Left, false, 38),
        (Left, false, 29),
        (Left, false, 33),
        (Left, false, 16),
        (Left, false, 36),
        (Left, false, 10),
        (Left, false, 28),
        (Left, false, 19),
        (Left, false, 14),
        (Left, false, 29),
        (Left, true, 17),
        (Left, true, 27),
        (Left, false, 39),
        (Left, false, 12),
        (Left, false, 37),
        (Left, false, 13),
        (Left, false, 39),
        (Left, false, 24),
        (Left, false, 19),
        (Left, false, 8),
        (Left, false, 4),
        (Left, false, 6),
        (Left, false, 15),
        (Left, false, 13),
        (Left, false, 4),
        (Left, false, 14),
        (Left, false, 19),
        (Right, false, 7),
        (Still, false, 39),
        (Right, true, 39),
        (Right, false, 32),
        (Right, false, 26),
        (Left, false, 2),
        (Right, false, 32),
        (Right, true, 33),
        (Right, true, 18),
        (Left, false, 28),
        (Right, true, 18),
        (Still, true, 17),
        (Right, false, 24),
        (Right, false, 39),
    ];
    let tuning = Tuning::default();
    let snow = include_str!("../../../assets/levels/neve-1.txt");
    let mut simulation = Simulation::new(Level::from_ascii(snow).unwrap(), tuning);

    for (horizontal, jump, ticks) in steps {
        for _ in 0..ticks {
            simulation.step(Intent::new(horizontal, jump));
            let position = simulation.dinoshark().position;
            assert!(
                !overlaps_solid(&simulation, &tuning),
                "dentro un blocco a {position}"
            );
        }
    }
}
