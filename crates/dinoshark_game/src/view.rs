//! Quello che si vede: il livello, i cibi, il dinoshark con la sua cresta, la telecamera che lo
//! segue, con la luce del momento.
//!
//! Un'unità del mondo è una casella; i disegni SVG usano 128 unità per casella.

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Level, Rainbow, Tile};

use crate::anim::Frame;
use crate::art::Art;
use crate::bedtime::{BED_SIZE, Bed, Blanket, Footboard};
use crate::bridge::BridgeTile;
use crate::critter::{CRITTER_DRAWING, CritterSprite};
use crate::day::{Day, DayStarted, Journey};
use crate::daylight::{Daylight, blend, light};
use crate::palette::{PLATE_OFF, rainbow};
use crate::place::Place;
use crate::water::Pool;

/// Caselle visibili in altezza: tutti i livelli sono alti 9.
pub const VIEW_HEIGHT: f32 = 10.0;

/// Quante caselle si vedono oltre i lati del livello. Un muro invisibile ferma il corpo al bordo,
/// ma il disegno del dinoshark è più largo: senza questo spazio il muso resterebbe tagliato.
const EDGE: i32 = 1;

/// Quanto la luce del momento colora la scena di gioco.
const LIGHT_STRENGTH: f32 = 0.75;

/// Il colore degli sprite della scena di gioco: la luce del momento, attenuata.
#[must_use]
pub fn lit_tint(progress: f32, darkness: f32) -> Color {
    blend(Color::WHITE, light(progress, darkness), LIGHT_STRENGTH)
}

/// Uno sprite della scena di gioco che prende la luce del momento.
#[derive(Component)]
pub struct Lit;

/// Caselle per unità dei disegni SVG.
pub(crate) const TILES_PER_UNIT: f32 = 1.0 / 128.0;
/// Un fotogramma del dinoshark è largo 192 unità e alto 128: più grande del corpo che urta, con i
/// piedi al centro (ADR 0043).
pub const DINOSHARK_SIZE: Vec2 = Vec2::new(192.0 * TILES_PER_UNIT, 128.0 * TILES_PER_UNIT);
/// Dove le placche poggiano sulla schiena, dalla coda alla testa: il punto, in unità del disegno
/// con y verso il basso, e i gradi di cui la placca pende in avanti. Le prime due stanno dietro la
/// pinna, le altre sulla testa. Sono gli stessi numeri di `tools/dinoshark_frames.py`.
const BACK: [(Vec2, f32); 6] = [
    (Vec2::new(40.0, 62.0), -6.0),
    (Vec2::new(58.0, 63.0), -22.0),
    (Vec2::new(115.0, 25.0), -28.0),
    (Vec2::new(128.0, 20.5), -11.0),
    (Vec2::new(141.0, 19.5), 5.0),
    (Vec2::new(154.0, 22.5), 22.0),
];
/// Quanto la base di una placca affonda nella schiena.
const PLATE_INSET: f32 = 4.0;

/// Il dinoshark sta davanti a terra, cibi e animaletti.
pub const DINOSHARK_Z: f32 = 1.0;

/// Tutto ciò che appartiene alla giornata e va ricostruito quando ne inizia una nuova.
#[derive(Component)]
pub struct DayScenery;

/// Il dinoshark: si sposta, si schiaccia e si allunga. Il disegno è nel figlio [`DinosharkBody`].
#[derive(Component)]
pub struct DinosharkSprite;

/// Il disegno del dinoshark, che si gira verso dove va.
#[derive(Component)]
pub struct DinosharkBody;

/// Che cosa disegnare in una casella.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileArt {
    /// Terra: i lati liberi (cielo o vuoto) hanno il bordo e gli angoli arrotondati, e sopra il
    /// cielo cresce l'erba. Il numero dice quali lati sono liberi, con i bit di [`OPEN_TOP`],
    /// [`OPEN_RIGHT`], [`OPEN_BOTTOM`] e [`OPEN_LEFT`].
    Ground(u8),
    Bed,
    /// Un pezzo di ponte arcobaleno.
    Bridge,
    /// I capi del ponte, che nascono da una nuvoletta.
    BridgeStart,
    BridgeEnd,
}

/// Lo sprite della casella del livello in queste coordinate.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileSprite(pub IVec2);

/// Lo sprite del cibo `index` di [`Level::foods`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoodSprite(pub usize);

/// Una placca della cresta, figlia dello sprite del dinoshark.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate(pub Rainbow);

/// Lato del disegno di un cibo, in caselle: con il suo margine il cibo riempie quasi la casella.
pub const FOOD_SIZE: f32 = 0.95;
const PLATE_SIZE: Vec2 = Vec2::new(20.0 * TILES_PER_UNIT, 27.0 * TILES_PER_UNIT);

/// Disegna la giornata in corso.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Daylight>()
            .init_resource::<Place>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    // La giornata nasce da un comando: finché non è applicato il messaggio resta
                    // da leggere e lo scenario si costruisce al frame dopo.
                    build_scenery.run_if(resource_exists::<Day>.and_then(on_message::<DayStarted>)),
                    (
                        place_dinoshark,
                        face_where_going,
                        follow_dinoshark,
                        light_the_scene,
                        paint_crest,
                    )
                        .run_if(resource_exists::<Day>),
                )
                    .chain(),
            );
    }
}

pub(crate) fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        // Sprite dritti, già sfumati ai bordi quando si disegnano: il multisampling costerebbe
        // memoria e banda sui telefoni senza cambiare nulla.
        Msaa::Off,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// La variante della casella di terra in `tile`: cambia in modo irregolare, così i sassolini
/// non fanno un motivo che si ripete. È la stessa scelta dell'Amiga.
#[must_use]
pub fn ground_variant(tile: IVec2) -> u8 {
    let mixed = tile
        .x
        .wrapping_mul(7)
        .wrapping_add(tile.y.wrapping_mul(13))
        .rem_euclid(5);
    u8::from(mixed < 2)
}

pub(crate) fn build_scenery(
    mut commands: Commands,
    day: Res<Day>,
    art: Res<Art>,
    place: Res<Place>,
    old: Query<Entity, With<DayScenery>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let level = day.simulation.level();
    for (position, tile) in tiles(level).into_iter().chain(edge_tiles(level)) {
        let image = match tile {
            TileArt::Ground(open) => {
                art.ground(*place, open, ground_variant(position.floor().as_ivec2()))
            }
            TileArt::Bed => art.bed(0),
            TileArt::Bridge => art.bridge.clone(),
            TileArt::BridgeStart | TileArt::BridgeEnd => art.bridge_end.clone(),
        };
        let mut scenery = commands.spawn((
            DayScenery,
            TileSprite(position.floor().as_ivec2()),
            Lit,
            Sprite {
                flip_x: tile == TileArt::BridgeEnd,
                ..sprite(
                    image,
                    if tile == TileArt::Bed {
                        BED_SIZE
                    } else {
                        Vec2::ONE
                    },
                )
            },
            Transform::from_translation(position.extend(0.0)),
        ));
        if tile == TileArt::Bed {
            make_bed(&mut scenery, &art, position);
        }
        if matches!(
            tile,
            TileArt::Bridge | TileArt::BridgeStart | TileArt::BridgeEnd
        ) {
            #[allow(clippy::cast_possible_truncation)]
            scenery.insert(BridgeTile {
                column: position.x.floor() as i32,
            });
        }
    }
    spawn_pools(&mut commands, level);
    for (index, (tile, food)) in level.foods().iter().enumerate() {
        commands.spawn((
            DayScenery,
            FoodSprite(index),
            Lit,
            sprite(art.food(*food, 0), Vec2::splat(FOOD_SIZE)),
            Transform::from_translation((tile.as_vec2() + Vec2::splat(0.5)).extend(0.5)),
        ));
    }
    spawn_critters(&mut commands, &art, &day);
    commands
        .spawn((
            DayScenery,
            DinosharkSprite,
            Transform::from_translation(
                day.simulation
                    .dinoshark()
                    .position
                    .to_vec2()
                    .extend(DINOSHARK_Z),
            ),
            Visibility::default(),
        ))
        .with_children(|dinoshark| {
            dinoshark
                .spawn((
                    DinosharkBody,
                    Lit,
                    sprite(art.frame(Frame::Stand), DINOSHARK_SIZE),
                    Anchor::BOTTOM_CENTER,
                    Transform::default(),
                ))
                .with_children(|body| {
                    for color in Rainbow::ALL {
                        let (position, tilt) = plate_placement(color);
                        body.spawn((
                            Plate(color),
                            Sprite {
                                color: PLATE_OFF,
                                ..sprite(art.plate.clone(), PLATE_SIZE)
                            },
                            Anchor::BOTTOM_CENTER,
                            Transform::from_translation(position.extend(-0.1))
                                .with_rotation(Quat::from_rotation_z(tilt)),
                        ));
                    }
                });
        });
}

fn spawn_critters(commands: &mut Commands, art: &Art, day: &Day) {
    for (index, critter) in day.simulation.critters().iter().enumerate() {
        commands.spawn((
            DayScenery,
            CritterSprite(index),
            Lit,
            sprite(
                art.critter(critter.species, critter.demonic, 0),
                CRITTER_DRAWING,
            ),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(critter.position.to_vec2().extend(0.8)),
        ));
    }
}

/// Le buche: le riempie d'acqua [`crate::water`].
fn spawn_pools(commands: &mut Commands, level: &Level) {
    for pit in level.pits() {
        commands.spawn((
            DayScenery,
            Pool(pit),
            Transform::default(),
            Visibility::default(),
        ));
    }
}

/// Il letto, che poggia sulla base della sua casella, con centro in `position`, e sporge sopra. La
/// coperta e la pediera stanno sopra il dinoshark, che sta a 1.
fn make_bed(scenery: &mut EntityCommands, art: &Art, position: Vec2) {
    scenery
        .insert((
            Bed,
            Anchor::BOTTOM_CENTER,
            Transform::from_translation((position - Vec2::new(0.0, 0.5)).extend(0.0)),
        ))
        .with_children(|bed| {
            bed.spawn((Blanket, bed_cover(art.blanket.clone(), 1.5)));
            bed.spawn((Footboard, bed_cover(art.footboard.clone(), 1.6)));
        });
}

/// Un pezzo del letto da mettere davanti al dinoshark, nascosto finché non va a dormire.
fn bed_cover(image: Handle<Image>, z: f32) -> impl Bundle {
    (
        Lit,
        sprite(image, BED_SIZE),
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(0.0, 0.0, z),
        Visibility::Hidden,
    )
}

fn sprite(image: Handle<Image>, size: Vec2) -> Sprite {
    Sprite {
        image,
        custom_size: Some(size),
        ..default()
    }
}

/// Dove sta una placca rispetto ai piedi del dinoshark, e quanto è inclinata: in fila sulla
/// schiena, dalla coda (il rosso) alla testa, dritta rispetto alla curva della schiena.
#[must_use]
pub fn plate_placement(color: Rainbow) -> (Vec2, f32) {
    let (point, tilt) = BACK[color.index()];
    let feet = DINOSHARK_SIZE / TILES_PER_UNIT * Vec2::new(0.5, 1.0);
    let position = Vec2::new(point.x - feet.x, feet.y - point.y - PLATE_INSET) * TILES_PER_UNIT;
    (position, -tilt.to_radians())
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

/// Il centro e il disegno di ogni casella che si vede.
#[must_use]
pub fn tiles(level: &Level) -> Vec<(Vec2, TileArt)> {
    let coordinates = (0..level.height()).flat_map(|y| (0..level.width()).map(move |x| (x, y)));
    coordinates
        .filter_map(|(x, y)| {
            let art = match level.tile(x, y) {
                Tile::Solid => TileArt::Ground(open_sides(level, x, y)),
                Tile::Bed => TileArt::Bed,
                Tile::Bridge => bridge_piece(level, x, y),
                Tile::Empty => return None,
            };
            Some((tile_center(x, y), art))
        })
        .collect()
}

/// La terra che continua per [`EDGE`] caselle oltre i lati del livello, uguale a quella sul bordo.
#[must_use]
pub fn edge_tiles(level: &Level) -> Vec<(Vec2, TileArt)> {
    let last = level.width() - 1;
    let columns = (1..=EDGE).flat_map(|step| [(-step, 0), (last + step, last)]);
    columns
        .flat_map(|(x, border)| (0..level.height()).map(move |y| (x, y, border)))
        .filter(|(_, y, border)| level.is_solid(*border, *y))
        .map(|(x, y, border)| {
            let sides = open_sides(level, border, y) & (OPEN_TOP | OPEN_BOTTOM);
            (tile_center(x, y), TileArt::Ground(sides))
        })
        .collect()
}

#[allow(clippy::cast_precision_loss)]
fn tile_center(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32 + 0.5, y as f32 + 0.5)
}

/// I lati di una casella di terra senza terra accanto, uno per bit.
pub const OPEN_TOP: u8 = 1;
pub const OPEN_RIGHT: u8 = 2;
pub const OPEN_BOTTOM: u8 = 4;
pub const OPEN_LEFT: u8 = 8;

/// Quali lati della casella in `(x, y)` sono liberi. Ai lati il mondo continua e sotto il livello
/// c'è altra terra: lì il bordo non si vede.
#[must_use]
pub fn open_sides(level: &Level, x: i32, y: i32) -> u8 {
    let open = |x, y| y >= 0 && !level.is_solid(x, y);
    [
        (OPEN_TOP, open(x, y + 1)),
        (OPEN_RIGHT, open(x + 1, y)),
        (OPEN_BOTTOM, open(x, y - 1)),
        (OPEN_LEFT, open(x - 1, y)),
    ]
    .into_iter()
    .filter(|(_, free)| *free)
    .fold(0, |sides, (side, _)| sides | side)
}

/// Il pezzo di ponte in `(x, y)`: un capo se da quel lato il ponte finisce.
fn bridge_piece(level: &Level, x: i32, y: i32) -> TileArt {
    let bridge = |x| level.tile(x, y) == Tile::Bridge;
    if !bridge(x - 1) {
        TileArt::BridgeStart
    } else if !bridge(x + 1) {
        TileArt::BridgeEnd
    } else {
        TileArt::Bridge
    }
}

/// Il dinoshark guarda dove va; da fermo resta girato com'era.
fn face_where_going(day: Res<Day>, mut bodies: Query<&mut Transform, With<DinosharkBody>>) {
    // A letto si gira verso il cuscino, che è a destra.
    let direction = if day.simulation.day_over() {
        Some(1.0)
    } else {
        facing(day.simulation.dinoshark().velocity.x.to_f32())
    };
    for mut transform in &mut bodies {
        transform.scale.x = direction.unwrap_or(transform.scale.x);
    }
}

/// Verso dove guardare: 1 a destra, -1 a sinistra, niente se è quasi fermo.
#[must_use]
pub fn facing(speed: f32) -> Option<f32> {
    (speed.abs() > FACING_SPEED).then_some(speed.signum())
}

/// Sotto questa velocità il dinoshark non si gira.
const FACING_SPEED: f32 = 0.5;

/// Il dinoshark viene disegnato tra il passo precedente e quello attuale, così si muove fluido
/// anche se lo schermo si aggiorna più spesso della simulazione.
pub(crate) fn place_dinoshark(
    day: Res<Day>,
    time: Res<Time<Fixed>>,
    mut sprites: Query<&mut Transform, With<DinosharkSprite>>,
) {
    let current = day.simulation.dinoshark().position.to_vec2();
    let drawn = day
        .previous_position
        .lerp(current, time.overstep_fraction());
    for mut transform in &mut sprites {
        transform.translation = drawn.extend(transform.translation.z);
    }
}

/// Quanto sopra il dinoshark guarda la telecamera, in caselle: c'è più da vedere sopra che sotto.
const CAMERA_LIFT: f32 = 2.5;
/// Quanto in fretta la telecamera raggiunge in verticale il punto da guardare, al secondo.
const CAMERA_RISE_RATE: f32 = 4.0;

pub(crate) fn follow_dinoshark(
    day: Res<Day>,
    time: Res<Time>,
    window: Single<&Window, With<PrimaryWindow>>,
    dinoshark: Single<Ref<Transform>, (With<DinosharkSprite>, Without<Camera2d>)>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let level = day.simulation.level();
    #[allow(clippy::cast_precision_loss)]
    let level_size = Vec2::new(level.width() as f32, level.height() as f32);
    let view = Vec2::new(VIEW_HEIGHT * window.width() / window.height(), VIEW_HEIGHT);
    let target = camera_target(dinoshark.translation.truncate(), level_size, view);
    // Un dinoshark appena disegnato, all'inizio della giornata: la telecamera ci va subito.
    let y = if dinoshark.is_added() {
        target.y
    } else {
        follow_height(camera.translation.y, target.y, time.delta_secs())
    };
    camera.translation = Vec3::new(target.x, y, camera.translation.z);
}

/// L'altezza della telecamera dopo `seconds`: si avvicina a `target` con dolcezza, così i salti
/// la portano su e giù senza scatti.
#[must_use]
pub fn follow_height(current: f32, target: f32, seconds: f32) -> f32 {
    current + (target - current) * (1.0 - (-CAMERA_RISE_RATE * seconds).exp())
}

/// Dove guarda la telecamera: in orizzontale sul dinoshark, mostrando al massimo [`EDGE`]
/// caselle oltre i lati del livello; in verticale un po' sopra di lui, per seguire salti e piattaforme, ma mai sotto il
/// fondo del livello. Se il livello è più piccolo della vista, a terra resta al centro.
#[must_use]
pub fn camera_target(dinoshark: Vec2, level_size: Vec2, view: Vec2) -> Vec2 {
    #[allow(clippy::cast_precision_loss)]
    let edge = Vec2::new(EDGE as f32, 0.0);
    let low = view / 2.0 - edge;
    let high = level_size - view / 2.0 + edge;
    let centered = level_size / 2.0;
    let ground = clamp_or_center(low.y, low.y, high.y, centered.y);
    Vec2::new(
        clamp_or_center(dinoshark.x, low.x, high.x, centered.x),
        (dinoshark.y + CAMERA_LIFT).max(ground),
    )
}

fn clamp_or_center(value: f32, low: f32, high: f32, center: f32) -> f32 {
    if low <= high {
        value.clamp(low, high)
    } else {
        center
    }
}

/// Terreno, cibi e dinoshark prendono la luce del momento, un po' attenuata: restano leggibili.
fn light_the_scene(daylight: Res<Daylight>, mut lit: Query<&mut Sprite, With<Lit>>) {
    let tint = lit_tint(daylight.progress, daylight.darkness);
    for mut sprite in &mut lit {
        sprite.color = tint;
    }
}

#[cfg(test)]
mod tests;
