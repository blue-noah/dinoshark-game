use std::time::{Duration, Instant};

use bevy::asset::AssetPlugin;
use dinoshark_core::Level;

use super::*;
use crate::critter::{CritterPlugin, CritterSprite};
use crate::day::{DayEvent, Journey};
use crate::drawing::DrawingPlugin;
use crate::food::FoodPlugin;
use crate::ground::GroundPlugin;
use crate::view::FoodSprite;

/// Un'App che carica i disegni veri della giornata.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        DrawingPlugin,
        (CritterPlugin, FoodPlugin, GroundPlugin, ReadyPlugin),
    ))
    .init_asset::<Image>()
    .init_resource::<Art>()
    .init_resource::<Place>()
    .init_resource::<Journey>()
    .add_message::<DayEvent>();
    app
}

fn ready(app: &App) -> bool {
    app.world().resource::<DrawingsReady>().0
}

#[test]
fn given_a_day_when_its_drawings_arrive_then_it_is_ready_and_until_then_no_critter_shows_a_missing_one()
 {
    assert!(DrawingsReady::default().0);
    let mut app = app();
    app.update();
    assert!(!ready(&app), "non c'è ancora una giornata");

    let level = Level::from_ascii("S*.G.\n#####").unwrap();
    app.insert_resource(Day::new(level));
    let crab = app
        .world_mut()
        .spawn((CritterSprite(0), Sprite::default(), Transform::default()))
        .id();
    let food = app
        .world_mut()
        .spawn((FoodSprite(0), Sprite::default()))
        .id();
    app.update();
    assert!(!ready(&app), "i disegni sono stati appena chiesti");

    let deadline = Instant::now() + Duration::from_mins(2);
    while !ready(&app) && Instant::now() < deadline {
        for one in [crab, food] {
            let image = &app.world().get::<Sprite>(one).unwrap().image;
            let assets = app.world().resource::<AssetServer>();
            assert!(*image == Handle::default() || settled(assets, image));
        }
        app.update();
        std::thread::yield_now();
    }
    assert!(ready(&app));
    app.update();

    for one in [crab, food] {
        let image = &app.world().get::<Sprite>(one).unwrap().image;
        assert!(app.world().resource::<AssetServer>().is_loaded(image));
    }
}

#[test]
fn given_a_day_when_its_drawings_were_never_asked_then_they_are_missing() {
    let day = Day::new(Level::from_ascii("S*.G.\n#####").unwrap());

    assert!(!asked(&Art::default(), &day, Place::default()));
}
