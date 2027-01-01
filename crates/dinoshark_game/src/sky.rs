//! Il cielo dietro a tutto: una sfumatura che cambia con l'ora, il sole che scende verso il
//! tramonto, e di notte la luna e le stelle che brillano.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::art::Art;
use bevy::sprite::Anchor;

use crate::daylight::{Daylight, HORIZON_Y, sky, sky_at, sun_color, sun_glitter, sun_position};
use crate::parallax::{HORIZON_RISE, layer_y};
use crate::place::Place;
use crate::view::VIEW_HEIGHT;

/// Righe della sfumatura del cielo: il filtro lineare la rende continua.
pub const SKY_ROWS: u32 = 64;
/// Il cielo è più largo di qualsiasi schermo.
const SKY_WIDTH: f32 = 64.0;
const SKY_Z: f32 = -900.0;
const SUN_SIZE: f32 = 3.2;
const MOON_SIZE: f32 = 2.4;
/// Un giro dei raggi del sole, e ogni quanto fa l'occhiolino e per quanto, in secondi.
const SUN_TURN_SECONDS: f32 = 40.0;
const WINK_EVERY: f32 = 7.0;
const WINK_SECONDS: f32 = 0.6;
/// Un respiro della luna, in secondi, di quanto si gonfia e di quanto si dondola, in radianti.
const MOON_BREATH_SECONDS: f32 = 4.0;
const MOON_SWELL: f32 = 0.03;
const MOON_SWAY: f32 = 0.05;
const STAR_SIZE: f32 = 0.22;
/// Il riflesso sul mare: stretto e lungo fino alla spiaggia.
const GLITTER_SIZE: Vec2 = Vec2::new(1.8, 3.2);
/// Le stelle accese di notte.
pub const STARS: usize = 48;

/// L'immagine della sfumatura del cielo, ridisegnata a ogni fotogramma.
#[derive(Resource, Debug, Clone)]
pub struct SkyImage(pub Handle<Image>);

/// Il sole.
#[derive(Component)]
pub struct Sun;

/// I raggi del sole, che gli girano dietro.
#[derive(Component)]
pub struct SunRays;

/// Il riflesso del sole sul mare.
#[derive(Component)]
pub struct Glitter;

/// La luna.
#[derive(Component)]
pub struct Moon;

/// Una stella, con la sua fase per brillare a tempo suo.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Star {
    pub phase: f32,
}

/// La sfumatura del cielo.
#[derive(Component)]
pub struct SkyBackground;

/// Disegna il cielo.
pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_sky.after(crate::view::spawn_camera))
            .add_systems(
                PostUpdate,
                (
                    paint_sky,
                    place_sun,
                    turn_the_rays,
                    place_glitter,
                    show_the_night,
                )
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Un'immagine alta `SKY_ROWS` pixel e larga uno, da stirare su tutta la vista.
#[must_use]
pub fn sky_image() -> Image {
    Image::new_fill(
        Extent3d {
            width: 1,
            height: SKY_ROWS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// I pixel della sfumatura, dall'alto in basso.
#[must_use]
pub fn sky_pixels(progress: f32, darkness: f32, horizon: f32) -> Vec<u8> {
    let colors = sky(progress, darkness);
    (0..SKY_ROWS)
        .flat_map(|row| {
            #[allow(clippy::cast_precision_loss)]
            let from_top = (row as f32 + 0.5) / SKY_ROWS as f32;
            sky_at(colors, from_top, horizon).to_srgba().to_u8_array()
        })
        .collect()
}

/// La posizione di una stella nella vista, sparsa ma sempre uguale: niente caso, solo numeri.
#[must_use]
pub fn star_position(index: usize) -> Vec2 {
    #[allow(clippy::cast_precision_loss)]
    let index = index as f32;
    let x = (index * 0.618_034).fract() * SKY_WIDTH / 2.0 - SKY_WIDTH / 4.0;
    let y = (index * 0.414_214 + 0.3).fract() * VIEW_HEIGHT * 0.45 + VIEW_HEIGHT * 0.05;
    Vec2::new(x, y)
}

/// Quanto brilla una stella: sempre un po', di più a tratti.
#[must_use]
pub fn twinkle(phase: f32, seconds: f32) -> f32 {
    0.7 + 0.3 * (seconds * 2.0 + phase).sin()
}

/// Il sole fa l'occhiolino adesso?
#[must_use]
pub fn winking(seconds: f32) -> bool {
    seconds.rem_euclid(WINK_EVERY) > WINK_EVERY - WINK_SECONDS
}

/// Il respiro della luna dopo `seconds`, da -1 a 1: sopra lo zero ha la bocca aperta.
#[must_use]
pub fn moon_breath(seconds: f32) -> f32 {
    (seconds * std::f32::consts::TAU / MOON_BREATH_SECONDS).sin()
}

pub(crate) fn spawn_sky(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let image = images.add(sky_image());
    commands.insert_resource(SkyImage(image.clone()));
    commands.entity(*camera).with_children(|camera| {
        camera.spawn((
            SkyBackground,
            Sprite {
                image,
                custom_size: Some(Vec2::new(SKY_WIDTH, VIEW_HEIGHT)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, SKY_Z),
        ));
        for index in 0..STARS {
            #[allow(clippy::cast_precision_loss)]
            let phase = index as f32 * 1.7;
            camera.spawn((
                Star { phase },
                Sprite {
                    image: art.star.clone(),
                    custom_size: Some(Vec2::splat(STAR_SIZE)),
                    color: Color::NONE,
                    ..default()
                },
                Transform::from_translation(star_position(index).extend(SKY_Z + 1.0)),
            ));
        }
    });
    commands.spawn((
        Sun,
        Sprite {
            image: art.sun.clone(),
            custom_size: Some(Vec2::splat(SUN_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -95.0),
        children![(
            SunRays,
            Sprite {
                image: art.sun_rays.clone(),
                custom_size: Some(Vec2::splat(SUN_SIZE)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, -0.5),
        )],
    ));
    commands.spawn((
        Glitter,
        Sprite {
            image: art.glitter.clone(),
            custom_size: Some(GLITTER_SIZE),
            color: Color::NONE,
            ..default()
        },
        Anchor::TOP_CENTER,
        Transform::from_xyz(0.0, HORIZON_Y, -45.0),
    ));
    commands.spawn((
        Moon,
        Sprite {
            image: art.moon.clone(),
            custom_size: Some(Vec2::splat(MOON_SIZE)),
            color: Color::NONE,
            ..default()
        },
        // Davanti alle nuvole, che se no le passano sul viso: sembra che ci dorma sopra.
        Transform::from_xyz(0.0, 0.0, -59.0),
    ));
}

/// Dove si vede l'orizzonte nel mondo, con la telecamera in `camera_y`: scorre come il mare.
#[must_use]
pub fn horizon_y(camera_y: f32) -> f32 {
    layer_y(HORIZON_Y, camera_y, HORIZON_RISE)
}

fn paint_sky(
    daylight: Res<Daylight>,
    sky_image: Res<SkyImage>,
    camera: Single<&Transform, With<Camera2d>>,
    mut images: ResMut<Assets<Image>>,
) {
    let top = camera.translation.y + VIEW_HEIGHT / 2.0;
    let horizon = (top - horizon_y(camera.translation.y)) / VIEW_HEIGHT;
    if let Some(mut image) = images.get_mut(&sky_image.0) {
        image.data = Some(sky_pixels(daylight.progress, daylight.darkness, horizon));
    }
}

fn place_sun(
    daylight: Res<Daylight>,
    time: Res<Time>,
    art: Res<Art>,
    camera: Single<&Transform, (With<Camera2d>, Without<Sun>)>,
    mut sun: Single<(&mut Transform, &mut Sprite), With<Sun>>,
) {
    let (transform, sprite) = &mut *sun;
    let position = sun_position(daylight.progress);
    transform.translation.x = camera.translation.x + position.x;
    transform.translation.y = layer_y(position.y, camera.translation.y, HORIZON_RISE);
    sprite.color = sun_color(daylight.progress).with_alpha(1.0 - daylight.darkness);
    sprite.image = if winking(time.elapsed_secs()) {
        art.sun_wink.clone()
    } else {
        art.sun.clone()
    };
}

/// I raggi girano piano, in senso orario, del colore del sole.
fn turn_the_rays(
    daylight: Res<Daylight>,
    time: Res<Time>,
    mut rays: Single<(&mut Transform, &mut Sprite), With<SunRays>>,
) {
    let (transform, sprite) = &mut *rays;
    let turn = time.elapsed_secs_wrapped() / SUN_TURN_SECONDS;
    transform.rotation = Quat::from_rotation_z(-std::f32::consts::TAU * turn);
    sprite.color = sun_color(daylight.progress).with_alpha(1.0 - daylight.darkness);
}

/// Il riflesso c'è solo dove c'è il mare.
fn place_glitter(
    daylight: Res<Daylight>,
    place: Res<Place>,
    camera: Single<&Transform, (With<Camera2d>, Without<Glitter>)>,
    mut glitter: Single<(&mut Transform, &mut Sprite), With<Glitter>>,
) {
    let (transform, sprite) = &mut *glitter;
    transform.translation.x = camera.translation.x + sun_position(daylight.progress).x;
    transform.translation.y = horizon_y(camera.translation.y);
    let strength = match *place {
        Place::Beach => sun_glitter(daylight.progress, daylight.darkness),
        Place::Forest | Place::Snow => 0.0,
    };
    sprite.color = sun_color(daylight.progress).with_alpha(strength);
}

fn show_the_night(
    daylight: Res<Daylight>,
    time: Res<Time>,
    art: Res<Art>,
    camera: Single<&Transform, (With<Camera2d>, Without<Moon>)>,
    mut moon: Single<(&mut Transform, &mut Sprite), With<Moon>>,
    mut stars: Query<(&Star, &mut Sprite), Without<Moon>>,
) {
    let (transform, sprite) = &mut *moon;
    transform.translation.x = camera.translation.x + 3.5;
    transform.translation.y = layer_y(HORIZON_Y + 3.6, camera.translation.y, HORIZON_RISE);
    sprite.color = Color::WHITE.with_alpha(daylight.darkness);
    let breath = moon_breath(time.elapsed_secs());
    transform.scale = Vec3::splat(1.0 + MOON_SWELL * breath);
    transform.rotation = Quat::from_rotation_z(MOON_SWAY * breath);
    sprite.image = if breath > 0.0 {
        art.moon_breath.clone()
    } else {
        art.moon.clone()
    };
    for (star, mut sprite) in &mut stars {
        let shine = twinkle(star.phase, time.elapsed_secs()) * daylight.darkness;
        sprite.color = Color::WHITE.with_alpha(shine);
    }
}

#[cfg(test)]
mod tests;
