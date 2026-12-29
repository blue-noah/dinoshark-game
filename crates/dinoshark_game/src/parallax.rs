//! Lo sfondo a più piani: ogni piano scorre più lento quanto più è lontano, in orizzontale e in
//! verticale, si ripete senza fine e si tinge della luce del momento, con un velo di foschia sui
//! piani lontani. Ogni posto ha la sua pila di piani.

use bevy::prelude::*;

use bevy::sprite::Anchor;

use crate::art::Art;
use crate::daylight::{Daylight, HORIZON_Y, blend, light, sky, sunset};
use crate::place::Place;

/// Un piano dello sfondo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Il disegno, dentro `assets`.
    pub path: &'static str,
    /// Quanto scorre rispetto al gioco, in orizzontale e in verticale: 0 fermo come il cielo, 1 come
    /// il terreno, oltre 1 davanti.
    pub factor: Vec2,
    /// Larghezza e altezza nel mondo, in caselle: i disegni usano 64 unità per casella.
    pub size: Vec2,
    /// Dove poggia il bordo inferiore, nel mondo, con la telecamera a [`REST_CAMERA_Y`].
    pub bottom: f32,
    /// Profondità di disegno: i piani lontani hanno z più basso.
    pub z: f32,
    /// Quanto il piano prende il colore dell'orizzonte: la foschia della distanza.
    pub haze: f32,
    /// Quanto scorre da solo, in caselle al secondo: il vento sulle nuvole, le onde sul mare.
    pub drift: f32,
    /// Quanto è sfumato, in unità del disegno: più è lontano, più è sfumato; 0 nitido.
    pub blur: u8,
    /// Quanto sale e scende piano, in caselle: il mare che si gonfia.
    pub swell: f32,
    /// Quanto sale al tramonto, in caselle: le nuvole si alzano e lasciano vedere il sole.
    pub climb: f32,
    /// Se si accende solo al tramonto, con i suoi colori: il cielo che si specchia nel mare.
    pub glow: bool,
}

const fn layer(
    path: &'static str,
    factor: Vec2,
    height_units: f32,
    bottom: f32,
    z: f32,
    haze: f32,
    drift: f32,
) -> Layer {
    Layer {
        path,
        factor,
        size: Vec2::new(BEACH_WIDTH, height_units / UNITS_PER_TILE),
        bottom,
        z,
        haze,
        drift,
        blur: 0,
        swell: 0.0,
        climb: 0.0,
        glow: false,
    }
}

/// Unità dei disegni dello sfondo per casella.
pub const UNITS_PER_TILE: f32 = 64.0;
/// Larghezza di ogni piano della spiaggia, in caselle: 2048 unità.
pub const BEACH_WIDTH: f32 = 2048.0 / UNITS_PER_TILE;

/// La spiaggia del mondo rosso, dal piano più lontano al primo piano.
pub const BEACH: [Layer; 10] = [
    Layer {
        blur: 2,
        ..layer(
            "art/beach/clouds_far.svg",
            Vec2::new(0.04, 0.08),
            288.0,
            6.0,
            -80.0,
            0.3,
            0.12,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/beach/islands.svg",
            Vec2::new(0.1, HORIZON_RISE),
            168.0,
            HORIZON_Y - 0.3,
            -70.0,
            0.45,
            0.0,
        )
    },
    Layer {
        blur: 1,
        climb: 1.7,
        ..layer(
            "art/beach/clouds_near.svg",
            Vec2::new(0.16, HORIZON_RISE),
            224.0,
            HORIZON_Y + 0.4,
            -60.0,
            0.2,
            0.25,
        )
    },
    Layer {
        blur: 1,
        swell: 0.03,
        ..layer(
            "art/beach/sea.svg",
            Vec2::new(0.22, HORIZON_RISE),
            SEA_UNITS,
            HORIZON_Y - SEA_UNITS / UNITS_PER_TILE,
            -50.0,
            0.15,
            0.0,
        )
    },
    // La luce moltiplica i colori, e il verde acqua con l'arancione darebbe un verde oliva: al
    // tramonto il mare prende i colori del cielo da questo velo (ADR 0053).
    Layer {
        blur: 1,
        swell: 0.03,
        glow: true,
        ..layer(
            "art/beach/sea_sunset.svg",
            Vec2::new(0.22, HORIZON_RISE),
            SEA_UNITS,
            HORIZON_Y - SEA_UNITS / UNITS_PER_TILE,
            -49.5,
            0.0,
            0.0,
        )
    },
    Layer {
        blur: 1,
        swell: 0.06,
        ..layer(
            "art/beach/sea_glints.svg",
            Vec2::new(0.22, HORIZON_RISE),
            GLINTS_UNITS,
            HORIZON_Y - GLINTS_UNITS / UNITS_PER_TILE,
            -49.0,
            0.15,
            -0.35,
        )
    },
    Layer {
        swell: 0.09,
        ..layer(
            "art/beach/sea_waves.svg",
            Vec2::new(0.22, HORIZON_RISE),
            GLINTS_UNITS,
            HORIZON_Y - GLINTS_UNITS / UNITS_PER_TILE,
            -48.5,
            0.15,
            0.22,
        )
    },
    layer(
        "art/beach/dunes_back.svg",
        Vec2::new(0.5, 0.5),
        SHORE_UNITS,
        -1.5,
        -41.0,
        0.05,
        0.0,
    ),
    layer(
        "art/beach/dunes.svg",
        Vec2::new(0.5, 0.5),
        DUNES_UNITS,
        -1.5,
        -40.0,
        0.05,
        0.0,
    ),
    Layer {
        blur: 2,
        ..layer(
            "art/beach/front.svg",
            Vec2::new(1.3, 1.3),
            96.0,
            -0.8,
            5.0,
            0.0,
            0.0,
        )
    },
];

/// Il bosco: montagne lontane, colline, il bosco fitto, il prato con gli alberi.
pub const FOREST: [Layer; 8] = [
    Layer {
        blur: 4,
        ..layer(
            "art/sky/clouds_far.svg",
            Vec2::new(0.04, 0.08),
            288.0,
            6.0,
            -80.0,
            0.3,
            0.12,
        )
    },
    Layer {
        blur: 4,
        ..layer(
            "art/forest/mountains.svg",
            Vec2::new(0.1, HORIZON_RISE),
            240.0,
            HORIZON_Y - 0.6,
            -70.0,
            0.45,
            0.0,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/sky/clouds_near.svg",
            Vec2::new(0.16, HORIZON_RISE),
            224.0,
            HORIZON_Y + 0.4,
            -60.0,
            0.2,
            0.25,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/forest/hills.svg",
            Vec2::new(0.22, HORIZON_RISE),
            HILLS_UNITS,
            HORIZON_Y + 0.8 - HILLS_UNITS / UNITS_PER_TILE,
            -50.0,
            0.2,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/forest/treeline.svg",
            Vec2::new(0.35, 0.3),
            WOODS_UNITS,
            4.0 - HILLS_UNITS / UNITS_PER_TILE,
            -45.0,
            0.1,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/forest/meadow_back.svg",
            Vec2::new(0.5, 0.5),
            576.0,
            -1.5,
            -41.0,
            0.05,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/forest/meadow.svg",
            Vec2::new(0.5, 0.5),
            576.0,
            -1.5,
            -40.0,
            0.05,
            0.0,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/forest/front.svg",
            Vec2::new(1.3, 1.3),
            96.0,
            -0.8,
            5.0,
            0.0,
            0.0,
        )
    },
];

/// La montagna innevata: cime, pendii, abeti lontani, la neve con gli abeti.
pub const SNOW: [Layer; 8] = [
    Layer {
        blur: 4,
        ..layer(
            "art/sky/clouds_far.svg",
            Vec2::new(0.04, 0.08),
            288.0,
            6.0,
            -80.0,
            0.3,
            0.12,
        )
    },
    Layer {
        blur: 4,
        ..layer(
            "art/snow/peaks.svg",
            Vec2::new(0.1, HORIZON_RISE),
            240.0,
            HORIZON_Y - 0.6,
            -70.0,
            0.45,
            0.0,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/sky/clouds_near.svg",
            Vec2::new(0.16, HORIZON_RISE),
            224.0,
            HORIZON_Y + 0.4,
            -60.0,
            0.2,
            0.25,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/snow/slopes.svg",
            Vec2::new(0.22, HORIZON_RISE),
            HILLS_UNITS,
            HORIZON_Y + 0.8 - HILLS_UNITS / UNITS_PER_TILE,
            -50.0,
            0.2,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/snow/pines_far.svg",
            Vec2::new(0.35, 0.3),
            WOODS_UNITS,
            4.0 - HILLS_UNITS / UNITS_PER_TILE,
            -45.0,
            0.1,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/snow/snow_back.svg",
            Vec2::new(0.5, 0.5),
            576.0,
            -1.5,
            -41.0,
            0.05,
            0.0,
        )
    },
    Layer {
        blur: 1,
        ..layer(
            "art/snow/snow_front.svg",
            Vec2::new(0.5, 0.5),
            576.0,
            -1.5,
            -40.0,
            0.05,
            0.0,
        )
    },
    Layer {
        blur: 2,
        ..layer(
            "art/snow/front.svg",
            Vec2::new(1.3, 1.3),
            96.0,
            -0.8,
            5.0,
            0.0,
            0.0,
        )
    },
];

/// Altezza delle colline e dei boschi lontani, in unità: scendono dietro il prato.
const HILLS_UNITS: f32 = 384.0;
/// Altezza dei boschi lontani, in unità: come le colline più un margine sopra le punte degli
/// alberi, che altrimenti verrebbero tagliate. Poggiano dove poggiano le colline.
const WOODS_UNITS: f32 = HILLS_UNITS + 64.0;

/// Altezza del mare, in unità: scende tanto da restare dietro le dune anche quando la telecamera
/// sale in alto.
const SEA_UNITS: f32 = 384.0;
/// Altezza dei luccichii, in unità: solo la parte alta del mare.
const GLINTS_UNITS: f32 = 208.0;

/// Altezza della riva con le palme e della duna davanti, in unità: solo la parte bassa delle 576 su
/// cui si misurano gli alberi, perché sopra non c'è niente da disegnare (ADR 0052).
const SHORE_UNITS: f32 = 352.0;
const DUNES_UNITS: f32 = 304.0;

/// L'altezza della telecamera per cui sono disegnati i piani: il primo livello della spiaggia con il
/// dinoshark a terra.
pub const REST_CAMERA_Y: f32 = 4.5;
/// Quanto scorre in verticale l'orizzonte: mare, isole, sole e sfumatura del cielo lo seguono
/// insieme, così non si staccano mai.
pub const HORIZON_RISE: f32 = 0.15;

/// Dove sta nel mondo un punto disegnato in `y` su un piano che in verticale scorre di `factor`,
/// con la telecamera in `camera_y`: sullo schermo si sposta di `factor` caselle per ogni casella
/// della telecamera.
#[must_use]
pub fn layer_y(y: f32, camera_y: f32, factor: f32) -> f32 {
    y + (camera_y - REST_CAMERA_Y) * (1.0 - factor)
}

/// Quante volte al secondo si gonfia il mare.
const SWELL_RATE: f32 = 0.2;

/// Il gonfiarsi del mare adesso, da -1 a 1: ogni piano con il suo ritmo, così le onde si
/// incrociano.
#[must_use]
pub fn swell(seconds: f32, layer: usize) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let layer = layer as f32;
    (std::f32::consts::TAU * SWELL_RATE * (1.0 + 0.3 * layer) * seconds + layer).sin()
}

/// La vista più larga che lo sfondo copre, in caselle: uno schermo ultra-largo.
pub const MAX_VIEW_WIDTH: f32 = 40.0;

/// Quante copie di un piano largo `width` servono per coprire la vista più larga mentre scorre.
#[must_use]
pub fn copies(width: f32) -> usize {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let needed = (MAX_VIEW_WIDTH / width).ceil() as usize;
    needed + 1
}

/// Il centro della copia `copy` di un piano, nel mondo, con la telecamera in `camera_x` e il
/// piano spostato da solo di `drifted` caselle verso destra.
///
/// Rispetto allo schermo il piano scorre di `factor` caselle per ogni casella della telecamera;
/// le copie si danno il cambio così che la vista sia sempre coperta.
#[must_use]
pub fn copy_x(camera_x: f32, factor: f32, width: f32, copy: usize, drifted: f32) -> f32 {
    let scroll = (camera_x * factor - drifted).rem_euclid(width);
    #[allow(clippy::cast_precision_loss)]
    let copy = copy as f32;
    camera_x - MAX_VIEW_WIDTH / 2.0 - scroll + width * (copy + 0.5)
}

/// Il colore con cui tingere un piano: la luce del momento, velata dall'orizzonte se è lontano. Un
/// piano del tramonto ha già i suoi colori: compare e sparisce con il tramonto.
#[must_use]
pub fn layer_tint(layer: &Layer, progress: f32, darkness: f32) -> Color {
    if layer.glow {
        return Color::WHITE.with_alpha(sunset(progress, darkness));
    }
    let horizon = sky(progress, darkness).horizon;
    blend(light(progress, darkness), horizon, layer.haze)
}

/// Una copia di un piano dello sfondo.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backdrop {
    pub place: Place,
    pub layer: usize,
    pub copy: usize,
}

impl Backdrop {
    /// Il piano di cui è una copia.
    #[must_use]
    pub fn spec(&self) -> &'static Layer {
        &self.place.layers()[self.layer]
    }
}

/// Disegna lo sfondo e lo fa scorrere.
pub struct ParallaxPlugin;

impl Plugin for ParallaxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Place>()
            .add_systems(Update, spawn_backdrop.run_if(resource_changed::<Place>))
            .add_systems(
                PostUpdate,
                (scroll_backdrop, tint_backdrop).before(TransformSystems::Propagate),
            );
    }
}

/// Cambiato il posto cambia lo sfondo: via i piani di prima, dentro quelli nuovi.
fn spawn_backdrop(
    mut commands: Commands,
    art: Res<Art>,
    place: Res<Place>,
    old: Query<Entity, With<Backdrop>>,
) {
    for backdrop in &old {
        commands.entity(backdrop).despawn();
    }
    for (index, layer) in place.layers().iter().enumerate() {
        let image = art.layer(*place, index);
        for copy in 0..copies(layer.size.x) {
            commands.spawn((
                Backdrop {
                    place: *place,
                    layer: index,
                    copy,
                },
                Sprite {
                    image: image.clone(),
                    custom_size: Some(layer.size),
                    ..default()
                },
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, layer.bottom, layer.z),
            ));
        }
    }
}

fn scroll_backdrop(
    time: Res<Time>,
    daylight: Res<Daylight>,
    camera: Single<&Transform, (With<Camera2d>, Without<Backdrop>)>,
    mut copies: Query<(&Backdrop, &mut Transform)>,
) {
    let sunset = sunset(daylight.progress, daylight.darkness);
    for (backdrop, mut transform) in &mut copies {
        let layer = backdrop.spec();
        transform.translation.x = copy_x(
            camera.translation.x,
            layer.factor.x,
            layer.size.x,
            backdrop.copy,
            layer.drift * time.elapsed_secs(),
        );
        transform.translation.y = layer_y(layer.bottom, camera.translation.y, layer.factor.y)
            + layer.swell * swell(time.elapsed_secs(), backdrop.layer)
            + layer.climb * sunset;
    }
}

fn tint_backdrop(daylight: Res<Daylight>, mut copies: Query<(&Backdrop, &mut Sprite)>) {
    for (backdrop, mut sprite) in &mut copies {
        sprite.color = layer_tint(backdrop.spec(), daylight.progress, daylight.darkness);
    }
}

#[cfg(test)]
mod tests;
