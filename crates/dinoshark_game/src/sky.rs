//! Il cielo dietro a tutto: una sfumatura che cambia con l'ora, il sole che scende verso il
//! tramonto, e di notte la luna e le stelle che brillano.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;

use crate::view::GameCamera;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::art::Art;
use crate::svg_asset::level;
use bevy::sprite::Anchor;

use crate::daylight::{Daylight, HORIZON_Y, sky, sky_at, sun_color, sun_glitter, sun_position};
use crate::pixel::PIXELS_PER_TILE;
use crate::view::VIEW_HEIGHT;

/// Il cielo è più alto e più largo di qualsiasi vista, in caselle.
const SKY_HEIGHT: f32 = 16.0;
const SKY_WIDTH: f32 = 64.0;
/// Righe della sfumatura del cielo: una per pixel della tela, a fasce come nelle console a 16 bit.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub const SKY_ROWS: u32 = (SKY_HEIGHT * PIXELS_PER_TILE) as u32;
const SKY_Z: f32 = -900.0;
const SUN_SIZE: f32 = 72.0 / PIXELS_PER_TILE;
const MOON_SIZE: f32 = 36.0 / PIXELS_PER_TILE;
const STAR_SIZE: f32 = 6.0 / PIXELS_PER_TILE;
/// Il riflesso sul mare: stretto e lungo fino alla spiaggia.
const GLITTER_SIZE: Vec2 = Vec2::new(42.0 / PIXELS_PER_TILE, 78.0 / PIXELS_PER_TILE);
/// Le stelle accese di notte.
pub const STARS: usize = 48;

/// L'immagine della sfumatura del cielo, ridisegnata a ogni fotogramma.
#[derive(Resource, Debug, Clone)]
pub struct SkyImage(pub Handle<Image>);

/// Il sole.
#[derive(Component)]
pub struct Sun;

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
                (paint_sky, place_sun, place_glitter, show_the_night)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Un'immagine alta `SKY_ROWS` pixel e larga uno, da stirare su tutta la vista.
#[must_use]
pub fn sky_image() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: 1,
            height: SKY_ROWS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// I pixel della sfumatura, dall'alto in basso.
#[must_use]
pub fn sky_pixels(progress: f32, darkness: f32, horizon: f32) -> Vec<u8> {
    let colors = sky(progress, darkness);
    (0..SKY_ROWS)
        .flat_map(|row| {
            #[allow(clippy::cast_precision_loss)]
            let from_top = (row as f32 + 0.5) / SKY_ROWS as f32;
            let [red, green, blue, _] = sky_at(colors, from_top, horizon).to_srgba().to_u8_array();
            [level(red), level(green), level(blue), 255]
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

pub(crate) fn spawn_sky(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    camera: Single<Entity, With<GameCamera>>,
) {
    let image = images.add(sky_image());
    commands.insert_resource(SkyImage(image.clone()));
    commands.entity(*camera).with_children(|camera| {
        camera.spawn((
            SkyBackground,
            Sprite {
                image,
                custom_size: Some(Vec2::new(SKY_WIDTH, SKY_HEIGHT)),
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
        Transform::from_xyz(0.0, 0.0, -94.0),
    ));
}

fn paint_sky(
    daylight: Res<Daylight>,
    sky_image: Res<SkyImage>,
    camera: Single<&Transform, With<GameCamera>>,
    mut images: ResMut<Assets<Image>>,
) {
    let top = camera.translation.y + SKY_HEIGHT / 2.0;
    let horizon = (top - HORIZON_Y) / SKY_HEIGHT;
    if let Some(mut image) = images.get_mut(&sky_image.0) {
        image.data = Some(sky_pixels(daylight.progress, daylight.darkness, horizon));
    }
}

fn place_sun(
    daylight: Res<Daylight>,
    camera: Single<&Transform, (With<GameCamera>, Without<Sun>)>,
    mut sun: Single<(&mut Transform, &mut Sprite), With<Sun>>,
) {
    let (transform, sprite) = &mut *sun;
    let position = sun_position(daylight.progress);
    transform.translation.x = camera.translation.x + position.x;
    transform.translation.y = position.y;
    sprite.color = sun_color(daylight.progress).with_alpha(1.0 - daylight.darkness);
}

fn place_glitter(
    daylight: Res<Daylight>,
    camera: Single<&Transform, (With<GameCamera>, Without<Glitter>)>,
    mut glitter: Single<(&mut Transform, &mut Sprite), With<Glitter>>,
) {
    let (transform, sprite) = &mut *glitter;
    transform.translation.x = camera.translation.x + sun_position(daylight.progress).x;
    let strength = sun_glitter(daylight.progress, daylight.darkness);
    sprite.color = sun_color(daylight.progress).with_alpha(strength);
}

fn show_the_night(
    daylight: Res<Daylight>,
    time: Res<Time>,
    camera: Single<&Transform, (With<GameCamera>, Without<Moon>)>,
    mut moon: Single<(&mut Transform, &mut Sprite), With<Moon>>,
    mut stars: Query<(&Star, &mut Sprite), Without<Moon>>,
) {
    let (transform, sprite) = &mut *moon;
    transform.translation.x = camera.translation.x + 3.5;
    transform.translation.y = HORIZON_Y + 3.6;
    sprite.color = Color::WHITE.with_alpha(daylight.darkness);
    for (star, mut sprite) in &mut stars {
        let shine = twinkle(star.phase, time.elapsed_secs()) * daylight.darkness;
        sprite.color = Color::WHITE.with_alpha(shine);
    }
}

#[cfg(test)]
mod tests;
