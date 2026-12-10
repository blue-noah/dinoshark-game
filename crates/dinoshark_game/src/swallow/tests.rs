use dinoshark_core::{Intent, Level};

use super::*;
use crate::art::Art;
use crate::feedback::Sparkle;

#[test]
fn given_a_meal_when_it_flies_then_it_speeds_up_arcs_shrinks_and_spins_until_the_mouth() {
    assert_eq!(flight(0.0), (0.0, 0.0, 1.0, 0.0));
    let (along, lift, scale, turn) = flight(SWALLOW_SECONDS / 2.0);
    assert!((along - 0.25).abs() < 1e-6);
    assert!((lift - ARC).abs() < 1e-6);
    assert!((scale - f32::midpoint(1.0, LAST_SCALE)).abs() < 1e-6);
    assert!((turn - PI).abs() < 1e-5);
    let (along, lift, scale, _) = flight(SWALLOW_SECONDS * 2.0);
    assert!((along - 1.0).abs() < f32::EPSILON && lift.abs() < 1e-5);
    assert!((scale - LAST_SCALE).abs() < 1e-6);
}

struct Meal {
    app: App,
    eaten: Entity,
    other: Entity,
}

/// Il dinoshark parte sopra una fragola: il primo passo la mangia.
fn meal(step: std::time::Duration, facing: f32) -> Meal {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, SwallowPlugin))
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step))
        .init_resource::<Art>()
        .insert_resource(crate::day::Day::new(
            Level::from_ascii("Sf..c\n#####").unwrap(),
        ));
    app.world_mut()
        .spawn((DinosharkSprite, Transform::from_xyz(1.0, 1.0, 1.0)))
        .with_child((
            DinosharkBody,
            Transform::from_scale(Vec3::new(facing, 1.0, 1.0)),
        ));
    let eaten = app
        .world_mut()
        .spawn((
            FoodSprite(0),
            Transform::from_xyz(1.5, 1.5, 0.5),
            Visibility::Inherited,
        ))
        .id();
    let other = app
        .world_mut()
        .spawn((
            FoodSprite(1),
            Transform::from_xyz(4.5, 1.5, 0.5),
            Visibility::Inherited,
        ))
        .id();
    app.world_mut()
        .resource_mut::<Day>()
        .simulation
        .step(Intent::default());
    Meal { app, eaten, other }
}

fn sparkles(app: &mut App) -> usize {
    app.world_mut()
        .query::<&Sparkle>()
        .iter(app.world())
        .count()
}

#[test]
fn given_a_food_just_eaten_when_frames_go_by_then_it_flies_to_the_mouth_and_crumbles() {
    let mut meal = meal(std::time::Duration::from_millis(100), 1.0);

    meal.app.update();
    meal.app.update();

    let world = meal.app.world();
    let swallowed = *world.get::<Swallowed>(meal.eaten).unwrap();
    assert_eq!(swallowed.from, Vec2::new(1.5, 1.5));
    let transform = world.get::<Transform>(meal.eaten).unwrap();
    let (along, lift, scale, _) = flight(swallowed.seconds);
    let mouth = Vec2::new(1.0, 1.0) + MOUTH;
    let at = swallowed.from.lerp(mouth, along) + Vec2::new(0.0, lift);
    assert!(transform.translation.truncate().distance(at) < 1e-4);
    assert!((transform.translation.z - 0.5).abs() < f32::EPSILON);
    assert!((transform.scale.x - scale).abs() < 1e-6);
    assert!(world.get::<Swallowed>(meal.other).is_none());
    assert_eq!(sparkles(&mut meal.app), 0);

    for _ in 0..5 {
        meal.app.update();
    }

    let world = meal.app.world();
    assert_eq!(
        *world.get::<Visibility>(meal.eaten).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        *world.get::<Visibility>(meal.other).unwrap(),
        Visibility::Inherited
    );
    assert_eq!(sparkles(&mut meal.app), CRUMBS);
}

#[test]
fn given_the_dinoshark_looking_left_when_a_food_flies_then_it_goes_to_the_mouth_on_the_left() {
    let mut meal = meal(std::time::Duration::from_millis(100), -1.0);

    meal.app.update();
    meal.app.update();

    let world = meal.app.world();
    let swallowed = *world.get::<Swallowed>(meal.eaten).unwrap();
    let (along, lift, ..) = flight(swallowed.seconds);
    let mouth = Vec2::new(1.0 - MOUTH.x, 1.0 + MOUTH.y);
    let at = swallowed.from.lerp(mouth, along) + Vec2::new(0.0, lift);
    let transform = world.get::<Transform>(meal.eaten).unwrap();
    assert!(transform.translation.truncate().distance(at) < 1e-4);
}
