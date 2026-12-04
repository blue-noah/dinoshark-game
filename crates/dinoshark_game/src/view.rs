//! Quello che si vede: il livello, i cibi, il dinoshark con la sua cresta, la telecamera che lo
//! segue e la notte.
//!
//! Un'unità del mondo è una casella. Le forme colorate sono provvisorie, in attesa dei disegni.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Level, Rainbow, Tile, Tuning};

use crate::day::{Day, DayStarted, Journey, NIGHT_TICKS};
use crate::palette::{PLATE_OFF, rainbow};

/// Caselle visibili in altezza: il livello prototipo è alto 9.
pub const VIEW_HEIGHT: f32 = 10.0;

/// Il cielo di giorno.
pub const DAY_SKY: Color = Color::oklch(0.85, 0.08, 230.0);
/// Il cielo di notte.
pub const NIGHT_SKY: Color = Color::oklch(0.25, 0.08, 270.0);

const GROUND: Color = Color::oklch(0.62, 0.14, 140.0);
const BED: Color = Color::oklch(0.75, 0.12, 350.0);
const DINOSHARK: Color = Color::oklch(0.6, 0.15, 240.0);

/// Tutto ciò che appartiene alla giornata e va ricostruito quando ne inizia una nuova.
#[derive(Component)]
pub struct DayScenery;

/// Lo sprite del dinoshark.
#[derive(Component)]
pub struct DinosharkSprite;

/// Lo sprite del cibo `index` di [`Level::foods`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoodSprite(pub usize);

/// Una placca della cresta, figlia dello sprite del dinoshark.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate(pub Rainbow);

/// Lato dei cibi, in caselle.
pub const FOOD_SIZE: f32 = 0.5;
const PLATE_SIZE: Vec2 = Vec2::new(0.1, 0.16);

/// Disegna la giornata in corso.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(DAY_SKY))
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    // La giornata nasce da un comando: finché non è applicato il messaggio resta
                    // da leggere e lo scenario si costruisce al frame dopo.
                    build_scenery.run_if(resource_exists::<Day>.and_then(on_message::<DayStarted>)),
                    (
                        place_dinoshark,
                        follow_dinoshark,
                        paint_sky,
                        hide_eaten_food,
                        paint_crest,
                    )
                        .run_if(resource_exists::<Day>),
                )
                    .chain(),
            );
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn build_scenery(mut commands: Commands, day: Res<Day>, old: Query<Entity, With<DayScenery>>) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let level = day.simulation.level();
    for (position, color) in tiles(level) {
        commands.spawn((
            DayScenery,
            Sprite::from_color(color, Vec2::ONE),
            Transform::from_translation(position.extend(0.0)),
        ));
    }
    for (index, (tile, food)) in level.foods().iter().enumerate() {
        commands.spawn((
            DayScenery,
            FoodSprite(index),
            Sprite::from_color(rainbow(food.color()), Vec2::splat(FOOD_SIZE)),
            Transform::from_translation((tile.as_vec2() + Vec2::splat(0.5)).extend(0.5)),
        ));
    }
    let body = Tuning::default().body_size;
    commands
        .spawn((
            DayScenery,
            DinosharkSprite,
            Sprite::from_color(DINOSHARK, body),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(day.simulation.dinoshark().position.extend(1.0)),
        ))
        .with_children(|dinoshark| {
            for color in Rainbow::ALL {
                dinoshark.spawn((
                    Plate(color),
                    Sprite::from_color(PLATE_OFF, PLATE_SIZE),
                    Anchor::BOTTOM_CENTER,
                    Transform::from_translation(plate_position(color, body).extend(0.1)),
                ));
            }
        });
}

/// Dove sta una placca, rispetto ai piedi del dinoshark: in fila sulla schiena, dalla coda (a
/// sinistra, il rosso) alla testa.
#[must_use]
pub fn plate_position(color: Rainbow, body: Vec2) -> Vec2 {
    #[allow(clippy::cast_precision_loss)]
    let slot = color.index() as f32 - 2.5;
    Vec2::new(slot * body.x / 7.0, body.y)
}

/// Un cibo mangiato sparisce.
fn hide_eaten_food(day: Res<Day>, mut foods: Query<(&FoodSprite, &mut Visibility)>) {
    for (food, mut visibility) in &mut foods {
        if day.simulation.is_eaten(food.0) {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Le placche dei mondi completati sono accese.
fn paint_crest(journey: Res<Journey>, mut plates: Query<(&Plate, &mut Sprite)>) {
    for (plate, mut sprite) in &mut plates {
        sprite.color = plate_color(plate.0, journey.0.is_lit(plate.0));
    }
}

/// Il colore di una placca: il suo colore se è accesa, grigio se è spenta.
#[must_use]
pub fn plate_color(color: Rainbow, lit: bool) -> Color {
    if lit { rainbow(color) } else { PLATE_OFF }
}

/// Il centro e il colore di ogni casella che si vede.
#[must_use]
pub fn tiles(level: &Level) -> Vec<(Vec2, Color)> {
    let coordinates = (0..level.height()).flat_map(|y| (0..level.width()).map(move |x| (x, y)));
    coordinates
        .filter_map(|(x, y)| {
            let color = match level.tile(x, y) {
                Tile::Solid => GROUND,
                Tile::Bed => BED,
                Tile::Empty => return None,
            };
            #[allow(clippy::cast_precision_loss)]
            let center = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            Some((center, color))
        })
        .collect()
}

/// Il dinoshark viene disegnato tra il passo precedente e quello attuale, così si muove fluido
/// anche se lo schermo si aggiorna più spesso della simulazione.
fn place_dinoshark(
    day: Res<Day>,
    time: Res<Time<Fixed>>,
    mut sprites: Query<&mut Transform, With<DinosharkSprite>>,
) {
    let current = day.simulation.dinoshark().position;
    let drawn = day
        .previous_position
        .lerp(current, time.overstep_fraction());
    for mut transform in &mut sprites {
        transform.translation = drawn.extend(transform.translation.z);
    }
}

fn follow_dinoshark(
    day: Res<Day>,
    window: Single<&Window, With<PrimaryWindow>>,
    dinoshark: Single<&Transform, (With<DinosharkSprite>, Without<Camera2d>)>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let level = day.simulation.level();
    #[allow(clippy::cast_precision_loss)]
    let level_size = Vec2::new(level.width() as f32, level.height() as f32);
    let view = Vec2::new(VIEW_HEIGHT * window.width() / window.height(), VIEW_HEIGHT);
    let target = camera_target(dinoshark.translation.truncate(), level_size, view);
    camera.translation = target.extend(camera.translation.z);
}

/// Dove guarda la telecamera: sul dinoshark, senza mai mostrare oltre i bordi del livello.
/// Se il livello è più piccolo della vista, resta al centro del livello.
#[must_use]
pub fn camera_target(dinoshark: Vec2, level_size: Vec2, view: Vec2) -> Vec2 {
    let low = view / 2.0;
    let high = level_size - view / 2.0;
    let centered = level_size / 2.0;
    Vec2::new(
        clamp_or_center(dinoshark.x, low.x, high.x, centered.x),
        clamp_or_center(dinoshark.y, low.y, high.y, centered.y),
    )
}

fn clamp_or_center(value: f32, low: f32, high: f32, center: f32) -> f32 {
    if low <= high {
        value.clamp(low, high)
    } else {
        center
    }
}

fn paint_sky(day: Res<Day>, mut sky: ResMut<ClearColor>) {
    sky.0 = sky_color(day.night_ticks);
}

/// Il colore del cielo: si scurisce nella prima metà della notte.
#[must_use]
pub fn sky_color(night_ticks: u32) -> Color {
    #[allow(clippy::cast_precision_loss)]
    let darkness = (night_ticks as f32 / (NIGHT_TICKS / 2) as f32).min(1.0);
    DAY_SKY.mix(&NIGHT_SKY, darkness)
}

#[cfg(test)]
mod tests;
