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
fn given_a_day_when_it_then_the_drawings_of_the_next_place_are_loaded_the_next_place_is_loaded_and_the_old_one_kept()
 {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), GroundPlugin))
        .init_asset::<Image>()
        .init_resource::<Art>()
        .insert_resource(Journey(Progress::from_days_completed(0)))
        .insert_resource(Place::Beach);

    app.update();
    app.update();

    let art = app.world().resource::<Art>();
    assert!(art.has_places(&[Place::Beach]));
    let sand = art.ground(Place::Beach, 5, 1);
    assert_eq!(
        sand.path().unwrap().to_string(),
        "art/ground/beach/ground_05_b.svg"
    );
    let dunes = Place::Beach.grove().layer;
    assert_eq!(
        art.layer(Place::Beach, dunes).path().unwrap().to_string(),
        "art/beach/dunes_back.svg"
    );
    assert_eq!(art.layer(Place::Forest, 0), Handle::default());

    let mut day = Day::new(Level::from_ascii("S.B\n###").unwrap());
    for _ in 0..200 {
        day.simulation.step(Intent::new(Horizontal::Right, false));
    }
    assert!(day.simulation.day_over());
    app.insert_resource(day);
    app.update();

    let art = app.world().resource::<Art>();
    assert!(art.has_places(&[Place::Beach, Place::Forest]));
    assert!(!art.has_places(&[Place::Beach]));
    assert_eq!(art.ground(Place::Beach, 5, 1), sand);

    // Al risveglio, nel bosco, i disegni della spiaggia se ne vanno.
    app.world_mut().remove_resource::<Day>();
    app.insert_resource(Place::Forest);
    app.update();
    let art = app.world().resource::<Art>();
    assert!(art.has_places(&[Place::Forest]));
    assert_eq!(art.layer(Place::Beach, 0), Handle::default());
    assert_eq!(art.crown(Place::Beach), Handle::default());
    assert_eq!(
        art.crown(Place::Forest).path().unwrap().to_string(),
        "art/forest/tree_crown.svg"
    );
    assert_eq!(
        art.ornament(Place::Forest, 0).path().unwrap().to_string(),
        "art/forest/mill_sails.svg"
    );
}
