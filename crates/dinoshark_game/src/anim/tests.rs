use std::marker::PhantomData;
use std::time::Duration;

use bevy::asset::uuid::Uuid;
use bevy::time::TimeUpdateStrategy;
use dinoshark_core::{Food, Horizontal, Intent, Level};

use super::*;

#[test]
fn given_the_frames_when_naming_them_then_each_has_its_own_drawing() {
    let mut paths: Vec<String> = Frame::ALL.iter().map(|frame| frame_path(*frame)).collect();
    paths.dedup();

    assert_eq!(paths.len(), Frame::ALL.len());
    assert_eq!(frame_path(Frame::Walk2), "art/dinoshark/walk_2.svg");
    for (index, frame) in Frame::ALL.iter().enumerate() {
        assert_eq!(frame.index(), index);
    }
}

#[test]
fn given_a_dinoshark_in_the_air_when_choosing_the_frame_then_it_jumps_going_up_and_falls_coming_down()
 {
    assert_eq!(pose(Vec2::new(3.0, 2.0), false, 0.0, 0.0), Frame::Jump);
    assert_eq!(pose(Vec2::new(3.0, -2.0), false, 0.0, 0.0), Frame::Fall);
    assert_eq!(pose(Vec2::ZERO, false, 0.0, 0.0), Frame::Fall);
}

#[test]
fn given_a_walking_dinoshark_when_choosing_the_frame_then_the_steps_follow_the_road_walked() {
    let walking = Vec2::new(-4.0, 0.0);

    assert_eq!(pose(walking, true, 0.0, 0.0), Frame::Walk0);
    assert_eq!(pose(walking, true, 0.15, 0.0), Frame::Walk1);
    assert_eq!(pose(walking, true, 0.3, 0.0), Frame::Walk2);
    assert_eq!(pose(walking, true, 0.55, 0.0), Frame::Walk4);
    assert_eq!(pose(walking, true, 0.8, 0.0), Frame::Walk6);
    assert_eq!(pose(walking, true, 1.1, 0.0), Frame::Walk0);
    assert_eq!(pose(walking, true, 0.999_999_9, 0.0), Frame::Walk7);
}

#[test]
fn given_a_still_dinoshark_when_choosing_the_frame_then_it_breathes_slowly() {
    let still = Vec2::new(0.2, 0.0);

    assert_eq!(pose(still, true, 0.0, 0.0), Frame::Stand);
    assert_eq!(pose(still, true, 0.0, 0.9), Frame::Breathe);
    assert_eq!(pose(still, true, 0.0, 1.7), Frame::Stand);
}

#[test]
fn given_the_frames_when_measuring_the_bob_then_the_body_rises_while_legs_pass_under() {
    for frame in Frame::ALL {
        let expected = match frame.name() {
            "walk_2" | "walk_6" => WALK_BOB,
            "walk_1" | "walk_3" | "walk_5" | "walk_7" => WALK_BOB / 2.0,
            _ => 0.0,
        };
        assert!((bob(frame) - expected).abs() < f32::EPSILON, "{frame:?}");
    }
}

#[test]
fn given_the_speed_when_tilting_then_the_snout_rises_going_up_and_drops_less_coming_down() {
    assert!(tilt(5.0, true).abs() < f32::EPSILON);
    assert!((tilt(5.0, false) - 0.125).abs() < 1e-6);
    assert!((tilt(100.0, false) - MOST_TILT).abs() < 1e-6);
    assert!((tilt(-100.0, false) + MOST_TILT / 2.0).abs() < 1e-6);
}

#[test]
fn given_a_tilt_to_reach_when_time_goes_by_then_the_body_gets_there_smoothly() {
    assert!((follow_tilt(0.1, 0.3, 0.0) - 0.1).abs() < 1e-6);
    let soon = follow_tilt(0.0, 0.3, 0.05);
    assert!(soon > 0.1 && soon < 0.2, "{soon}");
    assert!((follow_tilt(0.0, 0.3, 5.0) - 0.3).abs() < 1e-6);
}

#[test]
fn given_time_going_by_when_watching_the_eyes_then_they_blink_briefly_now_and_then() {
    assert!(!blinking(0.0));
    assert!(!blinking(2.9));
    assert!(blinking(3.0));
    assert!(!blinking(3.2));
    assert!(blinking(6.15));
}

#[test]
fn given_a_mouthful_when_chewing_then_the_mouth_opens_and_closes_until_it_is_done() {
    assert!(mouth_open(0.6));
    assert!(!mouth_open(0.55));
    assert!(mouth_open(0.05));
    assert!(!mouth_open(0.0));
}

#[test]
fn given_the_foods_when_they_float_then_they_stay_close_each_at_its_own_time() {
    for step in 0..50 {
        #[allow(clippy::cast_precision_loss)]
        let seconds = step as f32 * 0.1;
        assert!(food_bob(seconds, 3).abs() <= FOOD_BOB + 1e-6);
    }
    assert!((food_bob(0.4, 0) - FOOD_BOB).abs() < 1e-6);
    assert!((food_bob(0.4, 0) - food_bob(0.4, 1)).abs() > 1e-3);
}

#[test]
fn given_the_night_going_by_when_a_period_starts_then_a_new_z_is_due() {
    assert!(snore_due(1.0, 1.2));
    assert!(!snore_due(0.2, 0.5));
    assert!(snore_due(2.1, 2.3));
}

#[test]
fn given_a_z_when_it_flies_then_it_rises_and_drifts_away() {
    assert_eq!(snore_offset(0.0), Vec2::ZERO);
    let later = snore_offset(1.0);
    assert!(later.y > 0.5 && later.x > 0.0, "{later}");
}

#[test]
fn given_a_dinoshark_walking_when_counting_steps_then_the_cycles_grow_with_the_road_either_way() {
    let first = Stride::default().walk_to(2.0);
    assert!(first.cycles.abs() < f32::EPSILON);
    assert_eq!(first.last_x, Some(2.0));

    let forward = first.walk_to(2.0 + STRIDE_TILES);
    let back = forward.walk_to(2.0);

    assert!((forward.cycles - 1.0).abs() < 1e-5);
    assert!((back.cycles - 2.0).abs() < 1e-5);
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

fn art() -> Art {
    Art {
        frames: (0..12).map(|n| handle(100 + n)).collect(),
        blink: handle(1),
        gnam: handle(2),
        z: handle(3),
        ..Art::default()
    }
}

struct Scene {
    app: App,
    body: Entity,
    food: Entity,
}

fn scene(level: &str, step: Duration) -> Scene {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AnimPlugin))
        .add_message::<DayEvent>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(step))
        .insert_resource(art())
        .insert_resource(Day::new(Level::from_ascii(level).unwrap()));
    let mut body = Entity::PLACEHOLDER;
    app.world_mut()
        .spawn((DinosharkSprite, Transform::from_xyz(1.0, 1.0, 1.0)))
        .with_children(|dinoshark| {
            body = dinoshark
                .spawn((DinosharkBody, Sprite::default(), Transform::default()))
                .id();
        });
    let food = app
        .world_mut()
        .spawn((FoodSprite(0), Transform::default()))
        .id();
    app.update();
    Scene { app, body, food }
}

fn visible<T: Component>(app: &mut App) -> bool {
    let visibility = app
        .world_mut()
        .query_filtered::<&Visibility, With<T>>()
        .single(app.world())
        .unwrap();
    *visibility != Visibility::Hidden
}

fn step(app: &mut App, horizontal: Horizontal, jump: bool, ticks: usize) {
    let mut day = app.world_mut().resource_mut::<Day>();
    for _ in 0..ticks {
        day.simulation.step(Intent::new(horizontal, jump));
    }
}

const ROAD: &str = "S.*.......B\n###########";

#[test]
fn given_a_new_dinoshark_when_it_is_drawn_then_it_gets_a_closed_eyelid_and_an_open_mouth_hidden() {
    let mut scene = scene(ROAD, Duration::ZERO);
    let app = &mut scene.app;

    assert!(app.world().get::<Stride>(scene.body).is_some());
    assert_eq!(app.world().get::<Chewing>(scene.body), Some(&Chewing(0.0)));
    assert!(!visible::<Eyelid>(app));
    assert!(!visible::<Mouth>(app));
    let parts: Vec<Handle<Image>> = app
        .world_mut()
        .query_filtered::<&Sprite, Or<(With<Eyelid>, With<Mouth>)>>()
        .iter(app.world())
        .map(|sprite| sprite.image.clone())
        .collect();
    assert_eq!(parts.len(), 2);
    assert!(parts.contains(&handle(1)) && parts.contains(&handle(2)));
}

#[test]
fn given_a_dinoshark_standing_when_a_frame_is_drawn_then_it_stands_on_its_feet() {
    let mut scene = scene(ROAD, Duration::ZERO);
    step(&mut scene.app, Horizontal::Still, false, 2);
    scene.app.update();

    let sprite = scene.app.world().get::<Sprite>(scene.body).unwrap();
    assert_eq!(sprite.image, handle(100));
}

#[test]
fn given_a_dinoshark_walking_when_frames_go_by_then_it_takes_steps() {
    let mut scene = scene(ROAD, Duration::ZERO);
    let mut seen = Vec::new();
    for _ in 0..40 {
        step(&mut scene.app, Horizontal::Right, false, 1);
        scene.app.update();
        let sprite = scene.app.world().get::<Sprite>(scene.body).unwrap();
        seen.push(sprite.image.clone());
    }

    for walk in 102..110 {
        assert!(seen.contains(&handle(walk)), "manca il passo {walk}");
    }
    let stride = scene.app.world().get::<Stride>(scene.body).unwrap();
    assert!(stride.cycles > 1.0);
}

#[test]
fn given_a_dinoshark_jumping_when_a_frame_is_drawn_then_it_takes_the_jump_pose() {
    let mut scene = scene(ROAD, Duration::ZERO);
    step(&mut scene.app, Horizontal::Still, true, 3);

    scene.app.update();

    let sprite = scene.app.world().get::<Sprite>(scene.body).unwrap();
    assert_eq!(sprite.image, handle(110));
}

#[test]
fn given_a_dinoshark_jumping_when_a_frame_is_drawn_then_the_snout_rises_whichever_way_it_faces() {
    for facing in [1.0, -1.0] {
        let mut scene = scene(ROAD, Duration::from_millis(50));
        let mut body = scene
            .app
            .world_mut()
            .get_mut::<Transform>(scene.body)
            .unwrap();
        body.scale.x = facing;
        step(&mut scene.app, Horizontal::Still, true, 3);

        scene.app.update();

        let body = scene.app.world().get::<Transform>(scene.body).unwrap();
        // La direzione del muso: verso destra nel disegno, allo specchio se guarda a sinistra.
        let snout = body.rotation * Vec3::new(facing, 0.0, 0.0);
        assert!(snout.y > 0.02, "{facing}: {snout}");
    }
}

#[test]
fn given_a_mouthful_when_frames_go_by_then_the_dinoshark_chews_and_then_stops() {
    let mut scene = scene(ROAD, Duration::ZERO);
    scene
        .app
        .world_mut()
        .write_message(DayEvent(Event::Ate(Food::Strawberry)));

    scene.app.update();
    assert!(visible::<Mouth>(&mut scene.app));

    scene
        .app
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
    for _ in 0..4 {
        scene.app.update();
    }
    assert!(!visible::<Mouth>(&mut scene.app));
    assert_eq!(
        scene.app.world().get::<Chewing>(scene.body),
        Some(&Chewing(0.0))
    );
}

#[test]
fn given_other_news_of_the_day_when_frames_go_by_then_the_dinoshark_does_not_chew() {
    let mut scene = scene(ROAD, Duration::ZERO);
    scene.app.world_mut().write_message(DayEvent(Event::Jumped));

    scene.app.update();

    assert!(!visible::<Mouth>(&mut scene.app));
}

#[test]
fn given_the_foods_when_frames_go_by_then_they_float_around_their_tile() {
    let mut scene = scene(ROAD, Duration::from_millis(300));
    scene.app.update();

    let elapsed = scene.app.world().resource::<Time>().elapsed_secs();
    let y = scene
        .app
        .world()
        .get::<Transform>(scene.food)
        .unwrap()
        .translation
        .y;
    assert!((y - (1.5 + food_bob(elapsed, 0))).abs() < 1e-5, "{y}");
}

fn asleep(level: &str, step_time: Duration) -> Scene {
    let mut scene = scene(level, step_time);
    step(&mut scene.app, Horizontal::Right, false, 200);
    assert!(scene.app.world().resource::<Day>().simulation.day_over());
    scene
}

#[test]
fn given_the_dinoshark_in_bed_when_a_frame_is_drawn_then_its_eyes_are_closed() {
    let mut scene = asleep("S.B\n###", Duration::ZERO);

    scene.app.update();

    assert!(visible::<Eyelid>(&mut scene.app));
}

fn snores(app: &mut App) -> Vec<Snore> {
    app.world_mut()
        .query::<&Snore>()
        .iter(app.world())
        .copied()
        .collect()
}

#[test]
fn given_the_dinoshark_awake_when_time_goes_by_then_no_z_flies() {
    let mut scene = scene(ROAD, Duration::from_millis(500));
    for _ in 0..6 {
        scene.app.update();
    }

    assert_eq!(snores(&mut scene.app), [] as [Snore; 0]);
}

#[test]
fn given_the_dinoshark_asleep_when_the_night_goes_by_then_zs_rise_and_fade_away() {
    // Il tempo virtuale avanza al massimo di un quarto di secondo per fotogramma.
    let mut scene = asleep("S.B\n###", Duration::from_millis(250));
    for _ in 0..6 {
        scene.app.update();
    }
    let first = snores(&mut scene.app);
    assert_ne!(first, [] as [Snore; 0]);
    let from = first[0].from;
    assert!((from - Vec2::new(1.4, 1.9)).length() < 1e-5, "{from}");

    for _ in 0..40 {
        scene.app.update();
    }
    let later = snores(&mut scene.app);
    assert!(later.iter().all(|snore| snore.age < SNORE_SECONDS));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at_most = (SNORE_SECONDS / SNORE_EVERY).ceil() as usize + 1;
    assert!(
        !later.is_empty() && later.len() <= at_most,
        "{}",
        later.len()
    );
    let sprites: Vec<(Transform, Color)> = scene
        .app
        .world_mut()
        .query_filtered::<(&Transform, &Sprite), With<Snore>>()
        .iter(scene.app.world())
        .map(|(transform, sprite)| (*transform, sprite.color))
        .collect();
    for ((transform, color), snore) in sprites.iter().zip(&later) {
        assert!(color.alpha() <= 1.0);
        assert!(transform.translation.y >= snore.from.y - 1e-5);
    }
}

#[test]
fn given_a_new_dinoshark_when_it_is_drawn_then_its_nightcap_waits_hidden_above_its_head() {
    let mut scene = scene(ROAD, Duration::ZERO);
    let app = &mut scene.app;

    let (transform, visibility) = app
        .world_mut()
        .query_filtered::<(&Transform, &Visibility), With<Nightcap>>()
        .single(app.world())
        .unwrap();
    assert_eq!(transform.translation, Vec3::new(0.0, CAP_DROP, 0.06));
    assert_eq!(*visibility, Visibility::Hidden);
}

#[test]
fn given_the_dinoshark_in_bed_when_a_frame_is_drawn_then_it_breathes_still_whatever_its_last_step()
{
    let mut scene = scene("S.B....\n#######", Duration::from_millis(100));
    while !scene.app.world().resource::<Day>().simulation.day_over() {
        step(&mut scene.app, Horizontal::Right, false, 1);
    }

    scene.app.update();

    let world = scene.app.world();
    let cycles = world.get::<Stride>(scene.body).unwrap().cycles;
    let elapsed = world.resource::<Time>().elapsed_secs();
    let expected = art().frame(pose(Vec2::ZERO, true, cycles, elapsed));
    assert_eq!(world.get::<Sprite>(scene.body).unwrap().image, expected);
    assert!(
        world
            .resource::<Day>()
            .simulation
            .dinoshark()
            .velocity
            .x
            .to_f32()
            > 0.0
    );
}
