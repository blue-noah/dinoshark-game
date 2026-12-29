use std::time::{Duration, Instant};

use bevy::asset::{AssetPlugin, LoadState};

use super::*;
use crate::svg_asset::SvgAssetPlugin;

#[test]
fn given_a_food_when_finding_its_drawing_then_the_file_is_named_after_it() {
    assert_eq!(food_path(Food::Strawberry), "art/food/strawberry.svg");
    assert_eq!(food_path(Food::RedApple), "art/food/red_apple.svg");
}

#[test]
fn given_no_drawing_loaded_when_asking_for_a_food_then_the_empty_image_is_used() {
    assert_eq!(Art::default().food(Food::Cherry), Handle::default());
}

#[test]
fn given_the_game_starting_when_the_drawings_load_then_every_one_of_them_is_a_valid_image() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        SvgAssetPlugin,
        ArtPlugin,
    ))
    .init_asset::<Image>();
    app.update();
    let art = app.world().resource::<Art>().clone();
    let mut handles = vec![
        art.blanket,
        art.nightcap,
        art.shadow,
        art.frame_corner,
        art.leaf,
        art.snowflake,
        art.blink,
        art.gnam,
        art.z,
        art.bubble,
        art.plate,
        art.bridge,
        art.bridge_end,
        art.touch_stick,
        art.touch_knob,
        art.touch_jump,
        art.map_button,
        art.map_island,
        art.map_rainbow,
        art.map_dot,
        art.bed,
        art.sun,
        art.moon,
        art.star,
        art.puff,
        art.glitter,
    ];
    handles.extend(art.foods.iter().cloned());
    handles.extend(art.grounds.iter().flatten().cloned());
    handles.extend(art.layers.iter().flatten().cloned());
    handles.extend(art.trunks.iter().cloned());
    handles.extend(art.crowns.iter().cloned());
    handles.extend(art.frames.iter().cloned());
    handles.extend(art.critters.iter().cloned());
    handles.extend(art.demons.iter().cloned());

    let deadline = Instant::now() + Duration::from_mins(1);
    let settled = |app: &App| {
        let server = app.world().resource::<AssetServer>();
        handles.iter().all(|handle| {
            matches!(
                server.load_state(handle),
                LoadState::Loaded | LoadState::Failed(_)
            )
        })
    };
    while !settled(&app) && Instant::now() < deadline {
        app.update();
        std::thread::yield_now();
    }

    let server = app.world().resource::<AssetServer>();
    for handle in &handles {
        let state = server.load_state(handle);
        assert!(
            matches!(state, LoadState::Loaded),
            "{:?}: {state:?}",
            handle.path()
        );
    }
    assert_eq!(
        handles.len(),
        26 + Place::ALL.len() * (16 * 2 + 2)
            + Place::ALL
                .iter()
                .map(|place| place.layers().len())
                .sum::<usize>()
            + Food::ALL.len()
            + Frame::ALL.len()
            + 2 * Species::ALL.len()
    );
}

#[test]
fn given_the_drawings_loaded_when_asking_for_a_food_then_its_own_drawing_comes_back() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        SvgAssetPlugin,
        ArtPlugin,
    ))
    .init_asset::<Image>();
    app.update();
    let art = app.world().resource::<Art>();

    for (index, food) in Food::ALL.into_iter().enumerate() {
        assert_eq!(art.food(food), art.foods[index]);
        assert_eq!(art.food(food).path().unwrap().to_string(), food_path(food));
    }
}

#[test]
fn given_no_drawing_loaded_when_asking_for_a_frame_then_the_empty_image_is_used() {
    assert_eq!(Art::default().frame(Frame::Jump), Handle::default());
}

#[test]
fn given_the_drawings_loaded_when_asking_for_a_frame_then_its_own_drawing_comes_back() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        SvgAssetPlugin,
        ArtPlugin,
    ))
    .init_asset::<Image>();
    app.update();
    let art = app.world().resource::<Art>();

    for frame in Frame::ALL {
        assert_eq!(
            art.frame(frame).path().unwrap().to_string(),
            frame_path(frame)
        );
    }
}

#[test]
fn given_no_drawing_loaded_when_asking_for_a_critter_then_the_empty_image_is_used() {
    assert_eq!(
        Art::default().critter(Species::Crab, true),
        Handle::default()
    );
}

#[test]
fn given_the_drawings_loaded_when_asking_for_a_critter_then_its_demonic_or_normal_drawing_comes_back()
 {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        SvgAssetPlugin,
        ArtPlugin,
    ))
    .init_asset::<Image>();
    app.update();
    let art = app.world().resource::<Art>();

    for species in Species::ALL {
        for demonic in [true, false] {
            assert_eq!(
                art.critter(species, demonic).path().unwrap().to_string(),
                critter_path(species, demonic)
            );
        }
    }
    assert_eq!(
        critter_path(Species::Snail, true),
        "art/critters/snail_demon.svg"
    );
    assert_eq!(critter_path(Species::Crab, false), "art/critters/crab.svg");
}
