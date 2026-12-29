use bevy::asset::AssetPlugin;
use dinoshark_core::{Horizontal, Intent, Level, Progress};

use super::*;

#[test]
fn given_the_night_when_choosing_the_grounds_then_the_place_of_tomorrow_is_there_too() {
    assert_eq!(wanted(Place::Beach, 0, false), [Place::Beach]);
    assert_eq!(wanted(Place::Beach, 0, true), [Place::Beach, Place::Forest]);
    // Domani può essere lo stesso posto, se quello dopo non si era caricato.
    assert_eq!(wanted(Place::Forest, 0, true), [Place::Forest]);
}

#[test]
fn given_a_day_when_it_ends_then_the_ground_of_the_next_place_is_loaded_and_the_old_one_kept() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), GroundPlugin))
        .init_asset::<Image>()
        .init_resource::<Art>()
        .insert_resource(Journey(Progress::from_days_completed(0)))
        .insert_resource(Place::Beach);

    app.update();
    app.update();

    let art = app.world().resource::<Art>();
    assert!(art.has_grounds(&[Place::Beach]));
    let sand = art.ground(Place::Beach, 5, 1);
    assert_eq!(
        sand.path().unwrap().to_string(),
        "art/ground/beach/ground_05_b.svg"
    );

    let mut day = Day::new(Level::from_ascii("S.B\n###").unwrap());
    for _ in 0..200 {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    assert!(day.simulation.day_over());
    app.insert_resource(day);
    app.update();

    let art = app.world().resource::<Art>();
    assert!(art.has_grounds(&[Place::Beach, Place::Forest]));
    assert!(!art.has_grounds(&[Place::Beach]));
    assert_eq!(art.ground(Place::Beach, 5, 1), sand);

    // Al risveglio, nel bosco, la terra della spiaggia se ne va.
    app.world_mut().remove_resource::<Day>();
    app.insert_resource(Place::Forest);
    app.update();
    assert!(app.world().resource::<Art>().has_grounds(&[Place::Forest]));
}
