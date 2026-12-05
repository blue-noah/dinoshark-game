use bevy::input::touch::TouchPhase;

use crate::art::Art;
use crate::input::tests::{touch, touch_app};
use crate::view::spawn_camera;

use super::*;

#[test]
fn given_the_view_when_placing_the_pads_then_each_sits_at_the_bottom_of_its_zone() {
    let view = Vec2::new(20.0, 10.0);

    assert_eq!(
        pad_position(Pad::Left, view),
        Vec2::new(-7.5, -5.0 + PAD_SIZE * 0.75)
    );
    assert!((pad_position(Pad::Right, view).x + 2.5).abs() < 1e-5);
    assert!((pad_position(Pad::Jump, view).x - 6.0).abs() < 1e-5);
    for pad in Pad::ALL {
        let position = pad_position(pad, view);
        let zone = Pad::at(position.x / view.x + 0.5);
        assert_eq!(zone, pad, "{pad:?}");
        assert!(position.y - PAD_SIZE / 2.0 >= -view.y / 2.0);
    }
}

fn app() -> (App, Entity) {
    let (mut app, window) = touch_app(TouchPadPlugin);
    app.init_resource::<Art>()
        .add_systems(Startup, spawn_camera);
    (app, window)
}

fn pads(app: &mut App) -> Vec<(Pad, Visibility, f32, Vec3, bool)> {
    let mut pads: Vec<_> = app
        .world_mut()
        .query::<(&TouchPad, &Visibility, &Sprite, &Transform)>()
        .iter(app.world())
        .map(|(pad, visibility, sprite, transform)| {
            (
                pad.0,
                *visibility,
                sprite.color.alpha(),
                transform.translation,
                sprite.flip_x,
            )
        })
        .collect();
    pads.sort_by_key(|(pad, ..)| Pad::ALL.iter().position(|p| p == pad));
    pads
}

#[test]
fn given_no_touch_yet_when_the_game_starts_then_the_pads_are_hidden() {
    let (mut app, _) = app();

    app.update();

    let pads = pads(&mut app);
    assert_eq!(pads.len(), 3);
    assert!(pads.iter().all(|pad| pad.1 == Visibility::Hidden));
    assert_eq!(
        pads.iter().map(|pad| pad.4).collect::<Vec<_>>(),
        [true, false, false]
    );
}

#[test]
fn given_a_finger_on_the_screen_when_a_frame_is_drawn_then_the_pads_appear_and_the_pressed_one_lights_up()
 {
    let (mut app, window) = app();
    app.update();
    touch(&mut app, window, 7, 700.0, TouchPhase::Started);

    app.update();

    let view = Vec2::new(VIEW_HEIGHT * 2.0, VIEW_HEIGHT);
    for (pad, visibility, alpha, translation, _) in pads(&mut app) {
        assert_eq!(visibility, Visibility::Inherited);
        let expected = if pad == Pad::Jump {
            PRESSED_ALPHA
        } else {
            IDLE_ALPHA
        };
        assert!((alpha - expected).abs() < f32::EPSILON, "{pad:?}");
        assert_eq!(translation, pad_position(pad, view).extend(PAD_Z));
    }

    touch(&mut app, window, 7, 700.0, TouchPhase::Ended);
    app.update();

    let pads = pads(&mut app);
    assert!(pads.iter().all(|pad| pad.1 == Visibility::Inherited));
    assert!(
        pads.iter()
            .all(|pad| (pad.2 - IDLE_ALPHA).abs() < f32::EPSILON)
    );
}
