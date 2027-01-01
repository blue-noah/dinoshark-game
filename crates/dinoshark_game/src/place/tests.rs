use std::collections::HashSet;
use std::path::Path;

use dinoshark_core::{Food, Level, RAINBOW_WORLD};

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
    assert_eq!(Place::Snow.groves(), drawn::SNOW);
    assert_eq!(Place::Beach.ornaments(), []);
}

fn level(place: Place, variant: usize) -> Level {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let text = std::fs::read_to_string(assets.join(place.level_path(variant))).unwrap();
    Level::from_ascii(&text).unwrap()
}

#[test]
fn given_every_level_of_every_place_when_reading_it_then_it_is_a_valid_level_as_tall_as_the_first_beach()
 {
    let height = level(Place::Beach, 0).height();

    for place in Place::ALL {
        for variant in 0..LEVELS_PER_PLACE {
            assert_eq!(
                level(place, variant).height(),
                height,
                "{place:?} {variant}"
            );
        }
    }
}

#[test]
fn given_every_level_of_every_place_when_looking_at_it_then_it_has_room_for_several_foods() {
    for place in Place::ALL {
        for variant in 0..LEVELS_PER_PLACE {
            assert!(
                level(place, variant).foods().len() >= 3,
                "{place:?} {variant}"
            );
        }
    }
}

#[test]
fn given_a_place_when_naming_its_levels_then_they_are_numbered_from_one_in_italian() {
    assert_eq!(Place::Beach.level_path(0), "levels/spiaggia-1.txt");
    assert_eq!(Place::Forest.level_path(2), "levels/bosco-3.txt");
    assert_eq!(Place::Snow.level_path(4), "levels/neve-5.txt");
}

#[test]
fn given_fifteen_days_when_choosing_the_levels_then_every_level_of_every_place_is_played_once() {
    let played: HashSet<(Place, usize)> = (0..15)
        .map(|day| (Place::of_day(day), Place::variant_of_day(day)))
        .collect();

    assert_eq!(played.len(), Place::ALL.len() * LEVELS_PER_PLACE);
    assert_eq!(Place::variant_of_day(15), 0, "poi si ricomincia");
    let beach: Vec<usize> = (0..15).step_by(3).map(Place::variant_of_day).collect();
    assert_eq!(beach, [0, 1, 2, 3, 4], "ogni posto li fa in ordine");
}

#[test]
fn given_every_place_and_color_when_listing_its_foods_then_there_is_at_least_one_and_all_of_that_color()
 {
    for place in Place::ALL {
        for color in Rainbow::ALL {
            let foods = place.foods(color);

            assert!(!foods.is_empty(), "{place:?} {color:?}");
            assert!(
                foods.iter().all(|food| food.color() == color),
                "{place:?} {color:?}"
            );
        }
    }
}

#[test]
fn given_every_food_when_looking_for_where_it_grows_then_it_grows_somewhere() {
    for food in Food::ALL {
        let grows = Place::ALL
            .into_iter()
            .any(|place| place.foods(food.color()).contains(&food));

        assert!(grows, "{food:?}");
    }
}

#[test]
fn given_a_colored_world_when_setting_the_menu_then_only_foods_of_its_color_are_served() {
    for place in Place::ALL {
        for world in 0..RAINBOW_WORLD {
            let color = Progress::color_of(world).unwrap();

            assert_eq!(place.menu(world), place.foods(color), "{place:?} {world}");
        }
    }
}

#[test]
fn given_the_rainbow_world_when_setting_the_menu_then_every_food_of_the_place_is_served_one_color_after_another()
 {
    for place in Place::ALL {
        let menu = place.menu(RAINBOW_WORLD);
        let colors: Vec<Rainbow> = menu.iter().map(|food| food.color()).collect();
        let all: HashSet<Food> = Rainbow::ALL
            .into_iter()
            .flat_map(|color| place.foods(color).iter().copied())
            .collect();

        assert_eq!(colors[..6], Rainbow::ALL, "{place:?}");
        assert_eq!(menu.iter().copied().collect::<HashSet<Food>>(), all);
        assert_eq!(menu.len(), all.len());
    }
}
