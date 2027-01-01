use dinoshark_core::Level;

use super::*;
use crate::anim::{AnimPlugin, Frame, frame_path};
use crate::day::DayPlugin;
use crate::svg_asset::rasterize;
use crate::view::DINOSHARK_SIZE;
use crate::water::Drop;

const WHOLE_LIFE: u32 = BUBBLE_TICKS + POP_TICKS;

/// I punti disegnati di un fotogramma, rispetto al centro della bolla.
fn drawn_points(frame: Frame) -> Vec<Vec2> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/");
    let svg = std::fs::read(format!("{root}{}", frame_path(frame))).unwrap();
    let image = rasterize(&svg, 1.0).unwrap();
    let (size, data) = (image.size(), image.data.unwrap());
    let pixels = data.as_chunks::<4>().0.iter().zip(0_u32..);
    pixels
        .filter(|(pixel, _)| pixel[3] > 40)
        .map(|(_, index)| {
            let at = UVec2::new(index % size.x, index / size.x).as_vec2() / size.as_vec2();
            let feet = Vec2::new(at.x - 0.5, 1.0 - at.y) * DINOSHARK_SIZE;
            feet - Vec2::new(0.0, MIDDLE)
        })
        .collect()
}

#[test]
fn given_any_pose_when_the_bubble_trembles_then_the_whole_dinoshark_stays_inside() {
    for frame in Frame::ALL {
        let points = drawn_points(frame);
        for age in 0..BUBBLE_TICKS {
            let glass = Bubble(age).stretch() * RADIUS;
            let out = points.iter().find(|at| (**at / glass).length() > 1.0);
            assert_eq!(out, None, "{frame:?} al passo {age}");
        }
    }
}

#[test]
fn given_a_bubble_when_it_floats_then_it_never_goes_into_the_ground() {
    for age in 0..BUBBLE_TICKS {
        let bubble = Bubble(age);
        let bottom = MIDDLE + bubble.lift() - RADIUS * bubble.stretch().y;
        assert!(bottom > -0.06, "{bottom} al passo {age}");
    }
}

#[test]
fn given_a_bubble_when_it_pops_then_it_grows_fades_and_lets_the_dinoshark_down() {
    let (whole, gone) = (Bubble(BUBBLE_TICKS), Bubble(WHOLE_LIFE));

    assert!((whole.alpha() - 1.0).abs() < 1e-6 && gone.alpha().abs() < 1e-6);
    assert!(gone.stretch().x > whole.stretch().x);
    assert!(whole.lift() > 0.4 && gone.lift().abs() < 1e-6);
}

fn app() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, AnimPlugin, BubblePlugin))
        .init_resource::<Art>()
        .insert_resource(Day::new(Level::from_ascii("S..\n###").unwrap()));
    let dinoshark = app
        .world_mut()
        .spawn((DinosharkSprite, Transform::default(), Visibility::default()))
        .id();
    let body = app
        .world_mut()
        .spawn((
            DinosharkBody,
            Sprite::default(),
            Transform::default(),
            ChildOf(dinoshark),
        ))
        .id();
    (app, dinoshark, body)
}

fn fall(app: &mut App) {
    app.world_mut().write_message(DayEvent(Event::FellInPit));
    tick(app, 1);
}

fn tick(app: &mut App, ticks: u32) {
    for _ in 0..ticks {
        app.world_mut().run_schedule(FixedPostUpdate);
    }
}

fn ages(app: &mut App) -> Vec<u32> {
    let mut bubbles = app.world_mut().query::<&Bubble>();
    bubbles.iter(app.world()).map(|bubble| bubble.0).collect()
}

fn height(app: &App, body: Entity) -> f32 {
    app.world().get::<Transform>(body).unwrap().translation.y
}

#[test]
fn given_a_fall_in_a_pit_when_the_dinoshark_is_rescued_then_the_bubble_holds_it_up_and_then_pops() {
    let (mut app, dinoshark, body) = app();
    app.world_mut().write_message(DayEvent(Event::Jumped));
    tick(&mut app, 1);
    assert_eq!(ages(&mut app), []);

    fall(&mut app);
    // Un altro dinoshark, arrivato dopo, non ha la bolla e resta a terra.
    let stranger = app.world_mut().spawn(DinosharkSprite).id();
    let other = (DinosharkBody, Transform::default(), ChildOf(stranger));
    let other = app.world_mut().spawn(other).id();
    app.world_mut().run_schedule(PostUpdate);
    assert!(height(&app, other).abs() < 1e-6);

    assert_eq!(ages(&mut app), [0]);
    assert!(app.world().get::<Children>(dinoshark).unwrap().len() > 1);
    assert!(height(&app, body) > 0.4);

    tick(&mut app, BUBBLE_TICKS);
    let mut drops = app.world_mut().query::<&Drop>();
    assert!(drops.iter(app.world()).count() >= POP_DROPS);
    tick(&mut app, POP_TICKS);
    app.world_mut().run_schedule(PostUpdate);

    assert_eq!(ages(&mut app), []);
    assert!(height(&app, body) < 0.1);
}

#[test]
fn given_a_bubble_when_the_dinoshark_is_rescued_again_then_there_is_only_the_new_one() {
    let (mut app, ..) = app();
    fall(&mut app);
    tick(&mut app, 20);

    fall(&mut app);

    assert_eq!(ages(&mut app), [0]);
}

#[test]
fn given_time_going_by_when_the_bubble_is_drawn_then_the_soap_colours_turn_inside_the_glass() {
    let (mut app, ..) = app();
    fall(&mut app);
    tick(&mut app, 15);
    app.world_mut().run_schedule(PostUpdate);

    let mut film = app.world_mut().query_filtered::<&Transform, With<Film>>();
    let turned = film.single(app.world()).unwrap().rotation;

    assert!(turned.angle_between(Quat::IDENTITY) > 0.5);
}

#[test]
fn given_a_bubble_when_the_dinoshark_falls_in_the_water_again_then_it_pops_at_once() {
    let (mut app, ..) = app();
    fall(&mut app);
    tick(&mut app, 5);

    app.insert_resource(Wet(true));
    tick(&mut app, 1);

    assert!(ages(&mut app).is_empty(), "non resta vuota sulla sponda");
    let mut drops = app.world_mut().query::<&Drop>();
    assert_eq!(drops.iter(app.world()).count(), POP_DROPS);
}
