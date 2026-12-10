use dinoshark_core::Intent;

use super::*;
use crate::art::Art;

/// Un pilastro, un ponte e un burrone: le righe vanno dall'alto in basso.
const GROUND: &str = "\
S.....
.#.==.
......
###.##
";

fn level() -> Level {
    Level::from_ascii(GROUND).unwrap()
}

#[test]
fn given_someone_up_high_when_looking_below_then_the_first_ground_or_bridge_catches_the_shadow() {
    let level = level();

    assert_eq!(ground_below(&level, Vec2::new(1.5, 3.5)), Some(3.0));
    assert_eq!(ground_below(&level, Vec2::new(3.5, 3.0)), Some(3.0));
    assert_eq!(ground_below(&level, Vec2::new(0.5, 3.5)), Some(1.0));
    assert_eq!(ground_below(&level, Vec2::new(0.5, 1.0)), Some(1.0));
}

#[test]
fn given_a_pit_below_when_looking_for_the_ground_then_there_is_none() {
    assert_eq!(ground_below(&level(), Vec2::new(3.5, 1.0)), None);
}

#[test]
fn given_a_height_when_shading_then_the_shadow_gets_smaller_and_lighter_going_up() {
    assert_eq!(shade(0.0), (1.0, SHADOW_ALPHA));
    assert_eq!(shade(-1.0), shade(0.0));
    let (low, low_alpha) = shade(1.0);
    let (high, high_alpha) = shade(3.0);
    assert!(high < low && low < 1.0);
    assert!(high_alpha < low_alpha && low_alpha < SHADOW_ALPHA);
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ShadowPlugin))
        .init_resource::<Art>()
        .insert_resource(Day::new(level()));
    app
}

fn caster(app: &mut App, bundle: impl Bundle, at: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            bundle,
            Transform::from_translation(at.extend(1.0)),
            Visibility::Inherited,
        ))
        .id()
}

fn shadow_of(app: &mut App, of: Entity) -> (Shadow, Transform, Sprite, Visibility) {
    app.world_mut()
        .query::<(&Shadow, &Transform, &Sprite, &Visibility)>()
        .iter(app.world())
        .find(|(shadow, ..)| shadow.of == of)
        .map(|(shadow, transform, sprite, visibility)| {
            (*shadow, *transform, sprite.clone(), *visibility)
        })
        .unwrap()
}

#[test]
fn given_the_scenery_when_it_appears_then_dinoshark_critters_and_food_cast_their_shadows_on_the_ground()
 {
    let mut app = app();
    let dinoshark = caster(&mut app, DinosharkSprite, Vec2::new(0.5, 1.0));
    let critter = caster(&mut app, CritterSprite(0), Vec2::new(1.5, 4.0));
    let food = caster(
        &mut app,
        FoodSprite(0),
        Vec2::new(4.5, 3.0 + FOOD_SIZE / 2.0),
    );

    app.update();

    let (shadow, transform, sprite, visibility) = shadow_of(&mut app, dinoshark);
    assert!((shadow.width - DINOSHARK_SHADOW).abs() < f32::EPSILON);
    assert_eq!(
        transform.translation,
        Vec3::new(0.5, 1.0 - SHADOW_SINK, SHADOW_Z)
    );
    assert_eq!(transform.scale, Vec3::ONE);
    assert_eq!(sprite.color, Color::WHITE.with_alpha(SHADOW_ALPHA));
    assert_eq!(visibility, Visibility::Inherited);

    let (shadow, transform, sprite, _) = shadow_of(&mut app, critter);
    assert!((shadow.width - CRITTER_SHADOW).abs() < f32::EPSILON);
    let (scale, alpha) = shade(1.0);
    assert!((transform.translation.y - (3.0 - SHADOW_SINK)).abs() < 1e-6);
    assert!((transform.scale.x - scale).abs() < 1e-6);
    assert_eq!(sprite.color, Color::WHITE.with_alpha(alpha));

    let (shadow, transform, ..) = shadow_of(&mut app, food);
    assert!((shadow.width - FOOD_SHADOW).abs() < f32::EPSILON);
    assert_eq!(transform.scale, Vec3::ONE);
}

#[test]
fn given_someone_hidden_or_over_a_pit_when_a_frame_is_drawn_then_there_is_no_shadow() {
    let mut app = app();
    let eaten = caster(&mut app, FoodSprite(0), Vec2::new(0.5, 2.0));
    let falling = caster(&mut app, CritterSprite(0), Vec2::new(3.5, 0.5));
    app.world_mut().entity_mut(eaten).insert(Visibility::Hidden);

    app.update();

    assert_eq!(shadow_of(&mut app, eaten).3, Visibility::Hidden);
    assert_eq!(shadow_of(&mut app, falling).3, Visibility::Hidden);
}

#[test]
fn given_the_dinoshark_in_bed_when_a_frame_is_drawn_then_its_shadow_is_gone() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ShadowPlugin))
        .init_resource::<Art>()
        .insert_resource(Day::new(Level::from_ascii("SB\n##").unwrap()));
    let dinoshark = caster(&mut app, DinosharkSprite, Vec2::new(1.5, 1.0));
    let mut day = app.world_mut().resource_mut::<Day>();
    while !day.simulation.day_over() {
        day.simulation
            .step(Intent::new(dinoshark_core::Horizontal::Right, false));
    }

    app.update();

    assert_eq!(shadow_of(&mut app, dinoshark).3, Visibility::Hidden);
}

#[test]
fn given_a_caster_gone_when_a_frame_is_drawn_then_its_shadow_stays_as_it_was() {
    let mut app = app();
    let dinoshark = caster(&mut app, DinosharkSprite, Vec2::new(0.5, 1.0));
    app.update();
    let before = shadow_of(&mut app, dinoshark).1;
    app.world_mut().despawn(dinoshark);

    app.update();

    assert_eq!(shadow_of(&mut app, dinoshark).1, before);
}
