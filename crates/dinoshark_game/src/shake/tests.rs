use dinoshark_core::Level;

use super::*;
use crate::anim::AnimPlugin;
use crate::art::Art;

/// Una piattaforma di tre caselle con una fragola sopra, un cibo in aria e uno a terra.
const PLATFORM: &str = "\
...*..
.*....
.###..
......
S...*.
######
";

#[test]
fn given_a_bump_when_time_goes_by_then_the_platform_jumps_up_wobbles_and_settles() {
    assert!(shake_offset(0).abs() < f32::EPSILON);
    assert!(shake_offset(2) > 0.0);
    let highest = (0..SHAKE_TICKS).map(shake_offset).fold(0.0, f32::max);
    assert!(highest <= SHAKE_HEIGHT && highest > SHAKE_HEIGHT * 0.5);
    assert!((0..SHAKE_TICKS).any(|ticks| shake_offset(ticks) < 0.0));
    assert!(shake_offset(SHAKE_TICKS).abs() < 1e-6);
    assert!(shake_offset(SHAKE_TICKS * 3).abs() < 1e-6);
}

#[test]
fn given_a_bumped_tile_when_finding_what_shakes_then_the_whole_platform_and_the_food_on_it_shake() {
    let level = Level::from_ascii(PLATFORM).unwrap();

    let (mut platform, foods) = shaken(&level, IVec2::new(2, 3));
    platform.sort_by_key(|tile| tile.x);

    assert_eq!(
        platform,
        vec![IVec2::new(1, 3), IVec2::new(2, 3), IVec2::new(3, 3)]
    );
    assert_eq!(foods, vec![1]);
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ShakePlugin, AnimPlugin))
        .add_message::<DayEvent>()
        .init_resource::<Art>()
        .insert_resource(Day::new(Level::from_ascii(PLATFORM).unwrap()));
    app
}

fn tile(app: &mut App, at: IVec2) -> Entity {
    app.world_mut()
        .spawn((
            TileSprite(at),
            Transform::from_xyz(0.0, tile_center(at), 0.0),
        ))
        .id()
}

fn food(app: &mut App, index: usize) -> Entity {
    app.world_mut()
        .spawn((FoodSprite(index), Transform::default()))
        .id()
}

fn y(app: &App, entity: Entity) -> f32 {
    app.world().get::<Transform>(entity).unwrap().translation.y
}

fn shaking(app: &App, entity: Entity) -> bool {
    app.world().get::<Shake>(entity).is_some()
}

#[test]
fn given_a_platform_bumped_from_below_when_frames_go_by_then_it_shakes_with_its_food_and_comes_back_in_place()
 {
    let mut app = app();
    let middle = tile(&mut app, IVec2::new(2, 3));
    let edge = tile(&mut app, IVec2::new(3, 3));
    let ground = tile(&mut app, IVec2::new(0, 0));
    let on_platform = food(&mut app, 1);
    let in_the_air = food(&mut app, 0);
    app.world_mut().write_message(DayEvent(Event::Jumped));
    app.world_mut()
        .write_message(DayEvent(Event::Bumped(IVec2::new(2, 3))));

    app.world_mut().run_schedule(FixedPostUpdate);
    app.world_mut().run_schedule(FixedPostUpdate);
    app.update();

    for entity in [middle, edge, on_platform] {
        assert!(shaking(&app, entity));
    }
    assert!(!shaking(&app, ground) && !shaking(&app, in_the_air));
    let lift = shake_offset(app.world().get::<Shake>(middle).unwrap().ticks);
    assert!((y(&app, middle) - (3.5 + lift)).abs() < 1e-5);
    let elapsed = app.world().resource::<Time>().elapsed_secs();
    let floating = 4.5 + crate::anim::food_bob(elapsed, 1);
    assert!((y(&app, on_platform) - (floating + lift)).abs() < 1e-5);

    for _ in 0..SHAKE_TICKS {
        app.world_mut().run_schedule(FixedPostUpdate);
    }
    app.update();

    assert!(!shaking(&app, middle) && !shaking(&app, on_platform));
    assert!((y(&app, middle) - 3.5).abs() < f32::EPSILON);
    assert!((y(&app, edge) - 3.5).abs() < f32::EPSILON);
}
