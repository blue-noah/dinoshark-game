//! Le animazioni a fotogrammi: il dinoshark cammina a passi che
//! seguono la strada fatta, salta e cade con la sua posa, respira da fermo, sbatte le palpebre,
//! mastica quando mangia e di notte dorme con le Z che salgono. I cibi galleggiano piano.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use dinoshark_core::Event;

use crate::art::Art;
use crate::bedtime::{CAP_DROP, CAP_SIZE, Nightcap};
use crate::day::{Day, DayEvent};
use crate::shake::{Shake, shake_offset};
use crate::swallow::Swallowed;
use crate::view::{DINOSHARK_SIZE, DinosharkBody, DinosharkSprite, FoodSprite, Lit};

/// Un fotogramma del dinoshark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Stand,
    Breathe,
    Walk0,
    Walk1,
    Walk2,
    Walk3,
    Walk4,
    Walk5,
    Walk6,
    Walk7,
    Jump,
    Fall,
}

impl Frame {
    /// Tutti i fotogrammi, nell'ordine dei disegni in [`Art`].
    pub const ALL: [Self; 12] = [
        Self::Stand,
        Self::Breathe,
        Self::Walk0,
        Self::Walk1,
        Self::Walk2,
        Self::Walk3,
        Self::Walk4,
        Self::Walk5,
        Self::Walk6,
        Self::Walk7,
        Self::Jump,
        Self::Fall,
    ];

    /// Il nome del disegno.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Stand => "stand",
            Self::Breathe => "breathe",
            Self::Walk0 => "walk_0",
            Self::Walk1 => "walk_1",
            Self::Walk2 => "walk_2",
            Self::Walk3 => "walk_3",
            Self::Walk4 => "walk_4",
            Self::Walk5 => "walk_5",
            Self::Walk6 => "walk_6",
            Self::Walk7 => "walk_7",
            Self::Jump => "jump",
            Self::Fall => "fall",
        }
    }

    /// La posizione in [`Frame::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|frame| *frame == self)
            .unwrap_or(0)
    }
}

/// Il percorso del disegno di un fotogramma, dentro `assets`.
#[must_use]
pub fn frame_path(frame: Frame) -> String {
    format!("art/dinoshark/{}.svg", frame.name())
}

/// Le caselle percorse in un ciclo intero di passi.
pub const STRIDE_TILES: f32 = 1.4;
/// Sotto questa velocità il dinoshark è fermo.
const WALK_SPEED: f32 = 0.3;
/// Quanto dura un respiro da fermo, in secondi.
const BREATH_SECONDS: f32 = 0.8;
/// Ogni quanto sbatte le palpebre, e per quanto restano chiuse.
const BLINK_EVERY: f32 = 3.1;
const BLINK_SECONDS: f32 = 0.14;
/// Quanto mastica dopo un boccone, e quanto dura ogni apertura della bocca.
pub const CHEW_SECONDS: f32 = 0.6;
const CHEW_BEAT: f32 = 0.1;
/// Di quanto salgono e scendono i cibi, e in quanto tempo.
const FOOD_BOB: f32 = 0.06;
const FOOD_BOB_SECONDS: f32 = 1.6;
/// Ogni quanto parte una Z, e quanto vola.
pub const SNORE_EVERY: f32 = 1.1;
pub const SNORE_SECONDS: f32 = 2.4;
const Z_SIZE: f32 = 0.35;

/// Il fotogramma giusto: in aria sale o cade, a terra cammina al passo della strada fatta
/// (`stride` conta i cicli di passi) o respira da fermo.
#[must_use]
pub fn pose(velocity: Vec2, grounded: bool, stride: f32, seconds: f32) -> Frame {
    if !grounded {
        return if velocity.y > 0.0 {
            Frame::Jump
        } else {
            Frame::Fall
        };
    }
    if velocity.x.abs() > WALK_SPEED {
        let walk = [
            Frame::Walk0,
            Frame::Walk1,
            Frame::Walk2,
            Frame::Walk3,
            Frame::Walk4,
            Frame::Walk5,
            Frame::Walk6,
            Frame::Walk7,
        ];
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let step = (stride.rem_euclid(1.0) * 8.0) as usize;
        return walk[step.min(7)];
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let breath = (seconds / BREATH_SECONDS) as u32;
    if breath.is_multiple_of(2) {
        Frame::Stand
    } else {
        Frame::Breathe
    }
}

/// Di quanto si alza il corpo a ogni passo, in caselle.
pub const WALK_BOB: f32 = 0.04;

/// Il saltello del corpo: sale mentre le zampe passano sotto, due volte per ciclo.
#[must_use]
pub fn bob(frame: Frame) -> f32 {
    match frame {
        Frame::Walk2 | Frame::Walk6 => WALK_BOB,
        Frame::Walk1 | Frame::Walk3 | Frame::Walk5 | Frame::Walk7 => WALK_BOB / 2.0,
        _ => 0.0,
    }
}

/// Di quanti radianti si inclina il corpo per ogni casella al secondo di salita o di caduta, e al
/// massimo quanto.
const TILT_PER_SPEED: f32 = 0.025;
const MOST_TILT: f32 = 0.3;
/// Quanto in fretta il corpo arriva all'inclinazione giusta, al secondo.
const TILT_RATE: f32 = 14.0;

/// Quanto alza il muso il dinoshark: in su quando sale, un po' in giù quando cade, niente a terra.
#[must_use]
pub fn tilt(rising: f32, grounded: bool) -> f32 {
    if grounded {
        0.0
    } else {
        (rising * TILT_PER_SPEED).clamp(-MOST_TILT / 2.0, MOST_TILT)
    }
}

/// L'inclinazione dopo `seconds`: si avvicina a `target` con dolcezza, senza scatti.
#[must_use]
pub fn follow_tilt(current: f32, target: f32, seconds: f32) -> f32 {
    current + (target - current) * (1.0 - (-TILT_RATE * seconds).exp())
}

/// Le palpebre sono chiuse adesso?
#[must_use]
pub fn blinking(seconds: f32) -> bool {
    seconds.rem_euclid(BLINK_EVERY) > BLINK_EVERY - BLINK_SECONDS
}

/// La bocca è aperta adesso, con `left` secondi ancora da masticare?
#[must_use]
pub fn mouth_open(left: f32) -> bool {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let beat = (left / CHEW_BEAT) as u32;
    left > 0.0 && beat.is_multiple_of(2)
}

/// Quanto sta in su o in giù il cibo `index`: ognuno al suo tempo.
#[must_use]
pub fn food_bob(seconds: f32, index: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let phase = index as f32 * 0.9;
    FOOD_BOB * (seconds / FOOD_BOB_SECONDS * std::f32::consts::TAU + phase).sin()
}

/// Tra `before` e `now` è il momento di una nuova Z?
#[must_use]
pub fn snore_due(before: f32, now: f32) -> bool {
    (before / SNORE_EVERY).floor() < (now / SNORE_EVERY).floor()
}

/// Dove sta una Z dopo `age` secondi, rispetto a dove è partita: sale ondeggiando.
#[must_use]
pub fn snore_offset(age: f32) -> Vec2 {
    Vec2::new(0.25 * age + 0.15 * (age * 3.0).sin(), 0.55 * age)
}

/// Quanti cicli di passi ha fatto il dinoshark, e dov'era al fotogramma prima.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Stride {
    pub cycles: f32,
    pub last_x: Option<f32>,
}

impl Stride {
    /// I passi dopo essere arrivato in `x`.
    #[must_use]
    pub fn walk_to(self, x: f32) -> Self {
        let walked = self.last_x.map_or(0.0, |last| (x - last).abs());
        Self {
            cycles: self.cycles + walked / STRIDE_TILES,
            last_x: Some(x),
        }
    }
}

/// I secondi di masticazione che restano.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Chewing(pub f32);

/// La palpebra chiusa, sopra l'occhio.
#[derive(Component)]
pub struct Eyelid;

/// La bocca aperta che mastica.
#[derive(Component)]
pub struct Mouth;

/// Una Z del sonno: da dove è partita e da quanto vola.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Snore {
    pub from: Vec2,
    pub age: f32,
}

/// Anima il dinoshark e i cibi.
pub struct AnimPlugin;

impl Plugin for AnimPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                dress_dinoshark,
                start_chewing,
                animate_dinoshark,
                show_face,
                bob_foods,
                snore,
                fly_snores,
            )
                .chain()
                .run_if(resource_exists::<Day>)
                .before(TransformSystems::Propagate),
        );
    }
}

/// Un dinoshark appena disegnato riceve palpebra e bocca, nascoste.
fn dress_dinoshark(
    mut commands: Commands,
    art: Res<Art>,
    bodies: Query<Entity, Added<DinosharkBody>>,
) {
    for body in &bodies {
        commands
            .entity(body)
            .insert((Stride::default(), Chewing::default()))
            .with_children(|body| {
                body.spawn((Eyelid, face_part(art.blink.clone())));
                body.spawn((Mouth, face_part(art.gnam.clone())));
                // La cuffia sta sopra la palpebra.
                body.spawn((Nightcap, part(art.nightcap.clone(), CAP_SIZE)))
                    .insert(Transform::from_xyz(0.0, CAP_DROP, 0.06));
            });
    }
}

/// Un pezzo di faccia grande quanto il dinoshark, nascosto, da sovrapporre al fotogramma.
fn face_part(image: Handle<Image>) -> impl Bundle {
    part(image, DINOSHARK_SIZE)
}

/// Un pezzo da sovrapporre al dinoshark, nascosto, con lo stesso centro e lo stesso fondo.
fn part(image: Handle<Image>, size: Vec2) -> impl Bundle {
    (
        Sprite {
            image,
            custom_size: Some(size),
            ..default()
        },
        Anchor::BOTTOM_CENTER,
        Transform::from_xyz(0.0, 0.0, 0.05),
        Visibility::Hidden,
        Lit,
    )
}

fn start_chewing(mut events: MessageReader<DayEvent>, mut chewing: Query<&mut Chewing>) {
    let ate = events
        .read()
        .any(|DayEvent(event)| matches!(event, Event::Ate(_)));
    for mut chewing in &mut chewing {
        if ate {
            chewing.0 = CHEW_SECONDS;
        }
    }
}

pub(crate) fn animate_dinoshark(
    day: Res<Day>,
    art: Res<Art>,
    time: Res<Time>,
    mut bodies: Query<
        (&mut Sprite, &mut Transform, &mut Stride, &mut Chewing),
        With<DinosharkBody>,
    >,
) {
    let dinoshark = day.simulation.dinoshark();
    for (mut sprite, mut transform, mut stride, mut chewing) in &mut bodies {
        *stride = stride.walk_to(dinoshark.position.x.to_f32());
        // A letto il dinoshark sta fermo e respira piano.
        let asleep = day.simulation.day_over();
        let frame = pose(
            if asleep {
                Vec2::ZERO
            } else {
                dinoshark.velocity.to_vec2()
            },
            asleep || dinoshark.grounded,
            stride.cycles,
            time.elapsed_secs(),
        );
        sprite.image = art.frame(frame);
        transform.translation.y = bob(frame);
        // Girato a sinistra il disegno è allo specchio, e il muso si alza dall'altra parte.
        let facing = transform.scale.x.signum();
        let rising = tilt(dinoshark.velocity.y.to_f32(), asleep || dinoshark.grounded);
        let tilted = transform.rotation.to_euler(EulerRot::ZYX).0;
        let tilted = follow_tilt(tilted, rising * facing, time.delta_secs());
        transform.rotation = Quat::from_rotation_z(tilted);
        chewing.0 = (chewing.0 - time.delta_secs()).max(0.0);
    }
}

fn show_face(
    day: Res<Day>,
    time: Res<Time>,
    chewing: Query<&Chewing>,
    mut eyelids: Query<&mut Visibility, (With<Eyelid>, Without<Mouth>)>,
    mut mouths: Query<&mut Visibility, With<Mouth>>,
) {
    let asleep = day.simulation.day_over();
    let closed = asleep || blinking(time.elapsed_secs());
    for mut eyelid in &mut eyelids {
        eyelid.set_if_neq(shown(closed));
    }
    let open = chewing.iter().any(|chewing| mouth_open(chewing.0));
    for mut mouth in &mut mouths {
        mouth.set_if_neq(shown(open));
    }
}

fn shown(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

pub(crate) fn bob_foods(
    day: Res<Day>,
    time: Res<Time>,
    mut foods: Query<(&FoodSprite, Option<&Shake>, &mut Transform), Without<Swallowed>>,
) {
    let tiles = day.simulation.level().foods();
    for (food, shake, mut transform) in &mut foods {
        let shaken = shake.map_or(0.0, |shake| shake_offset(shake.ticks));
        // Lo scenario di una giornata nuova arriva un fotogramma dopo il livello: un cibo che
        // il livello non ha più resta fermo.
        if let Some((tile, _)) = tiles.get(food.0) {
            transform.translation.y =
                tile.as_vec2().y + 0.5 + food_bob(time.elapsed_secs(), food.0) + shaken;
        }
    }
}

/// A letto, dalla testa del dinoshark parte una Z ogni tanto.
fn snore(
    mut commands: Commands,
    day: Res<Day>,
    art: Res<Art>,
    time: Res<Time>,
    dinoshark: Query<&Transform, With<DinosharkSprite>>,
) {
    let now = time.elapsed_secs();
    if !day.simulation.day_over() || !snore_due(now - time.delta_secs(), now) {
        return;
    }
    for transform in &dinoshark {
        let from = transform.translation.truncate() + Vec2::new(0.4, 0.9);
        commands.spawn((
            Snore { from, age: 0.0 },
            Sprite {
                image: art.z.clone(),
                custom_size: Some(Vec2::splat(Z_SIZE)),
                ..default()
            },
            Transform::from_translation(from.extend(3.0)),
        ));
    }
}

fn fly_snores(
    mut commands: Commands,
    time: Res<Time>,
    mut snores: Query<(Entity, &mut Snore, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut snore, mut transform, mut sprite) in &mut snores {
        snore.age += time.delta_secs();
        let position = snore.from + snore_offset(snore.age);
        transform.translation = position.extend(transform.translation.z);
        sprite.color = Color::WHITE.with_alpha((1.0 - snore.age / SNORE_SECONDS).max(0.0));
        if snore.age >= SNORE_SECONDS {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests;
