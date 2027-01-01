use std::marker::PhantomData;
use std::path::Path;

use bevy::asset::uuid::Uuid;

use super::*;
use crate::parallax::{ParallaxPlugin, layer_tint};
use crate::place::Place;

const EVERY_STIR: [Stir; 6] = [
    Stir::Still,
    Stir::Sways {
        sway: 0.05,
        pace: 0.3,
        phase: 0.2,
        lean: 0.04,
    },
    Stir::Glimmers {
        pace: 0.2,
        phase: 0.1,
    },
    Stir::Drifts {
        by: Vec2::new(20.0, 46.0),
        seconds: 7.5,
        phase: 0.5,
        share: 0.4,
        grow: (0.3, 1.2),
    },
    Stir::Roams {
        reach: Vec2::new(90.0, 20.0),
        seconds: 17.0,
        phase: 0.4,
    },
    Stir::Flaps {
        pace: 2.3,
        phase: 0.0,
    },
];

fn groves() -> impl Iterator<Item = (Place, &'static Grove)> {
    Place::ALL
        .into_iter()
        .flat_map(|place| place.groves().iter().map(move |grove| (place, grove)))
}

/// La larghezza e l'altezza scritte nel foglio, in unità.
fn sheet_size(path: &str) -> Vec2 {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(path);
    let text = std::fs::read_to_string(file).unwrap();
    let numbers = text.split("viewBox=\"0 0 ").nth(1).unwrap();
    let (width, height) = numbers.split('"').next().unwrap().split_once(' ').unwrap();
    Vec2::new(width.parse().unwrap(), height.parse().unwrap())
}

#[test]
fn given_every_plant_when_reading_its_pieces_then_they_fit_the_sheet_and_hang_from_an_earlier_one()
{
    for (place, grove) in groves() {
        let sheet = sheet_size(grove.sheet);
        assert!(grove.layer < place.layers().len());
        for plant in grove.plants {
            assert_ne!(plant.pieces, []);
            assert!(plant.scale > 0.0 && plant.at.x.abs() <= 1024.0);
            for (index, piece) in plant.pieces.iter().enumerate() {
                let [x, y, width, height] = piece.spot;
                assert!(x > 0.0 && y > 0.0, "{}: {piece:?}", grove.sheet);
                assert!(x + width < sheet.x && y + height < sheet.y, "{piece:?}");
                assert!(piece.parent.is_none_or(|parent| parent < index));
            }
        }
    }
}

#[test]
fn given_a_tree_when_the_wind_blows_then_its_branches_and_leaves_move_each_at_its_own_time() {
    for (tree, least) in [(drawn::PALM, 40), (drawn::OAK, 40), (drawn::FIR, 30)] {
        let turns: Vec<f32> = tree
            .iter()
            .map(|piece| piece.stir.look(3.7, 0.5, 1.0).turn)
            .filter(|turn| turn.abs() > 1e-4)
            .collect();
        let mut apart = turns.clone();
        apart.sort_by(f32::total_cmp);
        apart.dedup_by(|a, b| (*a - *b).abs() < 1e-5);

        assert!(turns.len() > least, "{}", turns.len());
        assert!(apart.len() * 10 > turns.len() * 8, "{}", apart.len());
    }
}

#[test]
fn given_any_motion_when_time_goes_by_then_it_stays_small_and_never_jumps() {
    for stir in EVERY_STIR {
        for wind in [0.0, 1.0] {
            let looks: Vec<Look> = (0..2000_u16)
                .map(|tick| stir.look(f32::from(tick) * 0.016, wind, 1.0))
                .collect();
            for pair in looks.windows(2) {
                assert!((0.0..=1.0).contains(&pair[0].alpha), "{pair:?}");
                assert!(pair[0].turn.abs() < 0.4 && pair[0].scale.min_element() > 0.0);
                let seen = pair[0].alpha.min(pair[1].alpha);
                assert!((pair[0].turn - pair[1].turn).abs() < 0.02, "{pair:?}");
                assert!(
                    seen < 0.05 || pair[0].shift.distance(pair[1].shift) < 3.0,
                    "{pair:?}"
                );
            }
            let moves = looks.iter().any(|look| *look != looks[0]);
            assert_eq!(moves, stir != Stir::Still);
        }
    }
}

#[test]
fn given_a_gust_when_it_bends_a_branch_then_a_flipped_tree_leans_the_same_way_on_screen() {
    let branch = Stir::Sways {
        sway: 0.0,
        pace: 0.3,
        phase: 0.0,
        lean: 0.1,
    };

    assert!(branch.look(0.0, 1.0, 1.0).turn < 0.0);
    assert!(branch.look(0.0, 1.0, -1.0).turn > 0.0);
    assert!(branch.look(0.0, 0.0, 1.0).turn.abs() < f32::EPSILON);
}

#[test]
fn given_the_wind_when_it_crosses_the_plane_then_gusts_travel_right_and_the_copies_match() {
    let over = |x: f32| (0..900_u16).map(move |tick| wind(f32::from(tick) * 0.05, x));

    assert!(over(0.0).all(|wind| (0.0..=1.0).contains(&wind)));
    assert!(over(0.0).any(|wind| wind > 0.8) && over(0.0).any(|wind| wind < 0.15));
    for (left, right) in over(-PLANE / 2.0).zip(over(PLANE / 2.0)) {
        assert!((left - right).abs() < 1e-3);
    }
    // La cresta che adesso è qui tra un secondo è più a destra.
    let crest = |seconds: f32| {
        (0..200_u16)
            .map(|step| f32::from(step) * 5.0)
            .max_by(|a, b| wind(seconds, *a).total_cmp(&wind(seconds, *b)))
            .unwrap()
    };
    let peak = (0..90_u16)
        .map(|tick| f32::from(tick) * 0.1)
        .find(|seconds| (200.0..500.0).contains(&crest(*seconds)))
        .unwrap();
    assert!(crest(peak + 0.5) > crest(peak));
}

#[test]
fn given_the_hour_when_it_gets_dark_then_butterflies_leave_and_fireflies_come() {
    for (darkness, day, night) in [(0.0, 1.0, 0.0), (1.0, 0.0, 1.0)] {
        assert!((Hour::Any.shown(darkness) - 1.0).abs() < f32::EPSILON);
        assert!((Hour::Day.shown(darkness) - day).abs() < f32::EPSILON);
        assert!((Hour::Night.shown(darkness) - night).abs() < f32::EPSILON);
    }
    assert!(
        drawn::BUTTERFLY_0
            .iter()
            .all(|piece| piece.hour == Hour::Day)
    );
    assert!(
        drawn::FIREFLIES_0
            .iter()
            .all(|piece| piece.hour == Hour::Night)
    );
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

/// Lo sfondo di un posto, di sera, con un foglio diverso per ogni gruppo.
fn grown(place: Place) -> App {
    let mut app = App::new();
    let sheets = (1..=9).map(handle).collect();
    let mut groves = vec![Vec::new(); Place::ALL.len()];
    groves[place.index()] = sheets;
    app.add_plugins((MinimalPlugins, ParallaxPlugin, LivingPlugin))
        .insert_resource(Art {
            groves,
            ..Art::default()
        })
        .insert_resource(place)
        .insert_resource(Daylight {
            progress: 1.0,
            darkness: 0.5,
        });
    app.world_mut().spawn((Camera2d, Transform::default()));
    for _ in 0..3 {
        app.update();
    }
    app
}

#[test]
fn given_the_backdrop_when_it_appears_then_every_copy_gets_its_plants_piece_by_piece_in_the_light()
{
    for place in Place::ALL {
        let mut app = grown(place);
        let backdrops: Vec<Backdrop> = app
            .world_mut()
            .query::<&Backdrop>()
            .iter(app.world())
            .copied()
            .collect();
        let expected: usize = place
            .groves()
            .iter()
            .map(|grove| {
                let copies = backdrops.iter().filter(|one| one.layer == grove.layer);
                let pieces = grove.plants.iter().map(|plant| plant.pieces.len());
                copies.count() * pieces.sum::<usize>()
            })
            .sum();
        let seconds = app.world().resource::<Time>().elapsed_secs();

        let mut pieces = app
            .world_mut()
            .query::<(&Living, &LitBy, &Sprite, &Transform, &Anchor)>();
        let world = app.world();
        assert_eq!(pieces.iter(world).count(), expected);
        for (living, ground, sprite, transform, anchor) in pieces.iter(world) {
            let look = living.look(seconds);
            let layer = world.get::<Backdrop>(ground.0).unwrap().spec();
            let [x, y, width, height] = living.piece.spot;
            let density = drawing::pixels_per_unit(layer.blur);
            let rect = sprite.rect.unwrap();
            assert_eq!(anchor.0, living.piece.pivot);
            assert_eq!(sprite.custom_size, Some(Vec2::new(width, height)));
            assert!(rect.min.abs_diff_eq(Vec2::new(x, y) * density, 1e-2));
            assert!(
                rect.size()
                    .abs_diff_eq(Vec2::new(width, height) * density, 1e-2)
            );
            assert!(
                transform
                    .translation
                    .truncate()
                    .abs_diff_eq(living.piece.at + look.shift, 1e-3)
            );
            assert!(
                transform
                    .rotation
                    .abs_diff_eq(Quat::from_rotation_z(look.turn), 1e-5)
            );
            let tint = match living.piece.hour {
                Hour::Night => Color::WHITE,
                _ => layer_tint(layer, 1.0, 0.5),
            };
            let alpha = look.alpha * living.piece.hour.shown(0.5);
            assert_eq!(sprite.color, tint.with_alpha(alpha));
        }
    }
}

#[test]
fn given_two_plants_when_one_stands_before_the_other_then_their_pieces_never_mix() {
    for (_, grove) in groves() {
        for plant in grove.plants {
            #[allow(clippy::cast_precision_loss)]
            let depth = plant.pieces.len() as f32 * PIECE_Z;
            assert!(depth < PLANT_Z, "{}: {depth}", grove.sheet);
        }
    }
}

#[test]
fn given_a_flipped_plant_when_it_is_planted_then_it_is_mirrored_and_its_wind_turns_around() {
    let mut app = grown(Place::Beach);

    let mut roots = app.world_mut().query::<(&Transform, &Children)>();
    let mut living = app.world_mut().query::<&Living>();
    let mut seen = [0, 0];
    for (root, children) in roots.iter(app.world()) {
        // I pezzi attaccati ad altri pezzi non contano: la scala è quella della pianta.
        if let Ok(piece) = living.get(app.world(), children[0])
            && (root.scale.x.abs() - root.scale.y).abs() < 1e-6
            && root.scale.y < 0.1
        {
            assert!((root.scale.x.signum() - piece.downwind).abs() < f32::EPSILON);
            seen[usize::from(piece.downwind > 0.0)] += 1;
        }
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn given_no_daylight_yet_when_a_frame_is_drawn_then_the_pieces_keep_their_color() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, LivingPlugin))
        .init_resource::<Art>();
    let ground = app.world_mut().spawn_empty().id();
    let piece = app
        .world_mut()
        .spawn((
            Living {
                piece: &drawn::PALM[0],
                x: 0.0,
                downwind: 1.0,
            },
            LitBy(ground),
            Sprite::default(),
            Transform::default(),
        ))
        .id();

    app.update();

    assert_eq!(
        app.world().get::<Sprite>(piece).unwrap().color,
        Color::WHITE
    );
}
