//! Quello che nello sfondo vive: alberi, erba, fiori, fumo, farfalle, gabbiani (ADR 0095).
//!
//! Ogni disegno è smontato in pezzi, e ogni pezzo si muove per conto suo attorno al proprio perno: le
//! fronde si flettono dal centro alla punta, i rami portano le foglie, le foglie tremano. Le raffiche
//! attraversano il piano e piegano una pianta dopo l'altra. I pezzi e i posti li scrive
//! `tools/living_art.py` in [`drawn`]; come si muovono lo dice [`Stir::look`], una funzione pura.

use std::f32::consts::TAU;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::daylight::Daylight;
use crate::drawing;
use crate::parallax::{Backdrop, UNITS_PER_TILE};

// Una riga per pezzo, come la scrive lo script.
#[rustfmt::skip]
#[allow(
    clippy::approx_constant,
    reason = "sono misure: se una somiglia a 1/π è un caso"
)]
pub mod drawn;

/// Come si muove un pezzo. Le fasi sono in giri, così due pezzi uguali non vanno insieme.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stir {
    Still,
    /// Ondeggia di `sway` radianti, `pace` volte al secondo, e il vento lo piega di `lean`.
    Sways {
        sway: f32,
        pace: f32,
        phase: f32,
        lean: f32,
    },
    /// Brilla e si spegne.
    Glimmers {
        pace: f32,
        phase: f32,
    },
    /// Se ne va di `by` unità e ricomincia ogni `seconds`; si vede solo per una parte `share` del
    /// tempo, e intanto passa dalla prima alla seconda grandezza di `grow`.
    Drifts {
        by: Vec2,
        seconds: f32,
        phase: f32,
        share: f32,
        grow: (f32, f32),
    },
    /// Gira attorno al suo posto disegnando un otto.
    Roams {
        reach: Vec2,
        seconds: f32,
        phase: f32,
    },
    /// Si chiude e si riapre, come l'ala di una farfalla.
    Flaps {
        pace: f32,
        phase: f32,
    },
}

/// Quando si vede un pezzo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hour {
    Any,
    Day,
    Night,
}

impl Hour {
    /// Quanto si vede con questo buio.
    #[must_use]
    pub fn shown(self, darkness: f32) -> f32 {
        match self {
            Self::Any => 1.0,
            Self::Day => 1.0 - darkness,
            Self::Night => darkness,
        }
    }
}

/// Un pezzo di un disegno, in unità: y verso l'alto.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// Dove sta sul foglio, dall'angolo in alto a sinistra: x, y, larghezza e altezza.
    pub spot: [f32; 4],
    /// Il perno dentro al pezzo, come un'[`Anchor`].
    pub pivot: Vec2,
    /// Dove sta il perno rispetto a quello di `parent`, o alla base del disegno.
    pub at: Vec2,
    /// Il pezzo a cui è attaccato: viene sempre prima.
    pub parent: Option<usize>,
    pub stir: Stir,
    pub hour: Hour,
}

/// Una pianta al suo posto, o qualunque altro disegno a pezzi.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    pub pieces: &'static [Piece],
    /// Dove sta la base, in unità dal centro del bordo in basso del piano.
    pub at: Vec2,
    pub scale: f32,
    /// Se guarda dall'altra parte.
    pub flipped: bool,
}

/// Le piante dello stesso foglio sullo stesso piano.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grove {
    /// Il piano a cui sono attaccate.
    pub layer: usize,
    /// Il foglio con i pezzi, dentro `assets`.
    pub sheet: &'static str,
    pub plants: &'static [Plant],
}

/// Dove e come sta un pezzo rispetto a quando è fermo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Di quanto si sposta, in unità.
    pub shift: Vec2,
    pub turn: f32,
    pub scale: Vec2,
    pub alpha: f32,
}

impl Look {
    const STILL: Self = Self {
        shift: Vec2::ZERO,
        turn: 0.0,
        scale: Vec2::ONE,
        alpha: 1.0,
    };
}

impl Stir {
    /// Come sta il pezzo dopo `seconds`, con un vento che va da 0 a 1 e soffia verso `downwind`: 1 se
    /// verso la destra del disegno, -1 se il disegno è girato.
    #[must_use]
    pub fn look(self, seconds: f32, wind: f32, downwind: f32) -> Look {
        match self {
            Self::Still => Look::STILL,
            Self::Sways {
                sway,
                pace,
                phase,
                lean,
            } => {
                // Anche nella bonaccia qualcosa si muove; la raffica allarga il dondolio e piega.
                let swing = sway * (0.4 + 0.9 * wind) * turns(seconds * pace + phase).sin();
                Look {
                    turn: swing - lean * wind * downwind,
                    ..Look::STILL
                }
            }
            Self::Glimmers { pace, phase } => {
                let light = turns(seconds * pace + phase).sin().max(0.0).powi(2);
                Look {
                    scale: Vec2::splat(0.7 + 0.3 * light),
                    alpha: light,
                    ..Look::STILL
                }
            }
            Self::Drifts {
                by,
                seconds: period,
                phase,
                share,
                grow: (from, to),
            } => {
                let along = (seconds / period + phase).fract() / share;
                if along >= 1.0 {
                    return Look {
                        alpha: 0.0,
                        ..Look::STILL
                    };
                }
                // Parte subito e svanisce piano, portato un po' dal vento.
                Look {
                    shift: by * along + Vec2::X * (6.0 * wind * downwind * along),
                    turn: 0.0,
                    scale: Vec2::splat(from.lerp(to, along.sqrt())),
                    alpha: (8.0 * along).min(1.0) * (1.0 - along).powf(0.8),
                }
            }
            Self::Roams {
                reach,
                seconds: period,
                phase,
            } => {
                let round = turns(seconds / period + phase);
                let flutter = Vec2::new(0.0, 0.12 * (7.0 * round).sin());
                Look {
                    shift: reach * (Vec2::new(round.sin(), (2.0 * round).sin()) + flutter),
                    ..Look::STILL
                }
            }
            Self::Flaps { pace, phase } => {
                let open = 0.5 + 0.5 * turns(seconds * pace + phase).cos();
                Look {
                    scale: Vec2::new(0.25 + 0.75 * open, 1.0),
                    ..Look::STILL
                }
            }
        }
    }
}

/// Un angolo da un numero di giri, di cui conta solo la parte dopo la virgola.
fn turns(turns: f32) -> f32 {
    TAU * turns.fract()
}

/// Ogni quanti secondi passa una raffica, e una più debole che le si accavalla.
const GUST_SECONDS: f32 = 9.0;
const BREEZE_SECONDS: f32 = 5.3;
/// Quanto è largo un piano, in unità: le raffiche si ripetono con lui, così le sue copie combaciano.
const PLANE: f32 = 2048.0;

/// Il vento adesso, da 0 a 1, a `x` unità dal centro del piano: una raffica che va verso destra.
#[must_use]
pub fn wind(seconds: f32, x: f32) -> f32 {
    let crest = |period: f32, across: f32| {
        0.5 + 0.5 * turns((seconds / period - across * x / PLANE).rem_euclid(1.0)).sin()
    };
    // La cresta è stretta: tra una raffica e l'altra c'è quasi bonaccia.
    0.72 * crest(GUST_SECONDS, 2.0).powi(3) + 0.28 * crest(BREEZE_SECONDS, 3.0)
}

/// Un pezzo sullo schermo.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Living {
    pub piece: &'static Piece,
    /// Dove sta la sua pianta, in unità dal centro del piano: lì sente il vento.
    pub x: f32,
    pub downwind: f32,
}

impl Living {
    /// Come sta adesso.
    #[must_use]
    pub fn look(&self, seconds: f32) -> Look {
        let wind = wind(seconds, self.x);
        self.piece.stir.look(seconds, wind, self.downwind)
    }
}

/// Il piano da cui un pezzo prende la luce.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LitBy(pub Entity);

/// Quanto si staccano in profondità due pezzi vicini, e due piante: le loro chiome si coprono.
const PIECE_Z: f32 = 0.0004;
const PLANT_Z: f32 = 0.05;

/// Dove si pianta un disegno a pezzi.
#[derive(Debug, Clone)]
pub struct Soil {
    /// Chi lo porta con sé.
    pub ground: Entity,
    /// Il foglio dei pezzi, e quanti dei suoi pixel ci sono in un'unità.
    pub sheet: Handle<Image>,
    pub density: f32,
    /// Quanto è grande un'unità, per chi lo porta.
    pub unit: f32,
    pub z: f32,
    /// A che punto del piano sente il vento, in unità dal centro.
    pub x: f32,
}

/// Pianta un disegno a pezzi. `dress` aggiunge a ogni pezzo quello che serve a chi lo pianta.
pub fn plant<B: Bundle>(
    commands: &mut Commands,
    plant: &Plant,
    soil: &Soil,
    dress: impl Fn() -> B,
) {
    let downwind = if plant.flipped { -1.0 } else { 1.0 };
    let scale = plant.scale * soil.unit;
    let root = commands
        .spawn((
            Transform::from_translation((plant.at * soil.unit).extend(soil.z))
                .with_scale(Vec3::new(downwind * scale, scale, 1.0)),
            Visibility::Inherited,
            ChildOf(soil.ground),
        ))
        .id();
    let mut spawned: Vec<Entity> = Vec::with_capacity(plant.pieces.len());
    for (index, piece) in plant.pieces.iter().enumerate() {
        let [x, y, width, height] = piece.spot;
        let corner = Vec2::new(x, y) * soil.density;
        let size = Vec2::new(width, height);
        // La profondità si somma lungo la catena: conta solo la distanza da chi lo porta.
        let (parent, steps) = piece
            .parent
            .map_or((root, index), |parent| (spawned[parent], index - parent));
        #[allow(clippy::cast_precision_loss, reason = "i pezzi sono pochi")]
        let depth = steps as f32 * PIECE_Z;
        let entity = commands
            .spawn((
                Living {
                    piece,
                    x: soil.x,
                    downwind,
                },
                dress(),
                Sprite {
                    image: soil.sheet.clone(),
                    rect: Some(Rect::from_corners(corner, corner + size * soil.density)),
                    custom_size: Some(size),
                    ..default()
                },
                Anchor(piece.pivot),
                Transform::from_translation(piece.at.extend(depth)),
                ChildOf(parent),
            ))
            .id();
        spawned.push(entity);
    }
}

pub struct LivingPlugin;

impl Plugin for LivingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (plant_groves, stir, light_up)
                .chain()
                .before(TransformSystems::Propagate),
        );
    }
}

/// Ogni copia di un piano riceve le sue piante.
fn plant_groves(
    mut commands: Commands,
    art: Res<Art>,
    backdrops: Query<(Entity, &Backdrop), Added<Backdrop>>,
) {
    for (entity, backdrop) in &backdrops {
        let density = drawing::pixels_per_unit(backdrop.spec().blur);
        let mut z = 0.5;
        for (index, grove) in backdrop.place.groves().iter().enumerate() {
            if grove.layer != backdrop.layer {
                continue;
            }
            for each in grove.plants {
                let soil = Soil {
                    ground: entity,
                    sheet: art.grove(backdrop.place, index),
                    density,
                    unit: 1.0 / UNITS_PER_TILE,
                    z,
                    x: each.at.x,
                };
                plant(&mut commands, each, &soil, || LitBy(entity));
                z += PLANT_Z;
            }
        }
    }
}

/// Muove tutti i pezzi.
fn stir(time: Res<Time>, mut pieces: Query<(&Living, &mut Transform, &mut Sprite)>) {
    let seconds = time.elapsed_secs();
    for (living, mut transform, mut sprite) in &mut pieces {
        let look = living.look(seconds);
        let at = living.piece.at + look.shift;
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        transform.rotation = Quat::from_rotation_z(look.turn);
        transform.scale = look.scale.extend(1.0);
        sprite.color.set_alpha(look.alpha);
    }
}

/// I pezzi prendono la luce e la foschia del loro piano; quello che si accende di notte fa luce da sé.
fn light_up(
    daylight: Option<Res<Daylight>>,
    backdrops: Query<&Sprite, With<Backdrop>>,
    mut pieces: Query<(&Living, &LitBy, &mut Sprite), Without<Backdrop>>,
) {
    let Some(daylight) = daylight else {
        return;
    };
    for (living, LitBy(ground), mut sprite) in &mut pieces {
        let hour = living.piece.hour;
        let tint = match backdrops.get(*ground) {
            Ok(ground) if hour != Hour::Night => ground.color,
            _ => Color::WHITE,
        };
        let alpha = sprite.color.alpha() * hour.shown(daylight.darkness);
        sprite.color = tint.with_alpha(alpha);
    }
}

#[cfg(test)]
mod tests;
