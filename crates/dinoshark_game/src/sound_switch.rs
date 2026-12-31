//! L'interruttore del suono (ADR 0062): un'iconcina in alto a destra, sempre visibile, e il tasto V, di volume;
//! nella schermata iniziale anche M, che durante il gioco apre la mappa. La scelta resta nel
//! salvataggio.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use dinoshark_core::Settings;

use crate::art::Art;
use crate::map::{MapInput, TOGGLE_KEYS};
use crate::title::TitleScreen;
use crate::touch::{IDLE_ALPHA, SOUND_BUTTON_SIZE, SafeArea, Screen};
use crate::view::spawn_camera;

/// Il tasto che spegne e accende il suono: lontano da quelli per camminare, S compresa.
pub const SOUND_KEY: KeyCode = KeyCode::KeyV;
/// Sopra la schermata iniziale, la cornice e la mappa.
const SWITCH_Z: f32 = 610.0;

/// Le scelte di chi gioca, che restano da una partita all'altra.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferences(pub Settings);

/// L'iconcina.
#[derive(Component, Debug)]
pub struct SoundIcon;

/// Accende e spegne il suono.
pub struct SoundSwitchPlugin;

impl Plugin for SoundSwitchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preferences>()
            .init_resource::<TitleScreen>()
            .init_resource::<SafeArea>()
            .add_systems(Startup, spawn_icon.after(spawn_camera))
            .add_systems(
                PreUpdate,
                flip_switch
                    .run_if(resource_exists::<Touches>)
                    .after(bevy::input::InputSystems),
            )
            .add_systems(Update, draw_icon);
    }
}

fn spawn_icon(mut commands: Commands, art: Res<Art>, camera: Single<Entity, With<Camera2d>>) {
    commands.spawn((
        SoundIcon,
        Sprite::from_image(art.sound_on.clone()),
        Transform::from_xyz(0.0, 0.0, SWITCH_Z),
        ChildOf(*camera),
    ));
}

fn flip_switch(
    input: MapInput,
    keys: Res<ButtonInput<KeyCode>>,
    title: Res<TitleScreen>,
    mut preferences: ResMut<Preferences>,
) {
    let screen = input.screen();
    let taps = input.presses().taps;
    if keys.just_pressed(SOUND_KEY)
        || (title.is_up() && keys.any_just_pressed(TOGGLE_KEYS))
        || taps.iter().any(|tap| screen.on_sound_button(*tap))
    {
        preferences.0.muted = !preferences.0.muted;
    }
}

fn draw_icon(
    preferences: Res<Preferences>,
    title: Res<TitleScreen>,
    art: Res<Art>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    icon: Single<(&mut Sprite, &mut Transform), With<SoundIcon>>,
) {
    let screen = Screen::new(window.size(), *safe);
    let at = screen.to_view(screen.sound_button());
    let (mut sprite, mut transform) = icon.into_inner();
    transform.translation.x = at.x;
    transform.translation.y = at.y;
    sprite.custom_size = Some(Vec2::splat(SOUND_BUTTON_SIZE * screen.tiles_per_point()));
    sprite.image = if preferences.0.muted {
        art.sound_off.clone()
    } else {
        art.sound_on.clone()
    };
    // Nel gioco si vede appena, come il pulsante della mappa.
    sprite.color = Color::WHITE.with_alpha(if title.shows_scene() { 1.0 } else { IDLE_ALPHA });
}

#[cfg(test)]
mod tests;
