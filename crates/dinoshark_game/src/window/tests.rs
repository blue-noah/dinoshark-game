use super::*;

#[test]
fn given_a_window_when_toggling_then_it_goes_fullscreen_and_back() {
    assert_eq!(toggled(WindowMode::Windowed), FULLSCREEN);
    assert_eq!(toggled(FULLSCREEN), WindowMode::Windowed);
}

fn app_with_window(mode: WindowMode, pressed: Option<KeyCode>) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, WindowModePlugin));
    let mut keys = ButtonInput::<KeyCode>::default();
    if let Some(key) = pressed {
        keys.press(key);
    }
    app.insert_resource(keys);
    let window = app
        .world_mut()
        .spawn((Window { mode, ..default() }, PrimaryWindow))
        .id();
    (app, window)
}

fn mode(app: &App, window: Entity) -> WindowMode {
    app.world().get::<Window>(window).unwrap().mode
}

#[test]
fn given_a_fullscreen_window_when_f11_is_pressed_then_it_becomes_a_window() {
    let (mut app, window) = app_with_window(FULLSCREEN, Some(FULLSCREEN_KEY));

    app.update();

    assert_eq!(mode(&app, window), WindowMode::Windowed);
}

#[test]
fn given_a_fullscreen_window_when_another_key_is_pressed_then_it_stays_fullscreen() {
    let (mut app, window) = app_with_window(FULLSCREEN, Some(KeyCode::Space));

    app.update();

    assert_eq!(mode(&app, window), FULLSCREEN);
}

fn exits(app: &mut App) -> Vec<AppExit> {
    app.world_mut()
        .resource_mut::<Messages<AppExit>>()
        .drain()
        .collect()
}

#[test]
fn given_the_game_when_q_is_pressed_then_it_closes() {
    let (mut app, _) = app_with_window(FULLSCREEN, Some(QUIT_KEY));

    app.update();

    assert_eq!(exits(&mut app), vec![AppExit::Success]);
}

#[test]
fn given_the_game_when_another_key_is_pressed_then_it_keeps_running() {
    let (mut app, _) = app_with_window(FULLSCREEN, Some(KeyCode::Space));

    app.update();

    assert_eq!(exits(&mut app), vec![]);
}
