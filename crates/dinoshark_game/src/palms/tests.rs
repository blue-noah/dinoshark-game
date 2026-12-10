use bevy::asset::uuid::Uuid;
use std::marker::PhantomData;

use super::*;
use crate::parallax::{ParallaxPlugin, layer_tint};

#[test]
fn given_the_palms_of_the_beach_when_placing_them_then_they_stand_on_the_back_dune_where_they_were_drawn()
 {
    assert!(BEACH[PALM_LAYER].path.ends_with("dunes_back.svg"));
    let first = PALMS[0].offset();
    assert!((first.x - (300.0 - 1024.0) / UNITS_PER_TILE).abs() < f32::EPSILON);
    assert!((first.y - (576.0 - 342.0) / UNITS_PER_TILE).abs() < f32::EPSILON);
    assert!(PALMS.iter().any(|palm| palm.flipped));
}

#[test]
fn given_the_wind_when_time_goes_by_then_each_crown_sways_a_little_at_its_own_time() {
    let sways: Vec<f32> = (0..300)
        .map(|step| {
            #[allow(clippy::cast_precision_loss)]
            let seconds = step as f32 * 0.02;
            crown_sway(seconds, 0)
        })
        .collect();

    assert!(sways.iter().all(|sway| sway.abs() <= CROWN_SWAY + 1e-6));
    assert!(sways.iter().any(|sway| *sway > CROWN_SWAY * 0.9));
    assert!((crown_sway(1.0, 0) - crown_sway(1.0, 1)).abs() > 1e-3);
}

fn handle(n: u128) -> Handle<Image> {
    Handle::Uuid(Uuid::from_u128(n), PhantomData)
}

#[test]
fn given_the_backdrop_when_it_appears_then_every_back_dune_gets_its_swaying_palms_in_the_light() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, ParallaxPlugin, PalmsPlugin))
        .insert_resource(Art {
            palm_trunk: handle(1),
            palm_crown: handle(2),
            ..Art::default()
        })
        .insert_resource(Daylight {
            progress: 0.5,
            darkness: 0.0,
        });
    app.world_mut().spawn((Camera2d, Transform::default()));

    app.update();
    app.update();

    let dunes = app
        .world_mut()
        .query::<&Backdrop>()
        .iter(app.world())
        .filter(|backdrop| backdrop.layer == PALM_LAYER)
        .count();
    let trunks: Vec<(Trunk, Sprite, Transform)> = app
        .world_mut()
        .query::<(&Trunk, &Sprite, &Transform)>()
        .iter(app.world())
        .map(|(trunk, sprite, transform)| (*trunk, sprite.clone(), *transform))
        .collect();
    assert_eq!(trunks.len(), dunes * PALMS.len());
    let tint = layer_tint(&BEACH[PALM_LAYER], 0.5, 0.0);
    let seconds = app.world().resource::<Time>().elapsed_secs();
    for (trunk, sprite, transform) in trunks {
        let palm = PALMS[trunk.0];
        assert_eq!(sprite.image, handle(1));
        assert_eq!(sprite.color, tint);
        assert_eq!(transform.translation, palm.offset().extend(0.5));
        let flip = if palm.flipped { -1.0 } else { 1.0 };
        assert_eq!(
            transform.scale,
            Vec3::new(flip * palm.scale, palm.scale, 1.0)
        );
        let expected = Quat::from_rotation_z(crown_sway(seconds, trunk.0) * TRUNK_SHARE);
        assert!(transform.rotation.abs_diff_eq(expected, 1e-6));
    }
    let crowns: Vec<(Crown, Sprite, Transform)> = app
        .world_mut()
        .query::<(&Crown, &Sprite, &Transform)>()
        .iter(app.world())
        .map(|(crown, sprite, transform)| (*crown, sprite.clone(), *transform))
        .collect();
    assert_eq!(crowns.len(), dunes * PALMS.len());
    for (crown, sprite, transform) in crowns {
        assert_eq!(sprite.image, handle(2));
        assert_eq!(transform.translation, CROWN_AT.extend(0.01));
        let expected = Quat::from_rotation_z(crown_sway(seconds, crown.0));
        assert!(transform.rotation.abs_diff_eq(expected, 1e-6));
    }
}

#[test]
fn given_no_daylight_yet_when_a_frame_is_drawn_then_the_palms_keep_their_color() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, PalmsPlugin))
        .init_resource::<Art>();
    let crown = app
        .world_mut()
        .spawn((Crown(0), Sprite::default(), Transform::default()))
        .id();

    app.update();

    assert_eq!(
        app.world().get::<Sprite>(crown).unwrap().color,
        Color::WHITE
    );
}
