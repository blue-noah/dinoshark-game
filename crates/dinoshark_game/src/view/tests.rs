use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Food, Intent, Progress};

use crate::art::Art;
use crate::day::Journey;

use super::*;
use crate::day::DayPlugin;

const LEVEL: &str = ".....B\nS.....\n######";

fn level(text: &str) -> Level {
    Level::from_ascii(text).unwrap()
}

#[test]
fn given_a_level_when_listing_its_tiles_then_only_ground_and_bed_are_drawn_at_their_centers() {
    let tiles = tiles(&level("S.B\n#.#"));

    assert_eq!(
        tiles,
        vec![
            (Vec2::new(0.5, 0.5), TileArt::Ground(OPEN_TOP | OPEN_RIGHT)),
            (Vec2::new(2.5, 0.5), TileArt::Ground(OPEN_TOP | OPEN_LEFT)),
            (Vec2::new(2.5, 1.5), TileArt::Bed),
        ]
    );
}

#[test]
fn given_ground_two_tiles_deep_when_listing_its_tiles_then_grass_grows_only_under_the_sky() {
    let tiles = tiles(&level("S\n#\n#"));

    assert_eq!(
        tiles,
        vec![
            (Vec2::new(0.5, 0.5), TileArt::Ground(0)),
            (Vec2::new(0.5, 1.5), TileArt::Ground(OPEN_TOP)),
        ]
    );
}

#[test]
fn given_ground_at_the_sides_when_listing_the_tiles_beyond_them_then_it_goes_on_without_a_border() {
    let tiles = edge_tiles(&level("S.B\n#.#\n#.#"));

    assert_eq!(
        tiles,
        vec![
            (Vec2::new(-0.5, 0.5), TileArt::Ground(0)),
            (Vec2::new(-0.5, 1.5), TileArt::Ground(OPEN_TOP)),
            (Vec2::new(3.5, 0.5), TileArt::Ground(0)),
            (Vec2::new(3.5, 1.5), TileArt::Ground(OPEN_TOP)),
        ]
    );
}

#[test]
fn given_a_dinoshark_in_the_middle_of_a_wide_level_when_aiming_the_camera_then_it_looks_a_bit_above_it()
 {
    let target = camera_target(
        Vec2::new(30.0, 6.0),
        Vec2::new(72.0, 20.0),
        Vec2::new(16.0, 10.0),
    );

    assert_eq!(target, Vec2::new(30.0, 6.0 + CAMERA_LIFT));
}

#[test]
fn given_a_dinoshark_near_the_edges_when_aiming_the_camera_then_it_shows_one_tile_beyond_the_sides_and_nothing_below()
 {
    let level_size = Vec2::new(72.0, 20.0);
    let view = Vec2::new(16.0, 10.0);

    assert_eq!(
        camera_target(Vec2::new(1.0, 1.0), level_size, view),
        Vec2::new(7.0, 5.0)
    );
    assert_eq!(
        camera_target(Vec2::new(71.0, 19.0), level_size, view),
        Vec2::new(65.0, 19.0 + CAMERA_LIFT)
    );
}

#[test]
fn given_a_level_smaller_than_the_view_when_the_dinoshark_is_down_then_the_camera_stays_on_the_center_of_the_level()
 {
    let target = camera_target(
        Vec2::new(1.0, -2.0),
        Vec2::new(6.0, 3.0),
        Vec2::new(16.0, 10.0),
    );

    assert_eq!(target, Vec2::new(3.0, 1.5));
}

#[test]
fn given_the_hours_of_the_day_when_lighting_the_scene_then_it_warms_at_sunset_and_dims_at_night() {
    let noon = lit_tint(0.3, 0.0).to_srgba();
    let sunset = lit_tint(1.0, 0.0).to_srgba();
    let night = lit_tint(1.0, 1.0).to_srgba();

    assert!(
        noon.red > 0.97 && noon.green > 0.97 && noon.blue > 0.97,
        "{noon:?}"
    );
    assert!(sunset.red > sunset.blue, "{sunset:?}");
    assert!(
        night.red < sunset.red && night.blue > night.red,
        "{night:?}"
    );
}

fn app_without_day() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, ViewPlugin))
        .init_resource::<Art>();
    app.world_mut().spawn((
        Window {
            resolution: (1600, 1000).into(),
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

fn app() -> App {
    let mut app = app_without_day();
    app.insert_resource(Day::new(level(LEVEL)));
    app.world_mut().write_message(DayStarted);
    app.update();
    app
}

fn scenery(app: &mut App) -> usize {
    app.world_mut()
        .query_filtered::<(), With<DayScenery>>()
        .iter(app.world())
        .count()
}

fn dinoshark_translation(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&Transform, With<DinosharkSprite>>()
        .single(app.world())
        .unwrap()
        .translation
}

fn camera_translation(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&Transform, With<Camera2d>>()
        .single(app.world())
        .unwrap()
        .translation
}

#[test]
fn given_a_new_day_when_the_scenery_is_built_then_every_tile_and_the_dinoshark_are_drawn() {
    let mut app = app();

    assert_eq!(scenery(&mut app), 7 + 2 + 1);
    assert_eq!(dinoshark_translation(&mut app), Vec3::new(0.5, 1.0, 1.0));
}

#[test]
fn given_another_day_when_the_scenery_is_rebuilt_then_the_old_one_is_gone() {
    let mut app = app();

    app.world_mut().write_message(DayStarted);
    app.update();

    assert_eq!(scenery(&mut app), 7 + 2 + 1);
}

#[test]
fn given_a_dinoshark_that_moved_when_a_frame_is_drawn_then_the_sprite_and_the_camera_follow_it() {
    let mut app = app();
    let mut day = app.world_mut().resource_mut::<Day>();
    for _ in 0..30 {
        day.previous_position = day.simulation.dinoshark().position.to_vec2();
        day.simulation
            .step(Intent::new(dinoshark_core::Horizontal::Right, false));
    }
    let moved_to = day.simulation.dinoshark().position.to_vec2();

    app.update();

    let drawn = dinoshark_translation(&mut app).truncate();
    assert!(
        (drawn - moved_to).length() < 0.2,
        "{drawn} invece di {moved_to}"
    );
    // Il livello è più piccolo della vista: in orizzontale la telecamera resta al centro.
    assert_eq!(
        camera_translation(&mut app).truncate(),
        Vec2::new(3.0, 1.0 + CAMERA_LIFT)
    );
}

#[test]
fn given_the_evening_light_when_a_frame_is_drawn_then_ground_food_and_dinoshark_take_it_but_plates_do_not()
 {
    let mut app = app_on("S.*..B\n######");
    *app.world_mut().resource_mut::<Daylight>() = Daylight {
        progress: 0.9,
        darkness: 0.5,
    };

    app.update();

    let tint = lit_tint(0.9, 0.5);
    let lit: Vec<Color> = app
        .world_mut()
        .query_filtered::<&Sprite, With<Lit>>()
        .iter(app.world())
        .map(|sprite| sprite.color)
        .collect();
    // Sei caselle e una oltre ogni lato, il cibo, il dinoshark, la coperta e la pediera del letto e il corpo.
    assert_eq!(lit.len(), 6 + 2 + 1 + 1 + 2 + 1);
    assert!(lit.iter().all(|color| *color == tint));
    let plates = app
        .world_mut()
        .query_filtered::<&Sprite, (With<Plate>, With<Lit>)>()
        .iter(app.world())
        .count();
    assert_eq!(plates, 0);
}

#[test]
fn given_a_day_announced_before_it_exists_when_frames_go_by_then_the_scenery_is_built_once_it_does()
{
    let mut app = app_without_day();
    app.world_mut().write_message(DayStarted);

    app.update();
    assert_eq!(scenery(&mut app), 0);
    app.insert_resource(Day::new(level(LEVEL)));
    app.update();

    assert_eq!(scenery(&mut app), 7 + 2 + 1);
}

#[test]
fn given_the_crest_when_placing_its_plates_then_they_line_up_on_the_back_from_tail_to_head() {
    let plates: Vec<(Vec2, f32)> = Rainbow::ALL.into_iter().map(plate_placement).collect();

    for pair in plates.windows(2) {
        assert!(pair[1].0.x - pair[0].0.x > 0.1, "{pair:?}");
    }
    for (position, _) in &plates {
        assert!(
            position.x.abs() < DINOSHARK_SIZE.x / 2.0
                && position.y > 0.4
                && position.y < DINOSHARK_SIZE.y,
            "{position}"
        );
    }
    // La prima: 40 − 96 unità dai piedi, 128 − 62 − 4 di altezza.
    let red = Vec2::new(-56.0, 62.0) / 128.0;
    assert!((plates[0].0 - red).length() < 1e-6, "{}", plates[0].0);
    // Le ultime quattro stanno sulla testa, davanti alla pinna.
    assert!(plates[1].0.x < 0.0 && plates[2].0.x > 0.0);
}

#[test]
fn given_the_curved_head_when_placing_its_plates_then_they_open_like_a_fan() {
    let plates: Vec<(Vec2, f32)> = Rainbow::ALL.into_iter().map(plate_placement).collect();

    assert!(plates[2].1 > 0.3, "verso la coda la placca pende indietro");
    assert!(
        plates[5].1 < -0.3,
        "verso il muso la placca pende in avanti"
    );
    for pair in plates[2..].windows(2) {
        assert!(pair[1].1 < pair[0].1, "{pair:?}");
    }
}

#[test]
fn given_a_speed_when_choosing_where_to_face_then_only_a_clear_movement_turns_the_dinoshark() {
    assert_eq!(facing(3.0), Some(1.0));
    assert_eq!(facing(-3.0), Some(-1.0));
    assert_eq!(facing(0.5), None);
    assert_eq!(facing(-0.2), None);
}

#[test]
fn given_a_plate_when_choosing_its_color_then_it_is_grey_until_it_is_lit() {
    assert_eq!(plate_color(Rainbow::Green, false), PLATE_OFF);
    assert_eq!(plate_color(Rainbow::Green, true), rainbow(Rainbow::Green));
}

fn app_on(text: &str) -> App {
    let mut app = app_without_day();
    app.insert_resource(Day::new(level(text)));
    app.world_mut().write_message(DayStarted);
    app.update();
    app
}

fn food_sprites(app: &mut App) -> Vec<(FoodSprite, Visibility, Vec3)> {
    let mut foods: Vec<_> = app
        .world_mut()
        .query::<(&FoodSprite, &Visibility, &Transform)>()
        .iter(app.world())
        .map(|(food, visibility, transform)| (*food, *visibility, transform.translation))
        .collect();
    foods.sort_by_key(|(food, _, _)| food.0);
    foods
}

fn plates(app: &mut App) -> Vec<(Plate, Color)> {
    let mut plates: Vec<_> = app
        .world_mut()
        .query::<(&Plate, &Sprite)>()
        .iter(app.world())
        .map(|(plate, sprite)| (*plate, sprite.color))
        .collect();
    plates.sort_by_key(|(plate, _)| plate.0.index());
    plates
}

#[test]
fn given_a_level_with_food_when_the_scenery_is_built_then_each_food_is_drawn_in_its_tile() {
    let mut app = app_on("S.*.*\n#####");

    let foods = food_sprites(&mut app);

    assert_eq!(foods.len(), 2);
    assert_eq!(foods[0].2, Vec3::new(2.5, 1.5, 0.5));
    assert_eq!(foods[1].2, Vec3::new(4.5, 1.5, 0.5));
    assert!(
        foods
            .iter()
            .all(|(_, visibility, _)| *visibility == Visibility::Inherited)
    );
    assert_eq!(
        app.world().resource::<Day>().simulation.level().foods()[0].1,
        Food::Strawberry
    );
}

#[test]
fn given_a_new_game_when_the_dinoshark_is_drawn_then_its_six_plates_are_grey() {
    let mut app = app();

    let plates = plates(&mut app);

    assert_eq!(plates.len(), 6);
    assert!(plates.iter().all(|(_, color)| *color == PLATE_OFF));
}

#[test]
fn given_a_world_completed_when_the_dinoshark_is_drawn_then_its_plate_has_its_color() {
    let mut app = app();
    app.insert_resource(Journey(Progress::from_days_completed(
        dinoshark_core::DAYS_PER_WORLD,
    )));

    app.update();

    let plates = plates(&mut app);
    assert_eq!(plates[0], (Plate(Rainbow::Red), rainbow(Rainbow::Red)));
    assert_eq!(plates[1], (Plate(Rainbow::Orange), PLATE_OFF));
}

fn body_scale_x(app: &mut App) -> f32 {
    app.world_mut()
        .query_filtered::<&Transform, With<DinosharkBody>>()
        .single(app.world())
        .unwrap()
        .scale
        .x
}

#[test]
// La scala vale esattamente 1 o -1: il confronto esatto è voluto.
#[allow(clippy::float_cmp)]
fn given_a_dinoshark_running_left_when_it_stops_then_it_keeps_looking_left() {
    let mut app = app_on("......S\n#######");
    assert_eq!(body_scale_x(&mut app), 1.0);
    let left = Intent::new(dinoshark_core::Horizontal::Left, false);

    for _ in 0..20 {
        app.world_mut().resource_mut::<Day>().simulation.step(left);
    }
    app.update();
    assert_eq!(body_scale_x(&mut app), -1.0);

    for _ in 0..60 {
        app.world_mut()
            .resource_mut::<Day>()
            .simulation
            .step(Intent::default());
    }
    app.update();
    assert_eq!(body_scale_x(&mut app), -1.0);
}

#[test]
// La scala vale esattamente 1: il confronto esatto è voluto.
#[allow(clippy::float_cmp)]
fn given_a_bed_reached_from_the_right_when_the_night_comes_then_the_dinoshark_turns_to_the_pillow()
{
    let mut app = app_on("B..S\n####");
    let left = Intent::new(dinoshark_core::Horizontal::Left, false);
    for _ in 0..600 {
        app.world_mut().resource_mut::<Day>().simulation.step(left);
    }
    assert!(app.world().resource::<Day>().simulation.day_over());

    app.update();

    assert_eq!(body_scale_x(&mut app), 1.0);
}

#[test]
fn given_deep_ground_when_the_scenery_is_built_then_grass_is_drawn_on_top_and_dirt_below() {
    let mut app = app_without_day();
    let art = Art {
        grounds: vec![Vec::new(), grounds(0)],
        ..Art::default()
    };
    app.insert_resource(art.clone());
    app.insert_resource(Place::Forest);
    app.insert_resource(Day::new(level("S\n#\n#")));
    app.world_mut().write_message(DayStarted);

    app.update();

    let mut drawn: Vec<(f32, Handle<Image>)> = app
        .world_mut()
        .query_filtered::<(&Transform, &Sprite), With<DayScenery>>()
        .iter(app.world())
        .filter(|(transform, _)| transform.translation.xz() == Vec2::new(0.5, 0.0))
        .map(|(transform, sprite)| (transform.translation.y, sprite.image.clone()))
        .collect();
    drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(
        drawn,
        vec![
            (
                0.5,
                art.ground(Place::Forest, 0, ground_variant(IVec2::new(0, 0)))
            ),
            (
                1.5,
                art.ground(Place::Forest, OPEN_TOP, ground_variant(IVec2::new(0, 1)))
            )
        ]
    );
}

#[test]
fn given_a_bridge_when_listing_its_tiles_then_it_starts_and_ends_on_a_cloud() {
    let tiles = tiles(&level("S....\n#===#"));

    assert_eq!(
        tiles[1..4],
        [
            (Vec2::new(1.5, 0.5), TileArt::BridgeStart),
            (Vec2::new(2.5, 0.5), TileArt::Bridge),
            (Vec2::new(3.5, 0.5), TileArt::BridgeEnd),
        ]
    );
}

#[test]
fn given_a_bridge_one_tile_long_when_listing_its_tiles_then_it_is_a_start() {
    let tiles = tiles(&level("S..\n#=#"));

    assert_eq!(tiles[1], (Vec2::new(1.5, 0.5), TileArt::BridgeStart));
}

#[test]
fn given_a_bridge_when_the_scenery_is_built_then_its_ends_face_outwards_and_every_piece_knows_its_column()
 {
    let mut app = app_without_day();
    let art = Art {
        bridge: Handle::Uuid(Uuid::from_u128(1), PhantomData),
        bridge_end: Handle::Uuid(Uuid::from_u128(2), PhantomData),
        ..Art::default()
    };
    app.insert_resource(art.clone());
    app.insert_resource(Day::new(level("S....\n#===#")));
    app.world_mut().write_message(DayStarted);

    app.update();

    let mut drawn: Vec<(i32, Handle<Image>, bool)> = app
        .world_mut()
        .query::<(&BridgeTile, &Sprite)>()
        .iter(app.world())
        .map(|(tile, sprite)| (tile.column, sprite.image.clone(), sprite.flip_x))
        .collect();
    drawn.sort_by_key(|(column, _, _)| *column);
    assert_eq!(
        drawn,
        vec![
            (1, art.bridge_end.clone(), false),
            (2, art.bridge, false),
            (3, art.bridge_end, true),
        ]
    );
}

#[test]
fn given_some_time_when_the_camera_follows_in_height_then_it_glides_towards_the_target() {
    assert!((follow_height(2.0, 6.0, 0.0) - 2.0).abs() < f32::EPSILON);
    assert!((follow_height(2.0, 6.0, 10.0) - 6.0).abs() < 1e-4);
    let half = (2.0_f32).ln() / CAMERA_RISE_RATE;
    assert!((follow_height(2.0, 6.0, half) - 4.0).abs() < 1e-4);
    assert!((follow_height(6.0, 2.0, half) - 4.0).abs() < 1e-4);
}

#[test]
fn given_a_dinoshark_jumping_when_frames_go_by_then_the_camera_rises_after_it_without_jumping() {
    let mut app = app_on("......\n......\nS.....\n######");
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(50),
    ));
    let start = camera_translation(&mut app).y;
    let mut day = app.world_mut().resource_mut::<Day>();
    for _ in 0..20 {
        day.previous_position = day.simulation.dinoshark().position.to_vec2();
        day.simulation
            .step(Intent::new(dinoshark_core::Horizontal::Still, true));
    }

    app.update();
    app.update();

    let target = dinoshark_translation(&mut app).y + CAMERA_LIFT;
    let camera = camera_translation(&mut app).y;
    assert!(
        start < camera && camera < target,
        "{start} {camera} {target}"
    );
}

#[test]
fn given_a_level_with_critters_when_the_scenery_is_built_then_each_critter_and_tile_knows_where_it_is()
 {
    let mut app = app_on("S.G.L\n#####");

    let mut critters: Vec<(CritterSprite, Vec3)> = app
        .world_mut()
        .query::<(&CritterSprite, &Transform)>()
        .iter(app.world())
        .map(|(critter, transform)| (*critter, transform.translation))
        .collect();
    critters.sort_by_key(|(critter, _)| critter.0);
    assert_eq!(
        critters,
        vec![
            (CritterSprite(0), Vec3::new(2.5, 1.0, 0.8)),
            (CritterSprite(1), Vec3::new(4.5, 1.0, 0.8))
        ]
    );
    let tiles: Vec<IVec2> = app
        .world_mut()
        .query::<&TileSprite>()
        .iter(app.world())
        .map(|tile| tile.0)
        .collect();
    assert_eq!(tiles.len(), 5 + 2);
    assert!(tiles.contains(&IVec2::new(4, 0)));
}

#[test]
fn given_a_level_with_a_bed_when_the_scenery_is_built_then_the_bed_stands_on_its_tile_and_its_front_waits_hidden()
 {
    let mut app = app_on("S.B\n###");

    let foot = app
        .world_mut()
        .query_filtered::<(&Transform, &Anchor), With<Bed>>()
        .single(app.world())
        .unwrap();
    assert_eq!(foot.0.translation, Vec3::new(2.5, 1.0, 0.0));
    assert_eq!(*foot.1, Anchor::BOTTOM_CENTER);
    let beds: Vec<Vec2> = app
        .world_mut()
        .query::<&Sprite>()
        .iter(app.world())
        .filter_map(|sprite| sprite.custom_size)
        .filter(|size| *size == BED_SIZE)
        .collect();
    // Il letto, la coperta e la pediera sono della stessa misura.
    assert_eq!(beds.len(), 3);
    let mut covers = app
        .world_mut()
        .query_filtered::<(&Transform, &Visibility, &Anchor), Or<(With<Blanket>, With<Footboard>)>>(
        );
    let mut heights = Vec::new();
    for (transform, visibility, anchor) in covers.iter(app.world()) {
        assert_eq!(transform.translation.truncate(), Vec2::ZERO);
        assert_eq!(*visibility, Visibility::Hidden);
        assert_eq!(*anchor, Anchor::BOTTOM_CENTER);
        heights.push(transform.translation.z);
    }
    heights.sort_by(f32::total_cmp);
    assert_eq!(heights, [1.5, 1.6]);
}

#[test]
fn given_a_floating_platform_when_finding_its_open_sides_then_its_ends_and_underside_are_free() {
    let level = level("S....\n.###.\n.....\n#####");

    assert_eq!(open_sides(&level, 1, 2), OPEN_TOP | OPEN_BOTTOM | OPEN_LEFT);
    assert_eq!(open_sides(&level, 2, 2), OPEN_TOP | OPEN_BOTTOM);
    assert_eq!(
        open_sides(&level, 3, 2),
        OPEN_TOP | OPEN_BOTTOM | OPEN_RIGHT
    );
    assert_eq!(
        open_sides(&level, 0, 0),
        OPEN_TOP,
        "ai lati e sotto il mondo continua"
    );
}

#[test]
fn given_the_drawings_when_asking_for_a_ground_tile_then_each_place_and_combination_has_its_own() {
    let art = Art {
        grounds: vec![grounds(0), [grounds(100), grounds(116)].concat()],
        ..Art::default()
    };

    assert_eq!(art.ground(Place::Beach, 5, 0), uuid(6));
    assert_eq!(art.ground(Place::Forest, 5, 0), uuid(106));
    // La seconda variante viene dopo le prime 16; se manca, si usa la prima.
    assert_eq!(art.ground(Place::Forest, 5, 1), uuid(122));
    assert_eq!(art.ground(Place::Beach, 5, 1), uuid(6));
    assert_eq!(art.ground(Place::Beach, 16, 0), Handle::default());
    assert_eq!(art.ground(Place::Snow, 0, 0), Handle::default());
    assert_eq!(
        crate::art::ground_path(Place::Snow, 9, 0),
        "art/ground/snow/ground_09.svg"
    );
    assert_eq!(
        crate::art::ground_path(Place::Beach, 3, 1),
        "art/ground/beach/ground_03_b.svg"
    );
}

#[test]
fn given_a_row_of_ground_when_choosing_variants_then_both_appear_without_a_regular_pattern() {
    let variants: Vec<u8> = (0..20).map(|x| ground_variant(IVec2::new(x, 3))).collect();
    assert!(variants.contains(&0) && variants.contains(&1));
    assert!(variants.windows(2).any(|pair| pair[0] == pair[1]));
    assert!(variants.windows(2).any(|pair| pair[0] != pair[1]));
}

fn uuid(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

/// Sedici caselle di terra finte, numerate da `first + 1`.
fn grounds(first: u128) -> Vec<Handle<Image>> {
    (0..16).map(|n| uuid(first + n + 1)).collect()
}
