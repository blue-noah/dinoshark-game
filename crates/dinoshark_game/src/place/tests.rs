use std::path::Path;

use dinoshark_core::Level;

use super::*;

#[test]
fn given_the_days_going_by_when_choosing_where_to_play_then_beach_forest_and_snow_take_turns() {
    let places: Vec<Place> = (0..7).map(Place::of_day).collect();

    assert_eq!(
        places,
        [
            Place::Beach,
            Place::Forest,
            Place::Snow,
            Place::Beach,
            Place::Forest,
            Place::Snow,
            Place::Beach
        ]
    );
    assert_eq!(Place::default(), Place::Beach);
}

#[test]
fn given_every_place_when_reading_its_parts_then_each_has_its_own_name_level_and_weather() {
    let names: Vec<&str> = Place::ALL.into_iter().map(Place::name).collect();
    assert_eq!(names, ["beach", "forest", "snow"]);
    for (index, place) in Place::ALL.into_iter().enumerate() {
        assert_eq!(place.index(), index);
    }
    assert_eq!(Place::Beach.weather(), None);
    assert_eq!(Place::Forest.weather(), Some(Weather::Leaves));
    assert_eq!(Place::Snow.weather(), Some(Weather::Snow));
    assert_eq!(Place::Forest.layers(), FOREST.as_slice());
    assert_eq!(*Place::Snow.grove(), SNOW_GROVE);
}

#[test]
fn given_the_level_of_every_place_when_reading_it_then_it_is_a_valid_level_as_tall_as_the_beach() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let height = |place: Place| {
        let text = std::fs::read_to_string(assets.join(place.level_path())).unwrap();
        Level::from_ascii(&text).unwrap().height()
    };

    for place in Place::ALL {
        assert_eq!(height(place), height(Place::Beach), "{place:?}");
    }
}
