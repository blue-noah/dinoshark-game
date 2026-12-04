use super::*;
use crate::day::DayPlugin;

#[test]
fn given_a_new_wobble_when_measuring_its_scale_then_it_has_the_full_shape() {
    assert_eq!(Wobble::new(STRETCH).scale(), STRETCH);
}

#[test]
fn given_a_finished_wobble_when_measuring_its_scale_then_it_is_back_to_normal() {
    let finished = Wobble {
        shape: SQUASH,
        ticks_left: 0,
    };

    assert_eq!(finished.scale(), Vec2::ONE);
}

#[test]
fn given_a_wobble_half_way_when_measuring_its_scale_then_it_is_half_way_back() {
    let half = Wobble {
        shape: SQUASH,
        ticks_left: WOBBLE_TICKS / 2,
    };

    assert_eq!(half.scale(), (Vec2::ONE + SQUASH) / 2.0);
}

fn app_with_dinoshark() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, FeedbackPlugin));
    let dinoshark = app
        .world_mut()
        .spawn((DinosharkSprite, Transform::default()))
        .id();
    (app, dinoshark)
}

fn happens(app: &mut App, event: Event) {
    app.world_mut().write_message(DayEvent(event));
    tick(app, 1);
}

fn tick(app: &mut App, ticks: u32) {
    for _ in 0..ticks {
        app.world_mut().run_schedule(FixedPostUpdate);
    }
}

fn scale(app: &App, dinoshark: Entity) -> Vec2 {
    app.world()
        .get::<Transform>(dinoshark)
        .unwrap()
        .scale
        .truncate()
}

fn bubbles(app: &mut App) -> usize {
    app.world_mut().query::<&Bubble>().iter(app.world()).count()
}

#[test]
fn given_a_jump_when_the_next_step_is_drawn_then_the_dinoshark_is_stretched() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::Jumped);

    let stretched = scale(&app, dinoshark);
    assert!(stretched.y > 1.0 && stretched.x < 1.0, "{stretched}");
}

#[test]
fn given_a_landing_when_the_next_step_is_drawn_then_the_dinoshark_is_squashed() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::Landed);

    let squashed = scale(&app, dinoshark);
    assert!(squashed.x > 1.0 && squashed.y < 1.0, "{squashed}");
}

#[test]
fn given_a_wobble_when_its_time_is_over_then_the_dinoshark_has_its_normal_shape_again() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::Landed);
    tick(&mut app, WOBBLE_TICKS - 1);

    assert_eq!(scale(&app, dinoshark), Vec2::ONE);
    assert!(app.world().get::<Wobble>(dinoshark).is_none());
}

#[test]
fn given_a_fall_in_a_pit_when_the_dinoshark_is_rescued_then_a_bubble_wraps_it_for_a_while() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::FellInPit);

    assert_eq!(bubbles(&mut app), 1);
    let children = app.world().get::<Children>(dinoshark).unwrap();
    assert_eq!(children.len(), 1);
    tick(&mut app, BUBBLE_TICKS - 2);
    assert_eq!(bubbles(&mut app), 1);
    tick(&mut app, 1);
    assert_eq!(bubbles(&mut app), 0);
}

#[test]
fn given_the_bed_reached_when_the_next_step_is_drawn_then_the_dinoshark_keeps_its_shape() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::ReachedBed);

    assert_eq!(scale(&app, dinoshark), Vec2::ONE);
    assert_eq!(bubbles(&mut app), 0);
}
