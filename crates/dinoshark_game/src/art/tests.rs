use std::time::{Duration, Instant};

use bevy::asset::{AssetPlugin, LoadState};

use super::*;
use crate::drawing::DrawingPlugin;

#[test]
fn given_a_food_when_finding_its_drawing_then_the_file_is_named_after_it() {
    assert_eq!(food_path(Food::Strawberry, 0), "art/food/strawberry_0.svg");
    assert_eq!(food_path(Food::RedApple, 7), "art/food/red_apple_7.svg");
}

#[test]
fn given_no_drawing_loaded_when_asking_for_a_food_then_the_empty_image_is_used() {
    assert_eq!(Art::default().food(Food::Cherry, 0), Handle::default());
}

#[test]
#[allow(clippy::too_many_lines, reason = "l'elenco di tutti i disegni")]
fn given_the_game_starting_when_the_drawings_load_then_every_one_of_them_is_a_valid_image() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        DrawingPlugin,
        ArtPlugin,
    ))
    .init_asset::<Image>();
    app.update();
    let art = app.world().resource::<Art>().clone();
    let mut handles = vec![
        art.blanket,
        art.footboard,
        art.nightcap,
        art.shadow,
        art.frame_corner,
        art.leaf,
        art.snowflake,
        art.blink,
        art.gnam,
        art.z,
        art.bubble_film,
        art.bubble_glass,
        art.water_pool,
        art.water_veil,
        art.water_ray,
        art.water_wave_back,
        art.water_wave_front,
        art.water_drop,
        art.water_glint,
        art.plate,
        art.bridge,
        art.bridge_end,
        art.touch_stick,
        art.touch_knob,
        art.touch_jump,
        art.map_button,
        art.map_dot,
        art.basket,
        art.heart,
        art.score_sun,
        art.sound_on,
        art.sound_off,
        art.board_today,
        art.board_total,
        art.sun,
        art.sun_wink,
        art.sun_rays,
        art.moon,
        art.moon_breath,
        art.star,
        art.spark,
        art.puff,
        art.glitter,
    ];
    assert_eq!(art.digits.len(), 10);
    handles.extend(art.digits.iter().cloned());
    handles.extend(art.beds.iter().cloned());
    assert_eq!(art.map_islands.len(), 7);
    handles.extend(art.map_islands.iter().cloned());
    handles.extend(art.frames.iter().cloned());
    let mut living = Art::default();
    let server = app.world().resource::<AssetServer>();
    living.keep_foods(&Food::ALL, |path| server.load(path));
    living.keep_critters(&Species::ALL, |path| server.load(path));
    living.keep_places(&Place::ALL, |path, settings| {
        drawing::load(server, path, settings)
    });
    handles.extend(living.grounds.into_iter().flatten());
    handles.extend(living.layers.into_iter().flatten());
    handles.extend(living.ornaments.into_iter().flatten());
    handles.extend(living.groves.into_iter().flatten());
    handles.extend(living.foods.into_iter().flat_map(|food| food.frames));
    for critter in living.critters {
        handles.extend(critter.calm);
        handles.extend(critter.demonic);
    }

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
        60 + Place::ALL.len() * (16 * 2)
            + Place::ALL
                .iter()
                .map(|place| {
                    place.layers().len() + place.ornaments().len() + place.groves().len()
                })
                .sum::<usize>()
            + BED_FRAMES
            + FOOD_FRAMES * Food::ALL.len()
            + Frame::ALL.len()
            + 2 * CRITTER_FRAMES * Species::ALL.len()
    );
}

#[test]
fn given_some_foods_kept_when_asking_for_a_food_then_its_own_frame_comes_back() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let server = app.world().resource::<AssetServer>();
    let mut art = Art::default();
    assert!(art.has_foods(&[]));
    art.keep_foods(&[Food::Cherry, Food::Plum], |path| server.load(path));

    assert!(art.has_foods(&[Food::Plum, Food::Cherry]));
    assert!(!art.has_foods(&[Food::Plum]));
    assert!(!art.has_foods(&[Food::Plum, Food::Kiwi]));
    for food in [Food::Cherry, Food::Plum] {
        for frame in 0..FOOD_FRAMES {
            assert_eq!(
                art.food(food, frame).path().unwrap().to_string(),
                food_path(food, frame)
            );
        }
    }
    assert_eq!(art.food(Food::Kiwi, 0), Handle::default());
    assert_eq!(art.food(Food::Cherry, FOOD_FRAMES), Handle::default());

    // Chi serve ancora resta, chi non serve più se ne va.
    art.keep_foods(&[Food::Plum, Food::Kiwi], |path| server.load(path));
    assert!(art.has_foods(&[Food::Plum, Food::Kiwi]));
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
        DrawingPlugin,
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
        Art::default().critter(Species::Crab, true, 0),
        Handle::default()
    );
}

#[test]
fn given_some_species_kept_when_asking_for_a_critter_then_its_own_frame_comes_back() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>();
    let server = app.world().resource::<AssetServer>();
    let mut art = Art::default();
    assert!(art.has_critters(&[]));
    art.keep_critters(&[Species::Crab, Species::Imp], |path| server.load(path));

    assert!(art.has_critters(&[Species::Imp, Species::Crab]));
    assert!(!art.has_critters(&[Species::Imp]));
    assert!(!art.has_critters(&[Species::Imp, Species::Snail]));
    for species in [Species::Crab, Species::Imp] {
        for demonic in [true, false] {
            for frame in 0..CRITTER_FRAMES {
                assert_eq!(
                    art.critter(species, demonic, frame)
                        .path()
                        .unwrap()
                        .to_string(),
                    critter_path(species, demonic, frame)
                );
            }
        }
    }
    assert_eq!(art.critter(Species::Snail, true, 0), Handle::default());
    assert_eq!(
        art.critter(Species::Crab, true, CRITTER_FRAMES),
        Handle::default()
    );
    assert_eq!(
        critter_path(Species::Snail, true, 7),
        "art/critters/snail_demon_7.svg"
    );
    assert_eq!(
        critter_path(Species::Crab, false, 0),
        "art/critters/crab_0.svg"
    );
}
