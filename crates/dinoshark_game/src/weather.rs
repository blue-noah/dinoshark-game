//! Il tempo dei mondi: foglie che cadono nel bosco, fiocchi di neve in montagna. Ogni fiocco segue
//! la telecamera e scende ondeggiando, e quando esce dalla vista rientra dall'alto.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::art::Art;
use crate::daylight::{Daylight, light};
use crate::parallax::MAX_VIEW_WIDTH;
use crate::place::Place;
use crate::view::VIEW_HEIGHT;

/// Che cosa cade dal cielo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Leaves,
    Snow,
}

impl Weather {
    /// Quanto scende, in caselle al secondo, quanto ondeggia di lato, in caselle, e quanto gira, in
    /// giri al secondo.
    #[must_use]
    pub fn motion(self) -> (f32, f32, f32) {
        match self {
            Self::Leaves => (0.7, 0.9, 0.35),
            Self::Snow => (0.9, 0.3, 0.1),
        }
    }

    /// Quanti fiocchi o foglie ci sono nella vista più larga.
    #[must_use]
    pub fn count(self) -> usize {
        match self {
            Self::Leaves => 14,
            Self::Snow => 60,
        }
    }

    /// La grandezza, in caselle, prima della variazione di ogni fiocco.
    #[must_use]
    pub fn size(self) -> f32 {
        match self {
            Self::Leaves => 0.4,
            Self::Snow => 0.22,
        }
    }
}

/// Davanti a tutto il gioco, dietro la cornice: relativo alla telecamera.
pub const WEATHER_Z: f32 = 6.0;
/// Quanto è alto lo spazio in cui cadono: un po' più della vista, così entrano e escono di nascosto.
pub const FALL_HEIGHT: f32 = VIEW_HEIGHT + 2.0;

/// Un numero tra 0 e 1 che sembra a caso ma è sempre lo stesso per `seed`.
#[must_use]
pub fn scatter(seed: f32) -> f32 {
    (seed.sin() * 43_758.547).rem_euclid(1.0)
}

/// Dove sta il fiocco `index` dopo `seconds`, rispetto al centro della vista, e quanto è girato.
#[must_use]
pub fn flake_at(weather: Weather, index: usize, seconds: f32) -> (Vec2, f32) {
    #[allow(clippy::cast_precision_loss)]
    let seed = index as f32;
    let (fall, sway, spin) = weather.motion();
    let pace = 0.7 + 0.6 * scatter(seed * 3.1 + 0.5);
    let phase = TAU * scatter(seed * 7.7 + 1.3);
    let x = (scatter(seed * 12.9 + 0.1) * MAX_VIEW_WIDTH + sway * (seconds * pace + phase).sin())
        .rem_euclid(MAX_VIEW_WIDTH)
        - MAX_VIEW_WIDTH / 2.0;
    let y = FALL_HEIGHT / 2.0
        - (scatter(seed * 5.3 + 2.9) * FALL_HEIGHT + fall * pace * seconds).rem_euclid(FALL_HEIGHT);
    let turn = TAU * spin * pace * seconds + phase;
    (Vec2::new(x, y), turn)
}

/// Un fiocco di neve o una foglia, figlio della telecamera.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flake {
    pub weather: Weather,
    pub index: usize,
}

pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Place>().add_systems(
            Update,
            (
                change_weather.run_if(resource_changed::<Place>),
                blow,
                tint_flakes,
            )
                .chain(),
        );
    }
}

/// Cambiato il posto cambia il tempo: via i fiocchi di prima, dentro quelli nuovi.
fn change_weather(
    mut commands: Commands,
    place: Res<Place>,
    art: Res<Art>,
    camera: Single<Entity, With<Camera2d>>,
    old: Query<Entity, With<Flake>>,
) {
    for flake in &old {
        commands.entity(flake).despawn();
    }
    let Some(weather) = place.weather() else {
        return;
    };
    let image = match weather {
        Weather::Leaves => art.leaf.clone(),
        Weather::Snow => art.snowflake.clone(),
    };
    for index in 0..weather.count() {
        #[allow(clippy::cast_precision_loss)]
        let size = weather.size() * (0.6 + 0.6 * scatter(index as f32 * 2.3 + 4.1));
        commands.spawn((
            Flake { weather, index },
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, WEATHER_Z),
            ChildOf(*camera),
        ));
    }
}

fn blow(time: Res<Time>, mut flakes: Query<(&Flake, &mut Transform)>) {
    for (flake, mut transform) in &mut flakes {
        let (at, turn) = flake_at(flake.weather, flake.index, time.elapsed_secs());
        transform.translation = at.extend(WEATHER_Z);
        transform.rotation = Quat::from_rotation_z(turn);
    }
}

fn tint_flakes(daylight: Option<Res<Daylight>>, mut flakes: Query<&mut Sprite, With<Flake>>) {
    let Some(daylight) = daylight else {
        return;
    };
    let tint = light(daylight.progress, daylight.darkness);
    for mut sprite in &mut flakes {
        sprite.color = tint;
    }
}

#[cfg(test)]
mod tests;
