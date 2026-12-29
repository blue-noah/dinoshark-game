use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use dinoshark_core::{Level, Simulation};

use super::*;
use crate::art::CritterArt;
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
    let mut grounded = 0;
    for step in 0..220 {
        #[allow(clippy::cast_precision_loss)]
        let seconds = step as f32 * 0.01;
        let lift = hop(seconds, 0.0, false);
        grounded += u32::from(lift <= 0.0);
        assert!((0.0..=HOP + 1e-6).contains(&lift));
        highest = highest.max(lift);
        assert!(sway(seconds, 0.0, false).abs() < f32::EPSILON);
    }
    assert!(highest > HOP * 0.9);
    // Per lo più cammina con le zampe a terra.
    assert!(grounded > 150, "{grounded}");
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

/// I fotogrammi normali di una specie sono i numeri da `first`, i demoniaci 50 più avanti.
fn critter_art(species: Species, first: u128) -> CritterArt {
    let frames = |first| (first..first + 8).map(handle).collect();
    CritterArt {
        species,
        calm: frames(first),
        demonic: frames(first + 50),
    }
}

fn art() -> Art {
    Art {
        critters: vec![
            critter_art(Species::Crab, 100),
            critter_art(Species::Snail, 200),
            critter_art(Species::Imp, 300),
        ],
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
    // Il disegno già giusto resta.
    app.update();

    let world = app.world();
    let day = world.resource::<Day>();
    for (entity, index, image) in [(crab, 0, 150), (snail, 1, 250)] {
        let critter = day.simulation.critters()[index];
        let transform = world.get::<Transform>(entity).unwrap();
        let sprite = world.get::<Sprite>(entity).unwrap();
        let previous = day.previous_critters[index];
        assert!(transform.translation.x >= critter.position.to_vec2().x.min(previous.x) - 1e-5);
        assert!(transform.translation.x <= critter.position.to_vec2().x.max(previous.x) + 1e-5);
        assert!((transform.translation.y - critter.position.to_vec2().y).abs() < 1e-5);
        assert!(sprite.flip_x);
        let drawn = transform.translation.x;
        let shown = frame(critter.species, drawn, false, 0.0, 0.0);
        assert_eq!(sprite.image, handle(image + shown as u128));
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
    assert_eq!(sprite.flip_x, critter.direction < 0);
    let transform = app.world().get::<Transform>(crab).unwrap();
    let shown = frame(
        Species::Crab,
        transform.translation.x,
        !sprite.flip_x,
        0.0,
        0.0,
    );
    assert_eq!(sprite.image, handle(100 + shown as u128));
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
        .insert_resource(art())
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
    let shown = frame(Species::Imp, 0.0, true, seconds, phase(0));
    assert_eq!(
        world.get::<Sprite>(imp).unwrap().image,
        handle(350 + shown as u128)
    );
}

#[test]
fn given_a_walker_when_it_goes_either_way_then_its_steps_go_forward_with_the_road() {
    let crab = |x, right| frame(Species::Crab, x, right, 9.0, 1.0);
    // Un ciclo di passi del granchio è lungo 0,8 caselle: un fotogramma ogni 0,1.
    assert_eq!(
        [0.05, 0.15, 0.75, 0.85].map(|x| crab(x, true)),
        [0, 1, 7, 0]
    );
    assert_eq!([0.75, 0.65, 0.05].map(|x| crab(x, false)), [0, 1, 7]);
    // Chi è lento fa passi più corti.
    assert_eq!(frame(Species::Snail, 0.45, true, 0.0, 0.0), 7);
    assert_eq!(frame(Species::Penguin, 0.47, true, 0.0, 0.0), 6);
    assert_eq!(frame(Species::Hedgehog, 0.45, true, 0.0, 0.0), 5);
}

#[test]
fn given_an_imp_when_time_goes_by_then_it_beats_its_wings_wherever_it_is() {
    let imp = |x, seconds| frame(Species::Imp, x, true, seconds, 0.0);
    assert_eq!(imp(0.0, 0.0), imp(3.3, 0.0));
    // Un battito dura 0,625 secondi.
    assert_eq!([0.04, 0.12, 0.59, 0.66].map(|t| imp(0.0, t)), [0, 1, 7, 0]);
    assert_ne!(
        frame(Species::Imp, 0.0, true, 0.0, phase(0)),
        frame(Species::Imp, 0.0, true, 0.0, phase(1))
    );
}

#[test]
fn given_today_and_tomorrow_when_choosing_the_species_then_each_is_asked_once() {
    let today = Level::from_ascii("S.G.D.G\n#######").unwrap();
    let tomorrow = Level::from_ascii("S.R.D\n#####").unwrap();
    assert_eq!(wanted(&today, None), [Species::Crab, Species::Imp]);
    assert_eq!(
        wanted(&today, Some(&tomorrow)),
        [Species::Crab, Species::Imp, Species::Hedgehog]
    );
}

#[test]
fn given_a_day_when_a_frame_is_drawn_then_only_the_drawings_of_its_species_are_kept() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        CritterPlugin,
    ))
    .init_asset::<Image>()
    .add_message::<DayEvent>()
    .init_resource::<Art>()
    .insert_resource(Day::new(Level::from_ascii("S...G.L.\n########").unwrap()));
    app.update();
    app.update();
    let snail = app
        .world()
        .resource::<Art>()
        .critter(Species::Snail, true, 3);
    assert_eq!(
        snail.path().unwrap().to_string(),
        "art/critters/snail_demon_3.svg"
    );

    app.insert_resource(Day::new(Level::from_ascii("S...P.L.\n########").unwrap()));
    app.update();

    let art = app.world().resource::<Art>();
    assert!(art.has_critters(&[Species::Penguin, Species::Snail]));
    assert_eq!(art.critter(Species::Crab, true, 0), Handle::default());
    // Quelli che servono ancora non si ricaricano.
    assert_eq!(art.critter(Species::Snail, true, 3), snail);
}

#[test]
fn given_the_night_when_a_frame_is_drawn_then_the_species_of_tomorrow_are_loaded_too() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        CritterPlugin,
    ))
    .init_asset::<Image>()
    .init_asset::<LevelSource>()
    .add_message::<DayEvent>()
    .init_resource::<Art>()
    .init_resource::<Journey>();
    let levels = ["S.B.G\n#####", "S.B.R\n#####"].map(|text| {
        app.world_mut()
            .resource_mut::<Assets<LevelSource>>()
            .add(LevelSource(text.to_owned()))
    });
    app.insert_resource(Levels(levels.to_vec()));
    let mut day = Day::new(Level::from_ascii("S.B.G\n#####").unwrap());

    app.insert_resource(Day::new(day.simulation.level().clone()));
    app.update();
    assert!(app.world().resource::<Art>().has_critters(&[Species::Crab]));

    for _ in 0..200 {
        day.simulation.step(dinoshark_core::Intent::new(
            dinoshark_core::Horizontal::Right,
            false,
        ));
    }
    assert!(day.simulation.day_over());
    app.insert_resource(day);
    app.update();
    assert!(
        app.world()
            .resource::<Art>()
            .has_critters(&[Species::Crab, Species::Hedgehog])
    );
}
