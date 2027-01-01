//! L'acqua nelle buche (ADR 0094), come sull'Amiga: il pelo che ondeggia, i raggi di luce, i riflessi che
//! si accendono a turno. Chi ci cade alza gli spruzzi e sparisce sott'acqua, finché la bolla non lo
//! riporta a riva.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::sprite::Anchor;
use dinoshark_core::Pit;

use crate::TICK_SECONDS;
use crate::art::Art;
use crate::bridge::glint;
use crate::day::Day;
use crate::daylight::Daylight;
use crate::place::Place;
use crate::view::{DINOSHARK_Z, DinosharkBody, DinosharkSprite, build_scenery, lit_tint};

/// Quanto il pelo dell'acqua sta sotto la sponda, in caselle.
pub const BELOW_SHORE: f32 = 0.35;
/// L'acqua sta dietro alla terra, che ne copre i lati, e davanti allo sfondo.
const WATER_Z: f32 = -0.6;
/// Chi è in acqua passa dietro alla terra: il muso non sporge davanti alla sponda.
pub const DIVING_Z: f32 = -0.2;
/// Il velo sta davanti al dinoshark.
const VEIL_Z: f32 = 1.4;
/// Un tratto d'onda è largo una casella; la sua linea di riposo sta a un terzo dell'altezza.
const WAVE: Vec2 = Vec2::new(1.0, 0.5);
const WAVE_REST: f32 = 0.17;
const RAY_WIDTH: f32 = 0.9;
const GLINT: Vec2 = Vec2::new(0.44, 0.22);
/// I riflessi per ogni colonna d'acqua.
const GLINTS: usize = 2;

/// Le gocce: quanto durano, quanto sono grandi e come cadono.
pub const DROP_TICKS: u32 = 40;
const DROP_SIZES: [f32; 3] = [0.24, 0.13, 0.18];
const DROP_GRAVITY: f32 = 13.0;

/// Un pezzo d'acqua, che prende la luce del momento e il colore del posto: quanto si vede.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Water(pub f32);

/// Un tratto d'onda: dove comincia, e quante caselle al secondo scorre.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Wave {
    pub from: f32,
    pub speed: f32,
}

/// Un raggio di luce, che va e viene: dove sta e a che punto è del suo giro.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Ray {
    pub at: f32,
    pub phase: f32,
}

/// Un riflesso che si accende a turno.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Glint(pub f32);

/// L'acqua davanti a chi ci è caduto dentro, in questa buca.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Veil(pub Pit);

/// Una goccia che vola e ricade.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Drop {
    pub velocity: Vec2,
    pub ticks_left: u32,
    /// Dove finisce: il pelo dell'acqua, o terra.
    pub floor: f32,
}

/// Una buca del livello, che nasce con lo scenario: qui si riempie d'acqua.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pool(pub Pit);

/// Il dinoshark è in acqua.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Wet(pub bool);

/// La buca in cui si trova chi ha i piedi in `feet`, sotto il pelo dell'acqua.
#[must_use]
pub fn under(pits: impl IntoIterator<Item = Pit>, feet: Vec2) -> Option<Pit> {
    #[allow(clippy::cast_possible_truncation)]
    let column = feet.x.floor() as i32;
    pits.into_iter()
        .find(|pit| (pit.left..pit.right).contains(&column))
        .filter(|pit| feet.y < surface(*pit))
}

/// L'altezza del pelo dell'acqua.
#[must_use]
pub fn surface(pit: Pit) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let shore = (pit.top + 1) as f32;
    shore - BELOW_SHORE
}

/// Il colore dell'acqua di ogni posto: il blu della spiaggia, più verde nel bosco, di ghiaccio sulla neve.
#[must_use]
pub fn tint(place: Place) -> LinearRgba {
    match place {
        Place::Beach => LinearRgba::WHITE,
        Place::Forest => LinearRgba::rgb(0.62, 0.92, 0.66),
        Place::Snow => LinearRgba::rgb(0.9, 1.0, 1.0),
    }
}

/// Dove va un tratto d'onda dopo `seconds` secondi: scorre di una casella e ricomincia, senza salti.
#[must_use]
pub fn roll(wave: Wave, seconds: f32) -> f32 {
    wave.from + (wave.speed * seconds).rem_euclid(WAVE.x)
}

/// Quanto è forte un raggio, da 0 a 1, e quanto si è spostato.
#[must_use]
pub fn beam(ray: Ray, seconds: f32) -> (f32, f32) {
    let turn = TAU * (seconds / 5.0 + ray.phase);
    (0.6 + 0.4 * turn.sin(), ray.at + 0.12 * (turn * 0.5).cos())
}

/// Un numero sparso tra 0 e 1, sempre lo stesso per la stessa colonna.
fn scattered(column: i32, index: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let seed = column as f32 * 0.618_034 + index as f32 * 0.381_97;
    seed.fract()
}

/// Riempie le buche e bagna chi ci cade.
pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Wet>()
            .init_resource::<Daylight>()
            .init_resource::<Place>()
            .add_systems(FixedPostUpdate, (fly_drops, get_wet).chain())
            .add_systems(
                Update,
                (
                    fill_pits.after(build_scenery),
                    (roll_waves, sway_rays, light_the_water, hide_the_sunk),
                )
                    .chain(),
            )
            .add_systems(PostUpdate, dress_drops);
    }
}

fn fill_pits(mut commands: Commands, art: Res<Art>, pools: Query<(Entity, &Pool), Added<Pool>>) {
    for (entity, pool) in &pools {
        commands
            .entity(entity)
            .with_children(|water| fill(water, &art, pool.0));
    }
}

#[allow(clippy::cast_precision_loss)]
fn fill(commands: &mut ChildSpawnerCommands, art: &Art, pit: Pit) {
    let drawing = |image: &Handle<Image>, size: Vec2| Sprite {
        image: image.clone(),
        custom_size: Some(size),
        ..default()
    };
    let (left, right) = (pit.left as f32, pit.right as f32);
    let (middle, top) = (f32::midpoint(left, right), surface(pit));
    let whole = Vec2::new(right - left, top);
    // Un poco più larga della buca: il bordo della terra la copre, senza fili di sfondo in mezzo.
    let under_the_shores = whole + Vec2::new(0.1, 0.0);
    commands.spawn((
        Water(1.0),
        drawing(&art.water_pool, under_the_shores),
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(middle, 0.0, WATER_Z),
    ));
    commands.spawn((
        Veil(pit),
        Water(1.0),
        drawing(&art.water_veil, whole),
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(middle, 0.0, VEIL_Z),
        Visibility::Hidden,
    ));
    for (image, speed, z) in [
        (&art.water_wave_back, -0.22, 0.01),
        (&art.water_wave_front, 0.35, 0.03),
    ] {
        // Uno in più: mentre scorrono, le onde ai lati passano dietro alla terra.
        for column in pit.left - 1..pit.right {
            commands.spawn((
                Water(1.0),
                Wave {
                    from: column as f32,
                    speed,
                },
                drawing(image, WAVE),
                Anchor::TOP_LEFT,
                Transform::from_xyz(column as f32, top + WAVE_REST, WATER_Z + z),
            ));
        }
    }
    for column in pit.left..pit.right {
        let at = column as f32 + 0.3 + 0.4 * scattered(column, 0);
        commands.spawn((
            Water(0.0),
            Ray {
                at,
                phase: scattered(column, 1),
            },
            drawing(&art.water_ray, Vec2::new(RAY_WIDTH, top)),
            Anchor::TOP_CENTER,
            Transform::from_xyz(at, top, WATER_Z + 0.02),
        ));
        for index in 0..GLINTS {
            let spot = Vec2::new(
                column as f32 + 0.2 + 0.6 * scattered(column * 3, index),
                top - 0.25 - 0.55 * top * scattered(column * 5, index),
            );
            commands.spawn((
                Water(0.0),
                Glint(scattered(column * 7, index)),
                drawing(&art.water_glint, GLINT),
                Transform::from_translation(spot.extend(WATER_Z + 0.04)),
            ));
        }
    }
}

fn roll_waves(time: Res<Time>, mut waves: Query<(&Wave, &mut Transform)>) {
    for (wave, mut transform) in &mut waves {
        transform.translation.x = roll(*wave, time.elapsed_secs());
    }
}

fn sway_rays(
    time: Res<Time>,
    mut rays: Query<(&Ray, &mut Water, &mut Transform), Without<Glint>>,
    mut glints: Query<(&Glint, &mut Water), Without<Ray>>,
) {
    for (ray, mut water, mut transform) in &mut rays {
        (water.0, transform.translation.x) = beam(*ray, time.elapsed_secs());
    }
    for (glint_at, mut water) in &mut glints {
        water.0 = 0.8 * glint(time.elapsed_secs() * 0.6, glint_at.0);
    }
}

fn light_the_water(
    daylight: Res<Daylight>,
    place: Res<Place>,
    mut water: Query<(&Water, &mut Sprite)>,
) {
    let light = lit_tint(daylight.progress, daylight.darkness).to_linear();
    let tint = tint(*place);
    let colour = LinearRgba::rgb(
        light.red * tint.red,
        light.green * tint.green,
        light.blue * tint.blue,
    );
    for (water, mut sprite) in &mut water {
        sprite.color = colour.with_alpha(water.0).into();
    }
}

/// Entrando in acqua si alzano gli spruzzi.
fn get_wet(
    mut commands: Commands,
    day: Option<Res<Day>>,
    pools: Query<&Pool>,
    mut wet: ResMut<Wet>,
) {
    let Some(day) = day else {
        return;
    };
    let feet = day.simulation.dinoshark().position.to_vec2();
    let pit = under(pools.iter().map(|pool| pool.0), feet);
    if let Some(pit) = pit
        && !wet.0
    {
        let at = Vec2::new(feet.x, surface(pit));
        spawn_drops(
            &mut commands,
            at.y - 0.1,
            SPLASH.into_iter().map(|velocity| (at, velocity)),
        );
    }
    wet.set_if_neq(Wet(pit.is_some()));
}

/// Le velocità di uno spruzzo: due ventagli, uno alto e stretto e uno basso e largo, mai regolari.
pub const SPLASH: [Vec2; 14] = [
    Vec2::new(-0.3, 6.6),
    Vec2::new(0.9, 5.9),
    Vec2::new(-1.3, 5.6),
    Vec2::new(0.2, 5.0),
    Vec2::new(1.7, 5.0),
    Vec2::new(-2.0, 4.4),
    Vec2::new(-0.8, 4.3),
    Vec2::new(2.5, 3.9),
    Vec2::new(1.1, 3.8),
    Vec2::new(-2.9, 3.2),
    Vec2::new(-1.6, 3.0),
    Vec2::new(3.2, 2.7),
    Vec2::new(1.9, 2.6),
    Vec2::new(-3.4, 2.1),
];

/// Sott'acqua il velo copre il dinoshark, che sparisce quando è tutto sotto.
fn hide_the_sunk(
    day: Option<Res<Day>>,
    pools: Query<&Pool>,
    mut veils: Query<(&Veil, &mut Visibility), Without<DinosharkBody>>,
    mut bodies: Query<&mut Visibility, With<DinosharkBody>>,
    mut dinosharks: Query<&mut Transform, With<DinosharkSprite>>,
) {
    let Some(day) = day else {
        return;
    };
    let feet = day.simulation.dinoshark().position.to_vec2();
    let pit = under(pools.iter().map(|pool| pool.0), feet);
    let shown = |seen: bool| {
        if seen {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    for (veil, mut visibility) in &mut veils {
        visibility.set_if_neq(shown(pit == Some(veil.0)));
    }
    let sunk = pit.is_some_and(|pit| feet.y + 1.0 < surface(pit));
    for mut visibility in &mut bodies {
        visibility.set_if_neq(shown(!sunk));
    }
    for mut transform in &mut dinosharks {
        transform.translation.z = if pit.is_some() { DIVING_Z } else { DINOSHARK_Z };
    }
}

/// Gocce che partono da un punto con una velocità, di tre grandezze, e finiscono all'altezza `floor`.
pub(crate) fn spawn_drops(
    commands: &mut Commands,
    floor: f32,
    drops: impl Iterator<Item = (Vec2, Vec2)>,
) {
    for (index, (at, velocity)) in drops.enumerate() {
        let size = DROP_SIZES[index % DROP_SIZES.len()];
        commands.spawn((
            Drop {
                velocity,
                ticks_left: DROP_TICKS,
                floor,
            },
            Sprite::from_color(Color::WHITE, Vec2::splat(size)),
            Transform::from_translation(at.extend(2.0)),
        ));
    }
}

/// Le gocce appena nate prendono il loro disegno, come le scintille.
fn dress_drops(art: Res<Art>, mut drops: Query<&mut Sprite, Added<Drop>>) {
    for mut sprite in &mut drops {
        sprite.image = art.water_drop.clone();
    }
}

fn fly_drops(mut commands: Commands, mut drops: Query<(Entity, &mut Drop, &mut Transform)>) {
    for (entity, mut drop, mut transform) in &mut drops {
        drop.velocity.y -= DROP_GRAVITY * TICK_SECONDS;
        transform.translation += (drop.velocity * TICK_SECONDS).extend(0.0);
        drop.ticks_left -= 1;
        #[allow(clippy::cast_precision_loss)]
        let left = drop.ticks_left as f32 / DROP_TICKS as f32;
        transform.scale = Vec2::splat(left.sqrt()).extend(1.0);
        let fallen = drop.velocity.y < 0.0 && transform.translation.y < drop.floor;
        if fallen || drop.ticks_left == 0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests;
