use dinoshark_core::{Horizontal, Intent, Level};

use super::*;

#[test]
fn given_a_single_food_when_placing_the_row_then_it_sits_in_the_middle() {
    assert_eq!(recap_slot(0, 1), Vec2::new(0.0, ROW_Y));
}

#[test]
fn given_a_few_foods_when_placing_the_row_then_they_are_side_by_side_around_the_middle() {
    let spacing = RECAP_FOOD_SIZE * 1.15;

    assert!((recap_slot(0, 3).x + spacing).abs() < 1e-5);
    assert!(recap_slot(1, 3).x.abs() < 1e-5);
    assert!((recap_slot(2, 3).x - spacing).abs() < 1e-5);
}

#[test]
fn given_many_foods_when_placing_the_row_then_they_squeeze_to_fit() {
    let count = 40;
    let width = recap_slot(count - 1, count).x - recap_slot(0, count).x;

    assert!(width <= ROW_MAX_WIDTH, "{width}");
}

#[test]
fn given_the_foods_of_the_day_when_the_night_goes_by_then_they_appear_one_after_another() {
    assert_eq!(appears_at(0), FIRST_FOOD_TICK);
    assert_eq!(appears_at(2), FIRST_FOOD_TICK + 2 * FOOD_INTERVAL);
    assert_eq!(appears_at(usize::MAX), u32::MAX);
}

#[test]
fn given_a_food_appearing_when_it_pops_then_it_grows_beyond_its_size_and_settles() {
    assert!(pop_scale(0).abs() < f32::EPSILON);
    assert!(pop_scale(POP_TICKS / 2) > 1.0);
    assert!((pop_scale(POP_TICKS) - 1.0).abs() < f32::EPSILON);
    assert!((pop_scale(POP_TICKS * 10) - 1.0).abs() < f32::EPSILON);
}

/// Una giornata finita con fragola e ciliegia mangiate.
fn day_with_a_meal() -> Day {
    let level = Level::from_ascii("S**..B\n######").unwrap();
    let mut day = Day::new(level);
    while !day.simulation.day_over() {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    assert_eq!(day.simulation.meal().len(), 2);
    day
}

fn app(day: Day) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, RecapPlugin))
        .add_message::<DayStarted>()
        .init_resource::<Art>()
        .insert_resource(day);
    app.world_mut().spawn(Camera2d);
    app
}

fn recap(app: &mut App) -> Vec<(RecapFood, f32, bool)> {
    let mut foods: Vec<_> = app
        .world_mut()
        .query::<(&RecapFood, &Transform, Has<ChildOf>)>()
        .iter(app.world())
        .map(|(food, transform, child)| (*food, transform.scale.x, child))
        .collect();
    foods.sort_by_key(|(food, _, _)| food.position);
    foods
}

fn set_night(app: &mut App, ticks: u32) {
    app.world_mut().resource_mut::<Day>().night_ticks = ticks;
    app.update();
}

#[test]
fn given_the_dinoshark_just_asleep_when_the_night_begins_then_the_meal_waits_for_the_dark() {
    let mut app = app(day_with_a_meal());

    set_night(&mut app, FIRST_FOOD_TICK - 1);

    assert_eq!(recap(&mut app), [] as [(RecapFood, f32, bool); 0]);
}

#[test]
fn given_the_night_going_by_when_each_food_is_due_then_it_pops_up_in_the_sky() {
    let mut app = app(day_with_a_meal());

    set_night(&mut app, appears_at(0));
    let first = recap(&mut app);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].0, RecapFood { position: 0 });
    assert!(first[0].1.abs() < f32::EPSILON);
    assert!(first[0].2);

    set_night(&mut app, appears_at(1) + POP_TICKS);
    let both = recap(&mut app);
    assert_eq!(both.len(), 2);
    assert!(
        both.iter()
            .all(|(_, scale, _)| (*scale - 1.0).abs() < f32::EPSILON)
    );

    app.update();
    assert_eq!(recap(&mut app).len(), 2);
}

#[test]
fn given_the_meal_in_the_sky_when_a_new_day_starts_then_it_goes_away() {
    let mut app = app(day_with_a_meal());
    set_night(&mut app, appears_at(5));
    assert_eq!(recap(&mut app).len(), 2);

    let level = Level::from_ascii("S**..B\n######").unwrap();
    app.insert_resource(Day::new(level));
    app.world_mut().write_message(DayStarted);
    app.update();

    assert_eq!(recap(&mut app), [] as [(RecapFood, f32, bool); 0]);
}
