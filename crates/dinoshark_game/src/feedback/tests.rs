use dinoshark_core::{Food, Level, Rainbow};

use super::*;
use crate::day::DayPlugin;

#[test]
fn given_a_new_wobble_when_measuring_its_scale_then_it_has_the_full_shape() {
    assert!(Wobble::new(STRETCH).scale().abs_diff_eq(STRETCH, 1e-6));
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
fn given_a_wobble_half_way_when_measuring_its_scale_then_it_has_bounced_past_the_normal_shape() {
    let half = Wobble {
        shape: SQUASH,
        ticks_left: WOBBLE_TICKS / 2,
    };

    let scale = half.scale();

    assert!(scale.x < 1.0 && scale.y > 1.0, "{scale}");
    assert!(scale.x > 0.9 && scale.y < 1.1, "{scale}");
}

#[test]
fn given_the_dust_of_a_landing_when_listing_its_puffs_then_they_fly_to_both_sides() {
    let puffs = dust_velocities();

    assert_eq!(puffs.len(), DUST_PUFFS * 2);
    assert_eq!(puffs.iter().filter(|puff| puff.x < 0.0).count(), DUST_PUFFS);
    assert!(puffs.iter().all(|puff| puff.y > 0.0));
}

fn app_with_dinoshark() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin, FeedbackPlugin))
        .init_resource::<Art>();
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

fn sparkles(app: &mut App) -> Vec<(Sparkle, Vec3, Color)> {
    app.world_mut()
        .query::<(&Sparkle, &Transform, &Sprite)>()
        .iter(app.world())
        .map(|(sparkle, transform, sprite)| (*sparkle, transform.translation, sprite.color))
        .collect()
}

#[test]
fn given_a_meal_when_the_next_step_is_drawn_then_the_cheeks_puff_and_sparkles_of_its_color_fly() {
    let (mut app, dinoshark) = app_with_dinoshark();

    happens(&mut app, Event::Ate(Food::Carrot));

    let puffed = scale(&app, dinoshark);
    assert!(puffed.x > 1.0 && puffed.y < 1.0, "{puffed}");
    let flying = sparkles(&mut app);
    assert_eq!(flying.len(), MEAL_SPARKLES);
    assert!(flying.iter().all(
        |(_, _, color)| color.to_srgba().with_alpha(1.0) == rainbow(Rainbow::Orange).to_srgba()
    ));
}

#[test]
fn given_sparkles_when_steps_go_by_then_they_fly_fade_and_disappear() {
    let (mut app, _) = app_with_dinoshark();
    happens(&mut app, Event::Ate(Food::Strawberry));
    let (_, first_position, _) = sparkles(&mut app)[0];

    tick(&mut app, 5);
    let (sparkle, position, color) = sparkles(&mut app)[0];
    assert!(
        position.y > first_position.y,
        "la prima scintilla va verso l'alto"
    );
    assert!(color.alpha() < 1.0);
    assert!(sparkle.velocity.y < SPARKLE_SPEED);

    // Il passo del pasto e i 5 successivi contano già: ne manca uno alla fine.
    tick(&mut app, SPARKLE_TICKS - 7);
    assert_eq!(sparkles(&mut app).len(), MEAL_SPARKLES);
    tick(&mut app, 1);
    assert!(sparkles(&mut app).is_empty());
}

#[test]
fn given_a_plate_lit_when_the_dinoshark_wakes_up_then_a_big_burst_of_its_color_shows_at_the_start()
{
    let (mut app, _) = app_with_dinoshark();
    let level = Level::from_ascii("..S\n###").unwrap();
    app.insert_resource(Day::new(level));

    app.world_mut().write_message(PlateLit(Rainbow::Red));
    tick(&mut app, 1);

    let burst = sparkles(&mut app);
    assert_eq!(burst.len(), PLATE_SPARKLES);
    assert!(
        burst
            .iter()
            .all(|(_, position, _)| (position.x - 2.5).abs() < 0.2)
    );
}

#[test]
fn given_a_number_of_sparkles_when_choosing_their_directions_then_they_spread_in_a_circle_from_the_top()
 {
    let directions = sparkle_directions(4);

    assert_eq!(directions.len(), 4);
    assert!((directions[0] - Vec2::Y).length() < 1e-6);
    assert!((directions[1] + Vec2::X).length() < 1e-6);
    assert!((directions[2] + Vec2::Y).length() < 1e-6);
    assert!(
        directions
            .iter()
            .all(|direction| (direction.length() - 1.0).abs() < 1e-6)
    );
}

fn dust(app: &mut App) -> Vec<(Dust, Transform)> {
    app.world_mut()
        .query::<(&Dust, &Transform)>()
        .iter(app.world())
        .map(|(dust, transform)| (*dust, *transform))
        .collect()
}

#[test]
fn given_a_landing_when_ticks_go_by_then_sand_puffs_slide_away_shrinking_and_vanish() {
    let (mut app, _) = app_with_dinoshark();
    happens(&mut app, Event::Landed);
    tick(&mut app, 1);
    let puffs = dust(&mut app);
    assert_eq!(puffs.len(), DUST_PUFFS * 2);

    tick(&mut app, DUST_TICKS / 2);
    let half = dust(&mut app);
    assert!(half.iter().all(|(_, transform)| transform.scale.x < 1.0));
    assert!(
        half.iter()
            .any(|(_, transform)| transform.translation.x < -0.2)
    );
    assert!(
        half.iter()
            .any(|(_, transform)| transform.translation.x > 0.2)
    );

    tick(&mut app, DUST_TICKS);
    assert!(dust(&mut app).is_empty());
}
