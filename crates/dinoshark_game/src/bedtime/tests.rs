use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use dinoshark_core::{Horizontal, Intent, Level};

use super::*;

#[test]
fn given_the_night_just_started_when_tucking_in_then_the_dinoshark_is_still_where_it_stopped() {
    assert_eq!(
        tucking(0.0),
        Tucking {
            hop: 0.0,
            lift: 0.0,
            blanket: 0.0,
            cap: None
        }
    );
}

#[test]
fn given_the_hop_when_tucking_in_then_the_dinoshark_jumps_up_and_lands_in_bed() {
    let middle = tucking(HOP_SECONDS / 2.0);
    assert!((middle.hop - 0.5).abs() < 1e-6);
    assert!((middle.lift - HOP_HEIGHT).abs() < 1e-6);
    assert!(tucking(HOP_SECONDS / 4.0).hop < 0.25);

    let landed = tucking(HOP_SECONDS);
    assert!((landed.hop - 1.0).abs() < f32::EPSILON);
    assert!(landed.lift.abs() < 1e-5);
    assert!(landed.blanket.abs() < f32::EPSILON);
}

#[test]
fn given_the_dinoshark_in_bed_when_tucking_in_then_the_blanket_rises_fast_and_slows_down() {
    let half = tucking(HOP_SECONDS + TUCK_SECONDS / 2.0).blanket;
    assert!((half - 0.75).abs() < 1e-6);

    let tucked = tucking(HOP_SECONDS + TUCK_SECONDS);
    assert!((tucked.blanket - 1.0).abs() < f32::EPSILON);
    assert_eq!(tucked.cap, Some(CAP_DROP));
}

#[test]
fn given_the_blanket_up_when_the_cap_falls_then_it_hits_the_head_bounces_and_settles() {
    let cap = |falling: f32| {
        tucking(HOP_SECONDS + TUCK_SECONDS + falling * CAP_SECONDS)
            .cap
            .unwrap()
    };

    assert!(cap(CAP_FALL / 2.0) < CAP_DROP && cap(CAP_FALL / 2.0) > CAP_DROP / 2.0);
    assert!(cap(CAP_FALL).abs() < 1e-5);
    let bounce = cap(f32::midpoint(1.0, CAP_FALL));
    assert!((bounce - CAP_BOUNCE).abs() < 1e-5);
    assert!(cap(1.0).abs() < 1e-5);
    assert!(cap(5.0).abs() < 1e-5);
}

#[test]
fn given_the_dinoshark_tucked_in_when_the_night_goes_on_then_the_blanket_breathes() {
    let tucked = HOP_SECONDS + TUCK_SECONDS;
    let full = tucking(tucked + BREATH_SECONDS / 2.0).blanket;
    assert!((full - 1.0 - BREATH_SWELL).abs() < 1e-5);
    let out = tucking(tucked + BREATH_SECONDS).blanket;
    assert!((out - 1.0).abs() < 1e-5);
}

#[test]
fn given_the_time_when_choosing_the_frame_of_the_bed_then_a_breath_goes_through_them_all() {
    let step = BREATH_SECONDS / 8.0;
    let shown: Vec<usize> = (0_u8..9)
        .map(|index| bed_frame((f32::from(index) + 0.5) * step))
        .collect();
    assert_eq!(shown, [0, 1, 2, 3, 4, 5, 6, 7, 0]);
}

#[test]
fn given_the_drawings_when_time_goes_by_then_the_bed_shows_its_next_frames() {
    let mut images = Assets::<Image>::default();
    let art = Art {
        beds: (0..BED_FRAMES)
            .map(|_| images.add(Image::default()))
            .collect(),
        ..default()
    };
    let last = art.beds[BED_FRAMES - 1].clone();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BedtimePlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )))
        .insert_resource(art);
    let bed = app.world_mut().spawn((Bed, Sprite::default())).id();

    // Con 0,3 secondi a fotogramma, dopo 2,2 secondi si vede l'ultimo.
    for _ in 0..23 {
        app.update();
    }

    assert_eq!(app.world().get::<Sprite>(bed).unwrap().image, last);
}

struct Bedroom {
    app: App,
    dinoshark: Entity,
    blanket: Entity,
    footboard: Entity,
    cap: Entity,
}

fn bedroom() -> Bedroom {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, BedtimePlugin))
        .insert_resource(Day::new(Level::from_ascii("S..B\n####").unwrap()));
    let dinoshark = app
        .world_mut()
        .spawn((DinosharkSprite, Transform::from_xyz(9.0, 9.0, 1.0)))
        .id();
    let blanket = app
        .world_mut()
        .spawn((Blanket, Transform::default(), Visibility::Inherited))
        .id();
    let footboard = app
        .world_mut()
        .spawn((Footboard, Visibility::Inherited))
        .id();
    let cap = app
        .world_mut()
        .spawn((Nightcap, Transform::default(), Visibility::Inherited))
        .id();
    Bedroom {
        app,
        dinoshark,
        blanket,
        footboard,
        cap,
    }
}

fn transform(app: &App, entity: Entity) -> Transform {
    *app.world().get::<Transform>(entity).unwrap()
}

fn visibility(app: &App, entity: Entity) -> Visibility {
    *app.world().get::<Visibility>(entity).unwrap()
}

fn go_to_bed(app: &mut App, night_ticks: u32) {
    let mut day = app.world_mut().resource_mut::<Day>();
    while !day.simulation.day_over() {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    day.night_ticks = night_ticks;
}

#[test]
fn given_the_day_going_on_when_a_frame_is_drawn_then_blanket_and_cap_are_hidden_and_the_dinoshark_is_left_alone()
 {
    let mut room = bedroom();

    room.app.update();

    assert_eq!(visibility(&room.app, room.blanket), Visibility::Hidden);
    assert_eq!(visibility(&room.app, room.footboard), Visibility::Hidden);
    assert_eq!(visibility(&room.app, room.cap), Visibility::Hidden);
    assert_eq!(
        transform(&room.app, room.dinoshark).translation,
        Vec3::new(9.0, 9.0, 1.0)
    );
}

#[test]
fn given_the_bed_just_reached_when_a_frame_is_drawn_then_the_dinoshark_starts_from_where_it_stopped()
 {
    let mut room = bedroom();
    go_to_bed(&mut room.app, 0);

    room.app.update();

    let stopped = room
        .app
        .world()
        .resource::<Day>()
        .simulation
        .dinoshark()
        .position
        .to_vec2();
    let drawn = transform(&room.app, room.dinoshark).translation;
    assert!((drawn.x - stopped.x).abs() < 0.05, "{drawn}");
    assert!((drawn.z - 1.0).abs() < f32::EPSILON);
    assert_eq!(visibility(&room.app, room.blanket), Visibility::Hidden);
    assert_eq!(visibility(&room.app, room.footboard), Visibility::Hidden);
    assert_eq!(visibility(&room.app, room.cap), Visibility::Hidden);
    assert!((transform(&room.app, room.cap).translation.y - CAP_DROP).abs() < f32::EPSILON);
}

#[test]
fn given_the_night_going_on_when_a_frame_is_drawn_then_the_dinoshark_is_in_bed_tucked_in_with_its_cap()
 {
    let mut room = bedroom();
    go_to_bed(&mut room.app, 200);

    room.app.update();

    let bed = room
        .app
        .world()
        .resource::<Day>()
        .simulation
        .level()
        .bed()
        .unwrap()
        .to_vec2();
    let drawn = transform(&room.app, room.dinoshark).translation;
    assert!(drawn.truncate().distance(bed + ASLEEP) < 1e-4, "{drawn}");
    let swell = transform(&room.app, room.blanket).scale.y - 1.0;
    assert!((0.0..=BREATH_SWELL).contains(&swell), "{swell}");
    assert_eq!(visibility(&room.app, room.footboard), Visibility::Inherited);
    assert_eq!(visibility(&room.app, room.blanket), Visibility::Inherited);
    assert!(transform(&room.app, room.cap).translation.y.abs() < 1e-4);
    assert_eq!(visibility(&room.app, room.cap), Visibility::Inherited);
}
