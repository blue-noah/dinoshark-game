//! Invarianti del movimento, verificati su sequenze di intent casuali (ADR 0004).

use dinoshark_core::{Horizontal, Intent, Level, Simulation, Tuning};
use proptest::prelude::*;

/// I livelli del gioco: spiaggia, bosco e neve.
const LEVELS: [&str; 3] = [
    include_str!("../../../assets/levels/prototipo.txt"),
    include_str!("../../../assets/levels/bosco.txt"),
    include_str!("../../../assets/levels/neve.txt"),
];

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
        which in 0..LEVELS.len()
    ) {
        let tuning = Tuning::default();
        let level = Level::from_ascii(LEVELS[which]).unwrap();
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
