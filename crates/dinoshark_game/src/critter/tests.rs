use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use dinoshark_core::{Level, Simulation};

use super::*;
use crate::feedback::Sparkle;

#[test]
fn given_a_demonic_critter_when_time_goes_by_then_it_sways_but_does_not_hop() {
    let mut largest: f32 = 0.0;
    for step in 0..100 {
        #[allow(clippy::cast_precision_loss)]
        let seconds = step as f32 * 0.01;
        let angle = sway(seconds, 0.0, true);
        assert!(angle.abs() <= SWAY + 1e-6);
        largest = largest.max(angle.abs());
        assert!(hop(seconds, 0.0, true).abs() < f32::EPSILON);
    }
    assert!(largest > SWAY * 0.9);
}

#[test]
fn given_a_purified_critter_when_time_goes_by_then_it_hops_happily_and_stands_straight() {
    let mut highest: f32 = 0.0;
    for step in 0..100 {
        #[allow(clippy::cast_precision_loss)]
        let seconds = step as f32 * 0.01;
        let lift = hop(seconds, 0.0, false);
        assert!((0.0..=HOP + 1e-6).contains(&lift));
        highest = highest.max(lift);
        assert!(sway(seconds, 0.0, false).abs() < f32::EPSILON);
    }
    assert!(highest > HOP * 0.9);
}

#[test]
fn given_several_critters_when_animating_them_then_each_has_its_own_timing() {
    assert!(phase(0).abs() < f32::EPSILON);
    assert!((phase(1) - phase(0)).abs() > 0.5);
    assert!((sway(0.3, phase(0), true) - sway(0.3, phase(1), true)).abs() > 1e-3);
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

fn art() -> Art {
    Art {
        critters: vec![handle(1), handle(2)],
        demons: vec![handle(11), handle(12)],
        ..Art::default()
    }
}

fn app(level: &str) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CritterPlugin))
        .add_message::<DayEvent>()
        .insert_resource(art())
        .insert_resource(Day::new(Level::from_ascii(level).unwrap()));
    app
}

fn spawn(app: &mut App, index: usize) -> Entity {
    app.world_mut()
        .spawn((
            CritterSprite(index),
            Sprite::default(),
            Transform::default(),
        ))
        .id()
}

#[test]
fn given_critters_when_a_frame_is_drawn_then_each_sprite_is_placed_turned_and_dressed_as_its_critter()
 {
    let mut app = app("S...G.L.\n########");
    let crab = spawn(&mut app, 0);
    let snail = spawn(&mut app, 1);
    let stranger = spawn(&mut app, 7);
    app.world_mut()
        .resource_mut::<Day>()
        .simulation
        .step(dinoshark_core::Intent::default());

    app.update();

    let world = app.world();
    let day = world.resource::<Day>();
    for (entity, index, image) in [(crab, 0, handle(11)), (snail, 1, handle(12))] {
        let critter = day.simulation.critters()[index];
        let transform = world.get::<Transform>(entity).unwrap();
        let sprite = world.get::<Sprite>(entity).unwrap();
        let previous = day.previous_critters[index];
        assert!(transform.translation.x >= critter.position.to_vec2().x.min(previous.x) - 1e-5);
        assert!(transform.translation.x <= critter.position.to_vec2().x.max(previous.x) + 1e-5);
        assert!((transform.translation.y - critter.position.to_vec2().y).abs() < 1e-5);
        assert!(sprite.flip_x);
        assert_eq!(sprite.image, image);
    }
    assert_eq!(
        *world.get::<Transform>(stranger).unwrap(),
        Transform::default()
    );
}

#[test]
fn given_a_purified_critter_when_a_frame_is_drawn_then_it_looks_normal_and_faces_where_it_goes() {
    let mut app = app("S...G.\n######");
    let crab = spawn(&mut app, 0);
    app.world_mut()
        .resource_mut::<Day>()
        .previous_critters
        .clear();
    {
        let mut day = app.world_mut().resource_mut::<Day>();
        let mut simulation = Simulation::new(
            Level::from_ascii("S\n.\n.\nG.\n##").unwrap(),
            dinoshark_core::Tuning::default(),
        );
        for _ in 0..40 {
            simulation.step(dinoshark_core::Intent::default());
        }
        day.simulation = simulation;
    }

    app.update();

    let critter = app.world().resource::<Day>().simulation.critters()[0];
    assert!(!critter.demonic);
    let sprite = app.world().get::<Sprite>(crab).unwrap();
    assert_eq!(sprite.image, handle(1));
    assert_eq!(sprite.flip_x, critter.direction < 0);
    let transform = app.world().get::<Transform>(crab).unwrap();
    assert!(transform.translation.y >= critter.position.to_vec2().y);
    assert_eq!(transform.rotation, Quat::IDENTITY);
}

fn sparkles(app: &mut App) -> usize {
    app.world_mut()
        .query::<&Sparkle>()
        .iter(app.world())
        .count()
}

#[test]
fn given_a_critter_purified_when_the_next_step_is_drawn_then_rainbow_sparkles_burst_and_it_jumps_for_joy()
 {
    let mut app = app("S...G.L.\n########");
    let crab = spawn(&mut app, 0);
    let snail = spawn(&mut app, 1);

    for event in [Event::Purified(1), Event::Purified(9), Event::Jumped] {
        app.world_mut().write_message(DayEvent(event));
    }
    app.world_mut().run_schedule(FixedPostUpdate);

    assert_eq!(sparkles(&mut app), PURIFY_SPARKLES);
    assert!(app.world().get::<Wobble>(snail).is_some());
    assert!(app.world().get::<Wobble>(crab).is_none());
}

#[test]
fn given_someone_flying_when_time_goes_by_then_it_bobs_up_and_down_around_its_height() {
    let heights: Vec<f32> = (0..100)
        .map(|step| {
            #[allow(clippy::cast_precision_loss)]
            let seconds = step as f32 * 0.01;
            hover(seconds, 0.0)
        })
        .collect();

    assert!(
        heights
            .iter()
            .all(|height| height.abs() <= HOVER_BOB + 1e-6)
    );
    assert!(heights.iter().any(|height| *height > HOVER_BOB * 0.9));
    assert!(heights.iter().any(|height| *height < -HOVER_BOB * 0.9));
}

#[test]
fn given_an_imp_when_a_frame_is_drawn_then_it_flies_at_its_height_bobbing() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, CritterPlugin))
        .add_message::<DayEvent>()
        .insert_resource(Art {
            critters: vec![handle(1), handle(2), handle(3)],
            demons: vec![handle(11), handle(12), handle(13)],
            ..Art::default()
        })
        .insert_resource(Day::new(
            Level::from_ascii("S...D.\n......\n######").unwrap(),
        ));
    let imp = spawn(&mut app, 0);

    app.update();

    let world = app.world();
    let critter = world.resource::<Day>().simulation.critters()[0];
    let seconds = world.resource::<Time>().elapsed_secs();
    let transform = world.get::<Transform>(imp).unwrap();
    assert!(
        (transform.translation.y - critter.position.to_vec2().y - hover(seconds, phase(0))).abs()
            < 1e-5
    );
    assert_eq!(world.get::<Sprite>(imp).unwrap().image, handle(13));
}
