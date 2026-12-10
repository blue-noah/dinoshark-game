use bevy::asset::uuid::Uuid;
use std::marker::PhantomData;

use super::*;
use crate::parallax::{ParallaxPlugin, layer_tint};

#[test]
fn given_the_palms_of_the_beach_when_placing_them_then_they_stand_on_the_back_dune_where_they_were_drawn()
 {
    let grove = Place::Beach.grove();
    assert!(
        Place::Beach.layers()[grove.layer]
            .path
            .ends_with("dunes_back.svg")
    );
    let first = grove.trees[0].offset();
    assert!((first.x - (300.0 - 1024.0) / UNITS_PER_TILE).abs() < f32::EPSILON);
    assert!((first.y - (576.0 - 342.0) / UNITS_PER_TILE).abs() < f32::EPSILON);
}

#[test]
fn given_every_place_when_looking_at_its_grove_then_the_trees_stand_on_its_back_layer() {
    for place in Place::ALL {
        let grove = place.grove();
        let back = &place.layers()[grove.layer];
        assert!(back.path.contains("_back.svg"), "{place:?}: {}", back.path);
        assert!(
            grove
                .trunk_path
                .starts_with(&format!("art/{}/", place.name()))
        );
        assert!(
            grove
                .crown_path
                .starts_with(&format!("art/{}/", place.name()))
        );
        assert!(grove.trees.iter().any(|tree| tree.flipped));
        assert!(grove.sway > 0.0 && grove.sway < 0.1);
    }
}

#[test]
fn given_the_wind_when_time_goes_by_then_each_crown_sways_a_little_at_its_own_time() {
    let sway = 0.07;
    let sways: Vec<f32> = (0..300)
        .map(|step| {
            #[allow(clippy::cast_precision_loss)]
            let seconds = step as f32 * 0.02;
            crown_sway(seconds, 0, sway)
        })
        .collect();

    assert!(sways.iter().all(|angle| angle.abs() <= sway + 1e-6));
    assert!(sways.iter().any(|angle| *angle > sway * 0.9));
    assert!((crown_sway(1.0, 0, sway) - crown_sway(1.0, 1, sway)).abs() > 1e-3);
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

fn grown(place: Place) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ParallaxPlugin, TreesPlugin))
        .insert_resource(Art {
            trunks: vec![handle(1), handle(2), handle(3)],
            crowns: vec![handle(4), handle(5), handle(6)],
            ..Art::default()
        })
        .insert_resource(place)
        .insert_resource(Daylight {
            progress: 0.5,
            darkness: 0.0,
        });
    app.world_mut().spawn((Camera2d, Transform::default()));
    app.update();
    app.update();
    app
}

#[test]
fn given_the_backdrop_when_it_appears_then_every_back_layer_gets_its_swaying_trees_in_the_light() {
    for place in Place::ALL {
        let mut app = grown(place);
        let grove = place.grove();

        let backs = app
            .world_mut()
            .query::<&Backdrop>()
            .iter(app.world())
            .filter(|backdrop| backdrop.layer == grove.layer)
            .count();
        let trunks: Vec<(Trunk, Sprite, Transform)> = app
            .world_mut()
            .query::<(&Trunk, &Sprite, &Transform)>()
            .iter(app.world())
            .map(|(trunk, sprite, transform)| (*trunk, sprite.clone(), *transform))
            .collect();
        assert_eq!(trunks.len(), backs * grove.trees.len());
        let tint = layer_tint(&place.layers()[grove.layer], 0.5, 0.0);
        let seconds = app.world().resource::<Time>().elapsed_secs();
        for (trunk, sprite, transform) in trunks {
            let tree = grove.trees[trunk.index];
            assert_eq!(trunk.place, place);
            assert_eq!(sprite.image, handle(1 + place.index() as u128));
            assert_eq!(sprite.custom_size, Some(grove.trunk));
            assert_eq!(sprite.color, tint);
            assert_eq!(transform.translation, tree.offset().extend(0.5));
            let flip = if tree.flipped { -1.0 } else { 1.0 };
            assert_eq!(
                transform.scale,
                Vec3::new(flip * tree.scale, tree.scale, 1.0)
            );
            let angle = crown_sway(seconds, trunk.index, grove.sway) * TRUNK_SHARE;
            assert!(
                transform
                    .rotation
                    .abs_diff_eq(Quat::from_rotation_z(angle), 1e-6)
            );
        }
        let crowns: Vec<(Crown, Sprite, Transform)> = app
            .world_mut()
            .query::<(&Crown, &Sprite, &Transform)>()
            .iter(app.world())
            .map(|(crown, sprite, transform)| (*crown, sprite.clone(), *transform))
            .collect();
        assert_eq!(crowns.len(), backs * grove.trees.len());
        for (crown, sprite, transform) in crowns {
            assert_eq!(crown.place, place);
            assert_eq!(sprite.image, handle(4 + place.index() as u128));
            assert_eq!(sprite.custom_size, Some(grove.crown));
            assert_eq!(sprite.color, tint);
            assert_eq!(transform.translation, grove.crown_at.extend(0.01));
            let angle = crown_sway(seconds, crown.index, grove.sway);
            assert!(
                transform
                    .rotation
                    .abs_diff_eq(Quat::from_rotation_z(angle), 1e-6)
            );
        }
    }
}

#[test]
fn given_no_daylight_yet_when_a_frame_is_drawn_then_the_trees_keep_their_color() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TreesPlugin))
        .init_resource::<Art>();
    let place = Place::Beach;
    let crown = app
        .world_mut()
        .spawn((
            Crown { place, index: 0 },
            Sprite::default(),
            Transform::default(),
        ))
        .id();

    app.update();

    assert_eq!(
        app.world().get::<Sprite>(crown).unwrap().color,
        Color::WHITE
    );
}

#[test]
fn given_a_tree_drawn_in_units_when_describing_it_then_sizes_are_in_tiles() {
    assert_eq!(units(64.0, 128.0), Vec2::new(1.0, 2.0));
    assert_eq!(
        tree(10.0, 20.0, 0.5, true),
        Tree {
            base: Vec2::new(10.0, 20.0),
            scale: 0.5,
            flipped: true
        }
    );
}
