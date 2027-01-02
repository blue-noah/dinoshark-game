//! La scena del titolo: ogni pezzo è uno sprite figlio della telecamera, e dove sta, quant'è grande e
//! come si muove lo dice [`look`], una funzione pura del tempo e dello schermo. Le misure sono in
//! caselle, dal centro dello schermo, come nella telecamera.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Difficulty, Horizontal};

use super::art::{LETTERS, Layer, TitleArt};
use super::shine;
use super::{Phase, TitleScreen};
use crate::anim::{Frame, STRIDE_TILES, pose};
use crate::art::Art;
use crate::drawing::PIXELS_PER_UNIT;
use crate::living::{Plant, Soil, drawn, plant};
use crate::palette::TITLE_VEIL;
use crate::touch::{SafeArea, Screen};
use crate::view::{DINOSHARK_SIZE, VIEW_HEIGHT};

/// Sopra il gioco e il riepilogo, sotto la cornice.
const TITLE_Z: f32 = 420.0;

/// Le nuvolette che passano, e i luccichii sul mare.
pub const DRIFTERS: usize = 4;
pub const GLINTS: usize = 22;

/// Un lato dello schermo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    const BOTH: [Self; 2] = [Self::Left, Self::Right];

    /// -1 a sinistra, 1 a destra.
    fn sign(self) -> f32 {
        match self {
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }
}

/// Un pezzo della scena.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Sky,
    Rays,
    Drifter(usize),
    BigCloud(Side),
    Hills,
    Sea,
    Boat,
    Waves,
    Glint(usize),
    Ground,
    Rainbow,
    LogoCloud(Side),
    Shadow,
    Dinoshark,
    Palm(Side),
    Fern(Side),
    Letter(Layer, usize),
    Start,
    Word,
    Arrow(Side),
    Veil,
}

impl Piece {
    /// Tutti i pezzi, da quello più lontano.
    #[must_use]
    pub fn all() -> Vec<Self> {
        let sides = |piece: fn(Side) -> Self| Side::BOTH.map(piece);
        let mut all = vec![Self::Sky, Self::Rays];
        all.extend((0..DRIFTERS).map(Self::Drifter));
        all.extend(sides(Self::BigCloud));
        all.extend([Self::Hills, Self::Sea, Self::Boat, Self::Waves]);
        all.extend((0..GLINTS).map(Self::Glint));
        all.extend([Self::Ground, Self::Rainbow]);
        all.extend(sides(Self::LogoCloud));
        all.extend([Self::Shadow, Self::Dinoshark]);
        all.extend(sides(Self::Palm));
        all.extend(sides(Self::Fern));
        for layer in Layer::ALL {
            all.extend((0..LETTERS).map(|index| Self::Letter(layer, index)));
        }
        all.extend([Self::Start, Self::Word]);
        all.extend(sides(Self::Arrow));
        all.push(Self::Veil);
        all
    }

    /// Il punto del disegno che sta nel posto detto da [`look`], e intorno a cui gira.
    fn anchor(self) -> Anchor {
        match self {
            Self::Sky | Self::Sea | Self::Waves | Self::Ground => Anchor::TOP_CENTER,
            Self::BigCloud(_) | Self::Hills | Self::Boat | Self::Dinoshark | Self::Fern(_) => {
                Anchor::BOTTOM_CENTER
            }
            _ => Anchor::CENTER,
        }
    }

    /// I pezzi di destra sono quelli di sinistra girati; la freccia pure.
    fn flipped(self) -> bool {
        matches!(
            self,
            Self::BigCloud(Side::Right)
                | Self::LogoCloud(Side::Right)
                | Self::Palm(Side::Right)
                | Self::Fern(Side::Right)
                | Self::Arrow(Side::Right)
        )
    }

    /// La pianta a pezzi di una palma o di una felce, e il suo foglio: si muovono da sé.
    fn plant(self, title: &TitleArt) -> Option<(Plant, Handle<Image>)> {
        let (pieces, sheet, scale) = match self {
            Self::Palm(_) => (drawn::TITLE_PALM, &title.palm, PALM_SIZE / 288.0),
            Self::Fern(side) => (drawn::TITLE_FERN, &title.fern, fern_width(side) / 330.0),
            _ => return None,
        };
        let plant = Plant {
            pieces,
            at: Vec2::ZERO,
            scale,
            flipped: self.flipped(),
        };
        Some((plant, sheet.clone()))
    }

    fn image(self, title: &TitleArt, art: &Art) -> Handle<Image> {
        match self {
            Self::Sky => title.sky.clone(),
            Self::Rays => title.rays.clone(),
            Self::Drifter(_) => title.small_cloud.clone(),
            Self::BigCloud(_) => title.big_cloud.clone(),
            Self::Hills => title.hills.clone(),
            Self::Sea => title.sea.clone(),
            Self::Boat => title.boat.clone(),
            Self::Waves => title.waves.clone(),
            Self::Glint(_) => title.sparkle.clone(),
            Self::Ground => title.ground.clone(),
            Self::Rainbow => title.rainbow.clone(),
            Self::LogoCloud(_) => title.logo_cloud.clone(),
            Self::Shadow => art.shadow.clone(),
            Self::Dinoshark => art.frame(Frame::Stand),
            Self::Letter(layer, index) => title.letters[index][layer as usize].clone(),
            Self::Start => title.start.clone(),
            Self::Word => title.words[Difficulty::default().index()].clone(),
            Self::Arrow(_) => title.arrow.clone(),
            // Il velo è una tinta sola; palme e felci sono a pezzi.
            Self::Veil | Self::Palm(_) | Self::Fern(_) => Handle::default(),
        }
    }
}

/// Come appare un pezzo: dove sta, quant'è grande, di quanto è girato e quanto si vede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub at: Vec2,
    pub size: Vec2,
    pub turn: f32,
    pub alpha: f32,
}

/// Le misure dei disegni, in unità dei loro SVG: 64 per casella nel fondale.
const UNIT: f32 = 1.0 / 64.0;
/// Il fondale è largo così: di più lo schermo si riempie allargandolo.
pub const SCENE_WIDTH: f32 = 1408.0 * UNIT;
const HORIZON: f32 = -0.45;
/// La cima del foglio del prato e la riga su cui cammina il dinoshark.
const GROUND_TOP: f32 = -1.7;
pub const FLOOR: f32 = -2.75;

/// Quant'è larga ogni lettera e quanto si avanza alla prossima, nelle unità dei disegni, oltre al
/// margine: li stampa `tools/title_art.py`.
pub const LETTER_WIDTHS: [f32; LETTERS] =
    [105.0, 56.0, 99.0, 110.0, 104.0, 99.0, 112.0, 102.0, 101.0];
const LETTER_HEIGHT: f32 = 138.0;
/// Quanto si coprono i margini di due lettere vicine.
const OVERLAP: f32 = 17.0;
const LOGO_WIDTH: f32 = 790.0;
const LOGO_Y: f32 = 2.5;
/// Quanto è grande la chioma di palma, in caselle: il suo disegno ha il centro in mezzo.
const PALM_SIZE: f32 = 5.0;
/// Un po' schiacciato, perché la cima stia nello schermo.
const RAINBOW_HEIGHT: f32 = 235.0;
/// Quant'è largo il titolo: al massimo queste caselle, o questa parte dello schermo.
const LOGO_TILES: f32 = 11.9;
const LOGO_SHARE: f32 = 0.9;

/// Le parole delle difficoltà, nell'ordine di [`Difficulty::ALL`], e quanto è alta una parola.
pub const WORD_SIZES: [Vec2; 3] = [
    Vec2::new(317.0, 122.0),
    Vec2::new(474.0, 122.0),
    Vec2::new(319.0, 122.0),
];
const WORD_HEIGHT: f32 = 0.42;
const WORD_Y: f32 = -4.55;
/// Le frecce stanno ai lati della parola più lunga: non si spostano cambiandola.
const ARROW_X: f32 = 1.3;
const ARROW_SIZE: f32 = 0.5;
/// Intorno a una freccia si tocca più largo di quanto si vede.
const ARROW_REACH: f32 = 0.55;

/// Lo schermo visto dalla scena: metà della larghezza e quanto coprono i bordi, in caselle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    pub half: f32,
    /// Quanto salgono START e la difficoltà sopra la barra della Home.
    pub lift: f32,
}

impl Stage {
    #[must_use]
    pub fn new(screen: &Screen) -> Self {
        let tiles = screen.tiles_per_point();
        Self {
            half: screen.size.x * tiles / 2.0,
            lift: (screen.safe.bottom * tiles - 0.15).max(0.0),
        }
    }

    /// Caselle per unità del titolo.
    fn logo(self) -> f32 {
        (2.0 * self.half * LOGO_SHARE).min(LOGO_TILES) / LOGO_WIDTH
    }

    /// Di quanto allargare il fondale perché arrivi ai bordi.
    fn stretch(self) -> f32 {
        (2.0 * self.half / SCENE_WIDTH).max(1.0)
    }
}

/// Il centro della lettera `index`, dal centro del titolo e nelle unità dei disegni.
#[must_use]
pub fn letter_x(index: usize) -> f32 {
    let all: f32 = LETTER_WIDTHS.iter().map(|width| width - OVERLAP).sum();
    let before: f32 = LETTER_WIDTHS[..index]
        .iter()
        .map(|width| width - OVERLAP)
        .sum();
    before + (LETTER_WIDTHS[index] - OVERLAP) / 2.0 - all / 2.0
}

/// Un'onda tra -1 e 1 che ricomincia ogni `period` secondi, sfasata di `phase` giri.
fn wave(seconds: f32, period: f32, phase: f32) -> f32 {
    (TAU * (seconds / period + phase)).sin()
}

/// Quanto è largo il cespuglio di felci, in caselle: a destra è più piccolo.
fn fern_width(side: Side) -> f32 {
    match side {
        Side::Left => 4.4,
        Side::Right => 3.9,
    }
}

/// La freccia sotto il punto dello schermo, se ce n'è una.
#[must_use]
pub fn arrow_at(screen: &Screen, point: Vec2) -> Option<Horizontal> {
    let (stage, at) = (Stage::new(screen), screen.to_view(point));
    [
        (Side::Left, Horizontal::Left),
        (Side::Right, Horizontal::Right),
    ]
    .into_iter()
    .find(|(side, _)| at.distance(arrow(*side, stage)) <= ARROW_REACH)
    .map(|(_, direction)| direction)
}

fn arrow(side: Side, stage: Stage) -> Vec2 {
    Vec2::new(side.sign() * ARROW_X, WORD_Y + stage.lift)
}

/// Che cosa fa il dinoshark: dove sta, da che parte guarda e quale fotogramma mostra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walk {
    pub at: Vec2,
    pub right: bool,
    pub frame: Frame,
}

/// Quanto corre, quanto si ferma a ogni capo del prato e quanto dura ognuno dei due saltelli.
const WALK_SPEED: f32 = 1.3;
const REST_SECONDS: f32 = 2.4;
const HOP_SECONDS: f32 = 0.55;
const HOP_HEIGHT: f32 = 0.7;
/// Quando comincia a saltellare, dopo essersi girato verso chi guarda.
const HOP_AFTER: f32 = 0.7;

/// Il dinoshark va avanti e indietro sul prato; a ogni capo si ferma, saltella due volte e si gira.
#[must_use]
pub fn walk(seconds: f32, stage: Stage) -> Walk {
    let reach = (stage.half - 1.6).clamp(0.4, 3.7);
    let crossing = 2.0 * reach / WALK_SPEED;
    let half_turn = crossing + REST_SECONDS;
    let time = (seconds + crossing / 2.0) % (2.0 * half_turn);
    let right = time < half_turn;
    let time = time % half_turn;
    let sign = if right { 1.0 } else { -1.0 };
    let along = (time * WALK_SPEED).min(2.0 * reach);
    let resting = time - crossing;
    let hopping = resting - HOP_AFTER;
    let (height, frame) = if resting < 0.0 {
        let step = along / STRIDE_TILES;
        (0.0, pose(Vec2::new(sign, 0.0), true, step, seconds))
    } else if (0.0..2.0 * HOP_SECONDS).contains(&hopping) {
        let hop = hopping % HOP_SECONDS / HOP_SECONDS;
        let rising = Vec2::new(0.0, 0.5 - hop);
        ((PI * hop).sin(), pose(rising, false, 0.0, seconds))
    } else {
        (0.0, pose(Vec2::ZERO, true, 0.0, seconds))
    };
    Walk {
        at: Vec2::new(sign * (along - reach), FLOOR + HOP_HEIGHT * height),
        right,
        frame,
    }
}

/// Un numero tra 0 e 1 che dipende solo da `index`: sparge i luccichii sempre allo stesso modo.
#[allow(clippy::cast_precision_loss, reason = "i pezzi sono pochi")]
fn scattered(index: usize, salt: f32) -> f32 {
    ((index as f32 + 1.0) * salt).fract()
}

/// Come appare un pezzo dopo `seconds` secondi. `title` dice che cosa si è scelto e se si comincia.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "i pezzi sono pochi")]
#[allow(
    clippy::too_many_lines,
    reason = "un elenco: un caso breve per ogni pezzo"
)]
pub fn look(piece: Piece, title: &TitleScreen, seconds: f32, stage: Stage) -> Look {
    let still = |x: f32, y: f32, width: f32, height: f32| Look {
        at: Vec2::new(x, y),
        size: Vec2::new(width, height),
        turn: 0.0,
        alpha: 1.0,
    };
    // Un foglio largo del fondale, `height` unità di altezza.
    let sheet =
        |x: f32, y: f32, height: f32| still(x, y, SCENE_WIDTH * stage.stretch(), height * UNIT);
    let (half, logo) = (stage.half, stage.logo());
    match piece {
        Piece::Sky => still(
            0.0,
            VIEW_HEIGHT / 2.0,
            2.0 * half,
            VIEW_HEIGHT / 2.0 - HORIZON + 0.1,
        ),
        // I raggi girano piano intorno al sole nascosto sotto l'orizzonte.
        Piece::Rays => Look {
            turn: seconds * 0.05,
            alpha: 0.6 + 0.12 * wave(seconds, 7.0, 0.0),
            ..still(0.0, HORIZON - 0.1, 18.0, 18.0)
        },
        Piece::Drifter(index) => {
            let size = 1.5 + 0.9 * scattered(index, 0.618);
            let span = 2.0 * half + 2.0 * size;
            let start = span * (index as f32 + 0.3) / DRIFTERS as f32;
            let x = (start + seconds * (0.1 + 0.07 * scattered(index, 0.37))) % span;
            Look {
                alpha: 0.8,
                ..still(
                    x - half - size,
                    2.2 + 2.2 * scattered(index, 0.73),
                    size,
                    size * 0.55,
                )
            }
        }
        // Le due nuvole grandi respirano: si allargano e si stringono appena.
        Piece::BigCloud(side) => {
            let breath = 1.0 + 0.012 * wave(seconds, 9.0, side.sign() * 0.2);
            let x = side.sign() * (half + 0.3 - 3.8) + 0.12 * wave(seconds, 23.0, 0.0);
            still(x, HORIZON, 7.6 * breath, 7.6 * 330.0 / 560.0 * breath)
        }
        Piece::Hills => sheet(0.0, HORIZON, 150.0),
        Piece::Sea => sheet(0.0, HORIZON, 300.0),
        Piece::Boat => {
            // Attraversa tutto lo schermo e ricomincia dall'altra parte.
            let span = 2.0 * half + 2.0;
            let x = (span * 0.72 + seconds * 0.22) % span - half - 1.0;
            Look {
                turn: 0.05 * wave(seconds, 3.1, 0.0),
                ..still(
                    x,
                    -0.92 + 0.035 * wave(seconds, 2.3, 0.0),
                    1.0,
                    1.0 * 120.0 / 110.0,
                )
            }
        }
        // Le creste vanno avanti e indietro, e quando tornano si abbassano.
        Piece::Waves => {
            let swell = wave(seconds, 6.0, 0.25);
            Look {
                alpha: 0.8 + 0.2 * swell,
                at: Vec2::new(0.35 * wave(seconds, 6.0, 0.0), -1.0 + 0.04 * swell),
                // Un po' più larghe: andando avanti e indietro non scoprono i lati.
                size: Vec2::new(SCENE_WIDTH * stage.stretch() + 0.8, 130.0 * UNIT),
                turn: 0.0,
            }
        }
        Piece::Glint(index) => {
            let twinkle = wave(
                seconds,
                1.7 + 1.6 * scattered(index, 0.41),
                scattered(index, 0.77),
            );
            let shown = twinkle.max(0.0).powi(3);
            let depth = scattered(index, 0.618);
            let x = 2.0 * scattered(index, 0.271) - 1.0;
            let size = (0.22 + 0.3 * depth) * (0.4 + 0.6 * shown);
            Look {
                turn: 0.4 * twinkle,
                alpha: shown,
                // Più fitti verso il centro, dove il mare è d'argento.
                ..still(
                    x * x.abs().sqrt() * half,
                    HORIZON - 0.12 - 1.1 * depth,
                    size,
                    size,
                )
            }
        }
        Piece::Ground => sheet(0.0, GROUND_TOP, 230.0),
        Piece::Rainbow => still(
            0.0,
            LOGO_Y + 54.0 * logo,
            900.0 * logo,
            RAINBOW_HEIGHT * logo,
        ),
        Piece::LogoCloud(side) => {
            let bob = 5.0 * wave(seconds, 4.4, 0.25 * side.sign());
            let at = Vec2::new(side.sign() * (392.0 + bob), bob - 92.0) * logo;
            still(
                at.x,
                LOGO_Y + at.y,
                190.0 * logo,
                190.0 * 230.0 / 300.0 * logo,
            )
        }
        Piece::Shadow => {
            let dinoshark = walk(seconds, stage).at;
            // Più in alto salta, più l'ombra è piccola e chiara.
            let near = 1.0 - 0.5 * (dinoshark.y - FLOOR);
            Look {
                alpha: 0.45 * near,
                ..still(dinoshark.x, FLOOR + 0.02, 1.7 * near, 0.4 * near)
            }
        }
        Piece::Dinoshark => {
            let size = DINOSHARK_SIZE * 1.3;
            let at = walk(seconds, stage).at;
            still(at.x, at.y, size.x, size.y)
        }
        Piece::Palm(side) => Look {
            turn: side.sign() * -0.02 + 0.008 * wave(seconds, 4.7, 0.3 * side.sign()),
            ..match side {
                Side::Left => still(-half - 0.1, 0.3, PALM_SIZE, PALM_SIZE),
                Side::Right => still(half + 0.1, -1.4, PALM_SIZE, PALM_SIZE),
            }
        },
        Piece::Fern(side) => {
            let width = fern_width(side);
            Look {
                turn: 0.006 * wave(seconds, 3.6, 0.35 * side.sign()),
                ..still(
                    side.sign() * (half + 0.5 - width / 2.0),
                    -5.3,
                    width,
                    width * 260.0 / 330.0,
                )
            }
        }
        // Le lettere stanno su un arco e salgono una dopo l'altra, come un'onda che passa.
        Piece::Letter(_, index) => {
            let x = letter_x(index);
            let bend = 2.0 * x / LOGO_WIDTH;
            let bob = 4.0 * wave(seconds, 2.8, -0.09 * index as f32);
            Look {
                turn: -0.12 * bend + 0.022 * wave(seconds, 3.4, -0.13 * index as f32),
                ..still(
                    x * logo,
                    LOGO_Y + (bob - 46.0 * bend * bend) * logo,
                    LETTER_WIDTHS[index] * logo,
                    LETTER_HEIGHT * logo,
                )
            }
        }
        // START pulsa piano; quando si comincia fa un salto verso chi guarda.
        Piece::Start => {
            let pulse = match title.phase {
                // Mentre si aspettano i disegni saltella: ha sentito, sta arrivando.
                super::Phase::Waiting(since) => 1.05 + 0.1 * (PI * 1.6 * since).sin().abs(),
                super::Phase::Leaving(since) => 1.05 + 0.6 * since,
                _ => 1.0 + 0.055 * wave(seconds, 1.15, 0.0),
            };
            let width = 3.9 * pulse;
            still(0.0, -3.5 + stage.lift, width, width * 142.0 / 442.0)
        }
        Piece::Word => {
            let size = WORD_SIZES[title.difficulty.index()] * WORD_HEIGHT / 122.0;
            still(0.0, WORD_Y + stage.lift, size.x, size.y)
        }
        Piece::Arrow(side) => {
            let at = arrow(side, stage);
            let nudge = 0.05 * wave(seconds, 1.6, 0.0).max(0.0);
            still(at.x + side.sign() * nudge, at.y, ARROW_SIZE, ARROW_SIZE)
        }
        Piece::Veil => Look {
            alpha: title.veil(),
            ..still(0.0, 0.0, 2.0 * half + 1.0, VIEW_HEIGHT + 1.0)
        },
    }
}

/// Il contenitore della scena, figlio della telecamera.
#[derive(Component, Debug)]
pub struct TitleRoot;

#[allow(clippy::cast_precision_loss, reason = "i pezzi sono pochi")]
pub(super) fn spawn_scene(
    mut commands: Commands,
    title: Res<TitleArt>,
    art: Res<Art>,
    camera: Single<Entity, With<Camera2d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let root = commands
        .spawn((
            TitleRoot,
            Transform::from_xyz(0.0, 0.0, TITLE_Z),
            Visibility::Inherited,
            ChildOf(*camera),
        ))
        .id();
    let band = meshes.add(shine::band());
    for (index, piece) in Piece::all().into_iter().enumerate() {
        let z = index as f32 * 0.1;
        if let Some((each, sheet)) = piece.plant(&title) {
            let ground = commands
                .spawn((
                    piece,
                    Transform::from_xyz(0.0, 0.0, z),
                    Visibility::Hidden,
                    ChildOf(root),
                ))
                .id();
            let soil = Soil {
                ground,
                sheet,
                density: PIXELS_PER_UNIT,
                unit: 1.0,
                z: 0.0,
                // Le raffiche arrivano da sinistra, e i due lati non si muovono insieme.
                x: if each.flipped { 400.0 } else { -250.0 },
            };
            plant(&mut commands, &each, &soil, || ());
            continue;
        }
        let image = piece.image(&title, &art);
        let entity = commands
            .spawn((
                piece,
                Sprite {
                    image: image.clone(),
                    color: if piece == Piece::Veil {
                        TITLE_VEIL
                    } else {
                        Color::WHITE
                    },
                    flip_x: piece.flipped(),
                    ..default()
                },
                piece.anchor(),
                Transform::from_xyz(0.0, 0.0, z),
                ChildOf(root),
            ))
            .id();
        if matches!(piece, Piece::Letter(Layer::Body, _) | Piece::Rainbow) {
            commands.spawn((
                shine::Shine(piece),
                Mesh2d(band.clone()),
                MeshMaterial2d(materials.add(shine::material(image))),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(entity),
            ));
        }
    }
}

/// Quando il velo ha coperto tutto, la scena se ne va: resta il velo, che poi scopre il gioco.
pub(super) fn clear_scene(
    mut commands: Commands,
    title: Res<TitleScreen>,
    pieces: Query<(Entity, &Piece)>,
    root: Query<Entity, With<TitleRoot>>,
) {
    if !title.is_up() {
        for root in &root {
            commands.entity(root).despawn();
        }
    } else if matches!(title.phase, Phase::Leaving(_)) && !title.shows_scene() {
        for (entity, piece) in &pieces {
            if *piece != Piece::Veil {
                commands.entity(entity).despawn();
            }
        }
    }
}

pub(super) fn animate(
    time: Res<Time>,
    title: Res<TitleScreen>,
    drawings: Res<TitleArt>,
    art: Res<Art>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut pieces: Query<(&Piece, &mut Sprite, &mut Transform)>,
) {
    let stage = Stage::new(&Screen::new(window.size(), *safe));
    let seconds = time.elapsed_secs();
    for (piece, mut sprite, mut transform) in &mut pieces {
        let look = look(*piece, &title, seconds, stage);
        transform.translation.x = look.at.x;
        transform.translation.y = look.at.y;
        transform.rotation = Quat::from_rotation_z(look.turn);
        sprite.custom_size = Some(look.size);
        // Tornando dal gioco i pezzi aspettano che il velo lo abbia coperto.
        let seen = *piece == Piece::Veil || title.shows_scene();
        sprite.color.set_alpha(if seen { look.alpha } else { 0.0 });
        match piece {
            Piece::Dinoshark => {
                let walk = walk(seconds, stage);
                sprite.image = art.frame(walk.frame);
                sprite.flip_x = !walk.right;
            }
            Piece::Word => {
                let word = drawings.words.get(title.difficulty.index());
                sprite.image = word.cloned().unwrap_or_default();
            }
            _ => {}
        }
    }
}

/// Palme e felci non hanno uno sprite solo: qui va al suo posto la pianta, i pezzi si muovono da sé.
pub(super) fn settle_plants(
    time: Res<Time>,
    title: Res<TitleScreen>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut plants: Query<(&Piece, &mut Visibility, &mut Transform), Without<Sprite>>,
) {
    let stage = Stage::new(&Screen::new(window.size(), *safe));
    let seconds = time.elapsed_secs();
    for (piece, mut visibility, mut transform) in &mut plants {
        let look = look(*piece, &title, seconds, stage);
        transform.translation.x = look.at.x;
        transform.translation.y = look.at.y;
        transform.rotation = Quat::from_rotation_z(look.turn);
        *visibility = if title.shows_scene() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests;
