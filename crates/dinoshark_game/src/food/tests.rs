use std::marker::PhantomData;

use bevy::asset::uuid::Uuid;
use bevy::time::TimeUpdateStrategy;
use dinoshark_core::{Horizontal, Intent, Progress, Rainbow};

use super::*;
use crate::art::FoodArt;
use crate::place::Place;

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

#[test]
fn given_a_food_when_time_goes_by_then_its_frames_follow_each_other_and_start_again() {
    let step = FOOD_SECONDS / 8.0;
    let frames = [0.5, 1.5, 6.5, 7.5, 8.5].map(|steps| food_frame(steps * step, 0));
    assert_eq!(frames, [0, 1, 6, 7, 0]);
}

#[test]
fn given_foods_side_by_side_when_drawing_them_then_they_do_not_move_together() {
    for index in 0..30 {
        assert_ne!(food_frame(0.3, index), food_frame(0.3, index + 1));
        assert_ne!(food_frame(0.3, index), food_frame(0.3, index + 2));
    }
}

#[test]
fn given_today_and_tomorrow_when_choosing_the_foods_then_each_is_asked_once() {
    let level = |menu: &[Food]| Level::from_ascii("S***B\n#####").unwrap().serve(menu);
    let today = level(&[Food::Cherry, Food::Plum]);
    let tomorrow = level(&[Food::Plum, Food::Kiwi]);
    assert_eq!(wanted(&today, None), [Food::Cherry, Food::Plum]);
    assert_eq!(
        wanted(&today, Some(&tomorrow)),
        [Food::Cherry, Food::Plum, Food::Kiwi]
    );
}

#[test]
fn given_foods_on_the_level_when_a_frame_is_drawn_then_each_shows_its_own_drawing_of_the_moment() {
    let level = Level::from_ascii("S**B\n####")
        .unwrap()
        .serve(&[Food::Cherry, Food::Plum]);
    let food_art = |food, first: u128| FoodArt {
        food,
        frames: (first..first + 8).map(handle).collect(),
    };
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, FoodPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(300),
        ))
        .insert_resource(Art {
            foods: vec![food_art(Food::Cherry, 100), food_art(Food::Plum, 200)],
            ..Art::default()
        })
        .insert_resource(Day::new(level));
    let [cherry, plum, stranger] = [0, 1, 9].map(|index| {
        app.world_mut()
            .spawn((FoodSprite(index), Sprite::from_image(handle(7))))
            .id()
    });

    app.update();
    app.update();

    let world = app.world();
    let seconds = world.resource::<Time>().elapsed_secs_wrapped();
    assert!(seconds > 0.0);
    let image = |entity| world.get::<Sprite>(entity).unwrap().image.clone();
    assert_eq!(image(cherry), handle(100 + food_frame(seconds, 0) as u128));
    assert_eq!(image(plum), handle(200 + food_frame(seconds, 1) as u128));
    assert_eq!(image(stranger), handle(7));

    // Finché il fotogramma è lo stesso, il disegno non si tocca.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(
        std::time::Duration::ZERO,
    ));
    app.update();
    assert_eq!(
        app.world().get::<Sprite>(cherry).unwrap().image,
        handle(100 + food_frame(seconds, 0) as u128)
    );
}

#[test]
fn given_the_last_day_of_a_world_when_night_falls_then_the_foods_of_the_next_world_are_loaded_too()
{
    // La quinta giornata del mondo rosso, nel bosco: domani è il mondo arancione, sulla neve.
    let journey = Journey(Progress::from_days_completed(4));
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        FoodPlugin,
    ))
    .init_asset::<Image>()
    .init_asset::<LevelSource>()
    .init_resource::<Art>()
    .insert_resource(journey);
    let source = app
        .world_mut()
        .resource_mut::<Assets<LevelSource>>()
        .add(LevelSource("S.B***\n######".to_owned()));
    app.insert_resource(Levels(vec![source; 15]));
    let mut day = Day::new(
        Level::from_ascii("S.B*\n####")
            .unwrap()
            .serve(&[Food::Radish]),
    );

    app.insert_resource(Day::new(day.simulation.level().clone()));
    app.update();
    app.update();
    let radish = app.world().resource::<Art>().food(Food::Radish, 3);
    assert!(app.world().resource::<Art>().has_foods(&[Food::Radish]));
    assert_eq!(radish.path().unwrap().to_string(), "art/food/radish_3.svg");

    for _ in 0..200 {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    assert!(day.simulation.day_over());
    app.insert_resource(day);
    app.update();

    let art = app.world().resource::<Art>();
    let mut expected = vec![Food::Radish];
    expected.extend(Place::of_day(5).orchard().foods(Rainbow::Orange));
    assert!(art.has_foods(&expected), "{:?}", art.foods);
    // Quelli che servono ancora non si ricaricano.
    assert_eq!(art.food(Food::Radish, 3), radish);
}
