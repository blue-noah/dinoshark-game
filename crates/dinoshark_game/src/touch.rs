//! I comandi sullo schermo di iPhone e iPad, come nei platform per telefono (ADR 0016): a sinistra
//! una levetta che compare sotto il pollice, a destra il pulsante del salto.
//!
//! Ogni dito resta legato alla metà dello schermo dove si è appoggiato finché non si alza: il
//! pollice della levetta che scivola a destra non fa saltare. Le misure sono in punti dello
//! schermo, così i comandi hanno la stessa grandezza sotto il dito su ogni telefono.

use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Horizontal, Intent};

use crate::art::Art;
use crate::day::Day;
use crate::input::read_player_intent;
use crate::recap::on_stage;
use crate::view::{VIEW_HEIGHT, spawn_camera};

/// Quanto si allontana al massimo il pomello dal centro della levetta. Oltre, la levetta segue il
/// pollice: tornare indietro cambia subito direzione.
pub const REACH: f32 = 50.0;
/// Sotto questo spostamento dal centro la levetta conta come ferma.
pub const DEAD_ZONE: f32 = 12.0;
/// Diametri della base della levetta, del pomello e del pulsante del salto.
pub const STICK_SIZE: f32 = 136.0;
pub const KNOB_SIZE: f32 = 64.0;
pub const JUMP_SIZE: f32 = 104.0;
/// Diametro del pulsante della mappa dei mondi.
pub const MAP_BUTTON_SIZE: f32 = 80.0;
/// Diametro dell'iconcina del suono: più piccola, perché non inviti a toccarla.
pub const SOUND_BUTTON_SIZE: f32 = 42.0;
/// Intorno all'iconcina del suono si tocca più largo di quanto si vede.
const SOUND_REACH: f32 = 34.0;
/// Distanza dei comandi a riposo dai bordi sicuri dello schermo.
pub const EDGE: f32 = 28.0;
/// Il pulsante del salto premuto si abbassa un po'.
pub const PRESSED_SCALE: f32 = 0.9;
/// Quanto si vede un comando a riposo, e uno sotto il dito.
pub const IDLE_ALPHA: f32 = 0.4;
pub const ACTIVE_ALPHA: f32 = 0.85;
/// Davanti a tutto, rispetto alla telecamera.
const CONTROLS_Z: f32 = 500.0;

/// I margini dello schermo coperti da notch, angoli arrotondati e barra della Home, in punti.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct SafeArea {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Lo schermo su cui si tocca: grandezza in punti, origine in alto a sinistra, y verso il basso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub size: Vec2,
    pub safe: SafeArea,
}

impl Screen {
    /// Lo schermo di una finestra grande `size` punti: i comandi stanno anche dentro la cornice.
    #[must_use]
    pub fn new(size: Vec2, safe: SafeArea) -> Self {
        let frame = crate::frame::margin(size);
        Self {
            size,
            safe: SafeArea {
                left: safe.left.max(frame),
                right: safe.right.max(frame),
                top: safe.top.max(frame),
                bottom: safe.bottom.max(frame),
            },
        }
    }

    /// Dove aspetta la levetta quando nessun pollice la tiene: in basso a sinistra.
    #[must_use]
    pub fn stick_rest(&self) -> Vec2 {
        Vec2::new(
            self.safe.left + EDGE + STICK_SIZE / 2.0,
            self.size.y - self.safe.bottom - EDGE - STICK_SIZE / 2.0,
        )
    }

    /// Dove sta il pulsante del salto: in basso a destra, sotto il pollice destro.
    #[must_use]
    pub fn jump_button(&self) -> Vec2 {
        Vec2::new(
            self.size.x - self.safe.right - EDGE - JUMP_SIZE / 2.0,
            self.size.y - self.safe.bottom - EDGE - JUMP_SIZE / 2.0,
        )
    }

    /// Dove sta il pulsante della mappa dei mondi: in alto a sinistra, lontano dai pollici.
    #[must_use]
    pub fn map_button(&self) -> Vec2 {
        Vec2::splat(EDGE + MAP_BUTTON_SIZE / 2.0) + Vec2::new(self.safe.left, self.safe.top)
    }

    /// Il punto cade sul pulsante della mappa.
    #[must_use]
    pub fn on_map_button(&self, point: Vec2) -> bool {
        point.distance(self.map_button()) <= MAP_BUTTON_SIZE / 2.0
    }

    /// Dove sta l'iconcina del suono: in alto a destra, lontano dai pollici.
    #[must_use]
    pub fn sound_button(&self) -> Vec2 {
        let inset = EDGE + SOUND_BUTTON_SIZE / 2.0;
        Vec2::new(self.size.x - self.safe.right - inset, self.safe.top + inset)
    }

    /// Il punto cade sull'iconcina del suono.
    #[must_use]
    pub fn on_sound_button(&self, point: Vec2) -> bool {
        point.distance(self.sound_button()) <= SOUND_REACH
    }

    /// Da punti dello schermo a caselle, rispetto al centro della telecamera.
    #[must_use]
    pub fn to_view(&self, point: Vec2) -> Vec2 {
        Vec2::new(point.x - self.size.x / 2.0, self.size.y / 2.0 - point.y) * self.tiles_per_point()
    }

    /// Quante caselle copre un punto dello schermo.
    #[must_use]
    pub fn tiles_per_point(&self) -> f32 {
        VIEW_HEIGHT / self.size.y
    }

    fn on_left(&self, point: Vec2) -> bool {
        point.x < self.size.x / 2.0
    }

    /// Il centro della levetta, spostato quanto basta perché il pomello resti nello schermo sicuro.
    fn keep_inside(&self, center: Vec2) -> Vec2 {
        Vec2::new(
            center.x.max(self.safe.left + REACH),
            center
                .y
                .max(self.safe.top + REACH)
                .min(self.size.y - self.safe.bottom - REACH),
        )
    }
}

/// Un dito sullo schermo: dove si è appoggiato e dove si trova ora, in punti.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finger {
    pub id: u64,
    pub start: Vec2,
    pub now: Vec2,
}

/// La levetta tenuta da un pollice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stick {
    pub finger: u64,
    pub center: Vec2,
    pub thumb: Vec2,
}

impl Stick {
    /// Dove si disegna il pomello: sotto il pollice, ma mai fuori dalla base.
    #[must_use]
    pub fn knob(&self) -> Vec2 {
        self.center + (self.thumb - self.center).clamp_length_max(REACH)
    }

    /// La direzione indicata dal pollice; solo quella orizzontale conta.
    #[must_use]
    pub fn horizontal(&self) -> Horizontal {
        let offset = self.thumb.x - self.center.x;
        if offset <= -DEAD_ZONE {
            Horizontal::Left
        } else if offset >= DEAD_ZONE {
            Horizontal::Right
        } else {
            Horizontal::Still
        }
    }
}

/// Lo stato dei comandi touch, aggiornato a ogni fotogramma.
#[derive(Resource, Default, Debug, Clone, PartialEq)]
pub struct TouchControls {
    pub stick: Option<Stick>,
    pub jump: bool,
    /// I comandi si vedono: dopo un tocco, finché non si usa la tastiera o un gamepad.
    pub shown: bool,
    /// I comandi sono spenti: mentre la mappa è aperta, e dopo finché tutte le dita non si alzano,
    /// così il tocco che sceglie un mondo non fa camminare né saltare il dinoshark.
    pub held_off: bool,
}

impl TouchControls {
    /// Segue le dita sullo schermo. La levetta resta al pollice che la tiene; se è libera la prende
    /// il primo dito appoggiato a sinistra, con il centro dove si è appoggiato. Ogni dito appoggiato
    /// a destra tiene premuto il salto, così il salto è alto finché non si alza. Le dita appoggiate
    /// sul pulsante della mappa o sull'iconcina del suono non contano.
    pub fn follow(&mut self, fingers: &[Finger], screen: &Screen) {
        if self.held_off {
            self.stick = None;
            self.jump = false;
            self.held_off = !fingers.is_empty();
            return;
        }
        let fingers: Vec<Finger> = fingers
            .iter()
            .filter(|finger| {
                !screen.on_map_button(finger.start) && !screen.on_sound_button(finger.start)
            })
            .copied()
            .collect();
        let held = self.stick.and_then(|stick| {
            fingers
                .iter()
                .find(|finger| finger.id == stick.finger)
                .map(|finger| (stick.center, finger))
        });
        let taken = held.or_else(|| {
            fingers
                .iter()
                .find(|finger| screen.on_left(finger.start))
                .map(|finger| (finger.start, finger))
        });
        self.stick = taken.map(|(center, finger)| {
            let pulled = finger.now - (finger.now - center).clamp_length_max(REACH);
            Stick {
                finger: finger.id,
                center: screen.keep_inside(pulled),
                thumb: finger.now,
            }
        });
        self.jump = fingers.iter().any(|finger| !screen.on_left(finger.start));
    }

    /// L'intenzione espressa dalle dita.
    #[must_use]
    pub fn intent(&self) -> Intent {
        Intent::new(
            self.stick
                .map_or(Horizontal::Still, |stick| stick.horizontal()),
            self.jump,
        )
    }
}

/// I comandi compaiono quando si tocca lo schermo e spariscono quando si preme un tasto o un
/// pulsante del gamepad.
#[must_use]
pub fn shown(was: bool, touched: bool, pressed_elsewhere: bool) -> bool {
    touched || (was && !pressed_elsewhere)
}

/// Un pezzo dei comandi disegnati.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Stick,
    Knob,
    Jump,
}

/// Come appare un pezzo: centro e diametro in punti dello schermo, e quanto si vede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub center: Vec2,
    pub size: f32,
    pub alpha: f32,
}

/// Come appare un pezzo dei comandi: la levetta a riposo aspetta in basso a sinistra e si sposta
/// sotto il pollice che la tiene; il salto si accende e si abbassa quando è premuto.
#[must_use]
pub fn look(part: Part, controls: &TouchControls, screen: &Screen) -> Look {
    let alpha = |active: bool| if active { ACTIVE_ALPHA } else { IDLE_ALPHA };
    let stick = controls.stick;
    match part {
        Part::Stick => Look {
            center: stick.map_or_else(|| screen.stick_rest(), |stick| stick.center),
            size: STICK_SIZE,
            alpha: alpha(stick.is_some()),
        },
        Part::Knob => Look {
            center: stick.map_or_else(|| screen.stick_rest(), |stick| stick.knob()),
            size: KNOB_SIZE,
            alpha: alpha(stick.is_some()),
        },
        Part::Jump => Look {
            center: screen.jump_button(),
            size: if controls.jump {
                JUMP_SIZE * PRESSED_SCALE
            } else {
                JUMP_SIZE
            },
            alpha: alpha(controls.jump),
        },
    }
}

/// Un margine sicuro scritto dal CSS, come `47px`; zero se manca o non si capisce.
#[must_use]
pub fn css_points(value: &str) -> f32 {
    value
        .trim()
        .trim_end_matches("px")
        .trim()
        .parse()
        .unwrap_or(0.0)
}

/// Il contenitore dei comandi, figlio della telecamera.
#[derive(Component, Debug)]
pub struct TouchRoot;

/// Legge le dita prima dell'intenzione del giocatore e disegna i comandi.
pub struct TouchControlsPlugin;

impl Plugin for TouchControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchControls>()
            .init_resource::<SafeArea>()
            .add_systems(Startup, spawn_controls.after(spawn_camera))
            .add_systems(
                PreUpdate,
                read_fingers
                    .run_if(resource_exists::<Touches>)
                    .after(InputSystems)
                    .before(read_player_intent),
            )
            .add_systems(Update, draw_controls);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Startup, web::read_safe_area).add_systems(
            PreUpdate,
            web::read_safe_area
                .run_if(on_message::<bevy::window::WindowResized>)
                .before(read_fingers),
        );
    }
}

fn spawn_controls(mut commands: Commands, art: Res<Art>, camera: Single<Entity, With<Camera2d>>) {
    let root = commands
        .spawn((
            TouchRoot,
            Transform::from_xyz(0.0, 0.0, CONTROLS_Z),
            Visibility::Hidden,
            ChildOf(*camera),
        ))
        .id();
    for (part, image, z) in [
        (Part::Stick, art.touch_stick.clone(), 0.0),
        (Part::Knob, art.touch_knob.clone(), 0.1),
        (Part::Jump, art.touch_jump.clone(), 0.0),
    ] {
        commands.spawn((
            part,
            Sprite { image, ..default() },
            Transform::from_xyz(0.0, 0.0, z),
            ChildOf(root),
        ));
    }
}

fn read_fingers(
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut controls: ResMut<TouchControls>,
) {
    let screen = Screen::new(window.size(), *safe);
    let fingers: Vec<Finger> = touches
        .iter()
        .map(|touch| Finger {
            id: touch.id(),
            start: touch.start_position(),
            now: touch.position(),
        })
        .collect();
    let pressed_elsewhere = keys.get_just_pressed().next().is_some()
        || gamepads
            .iter()
            .any(|gamepad| gamepad.digital().get_just_pressed().next().is_some());
    let mut next = controls.clone();
    next.follow(&fingers, &screen);
    next.shown = shown(
        controls.shown,
        touches.any_just_pressed(),
        pressed_elsewhere,
    );
    controls.set_if_neq(next);
}

fn draw_controls(
    controls: Res<TouchControls>,
    day: Option<Res<Day>>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut root: Single<&mut Visibility, With<TouchRoot>>,
    mut parts: Query<(&Part, &mut Sprite, &mut Transform)>,
) {
    // Durante il riepilogo della sera basta toccare dovunque.
    let recap = day.is_some_and(|day| on_stage(&day));
    **root = if controls.shown && !controls.held_off && !recap {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let screen = Screen::new(window.size(), *safe);
    for (part, mut sprite, mut transform) in &mut parts {
        let look = look(*part, &controls, &screen);
        let at = screen.to_view(look.center);
        sprite.custom_size = Some(Vec2::splat(look.size * screen.tiles_per_point()));
        sprite.color = Color::WHITE.with_alpha(look.alpha);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
    }
}

/// Sul web i margini sicuri arrivano dal CSS di `index.html`, che li espone come variabili.
#[cfg(target_arch = "wasm32")]
mod web {
    use bevy::prelude::*;

    use super::{SafeArea, css_points};

    pub(super) fn read_safe_area(mut safe: ResMut<SafeArea>) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(root) = window
            .document()
            .and_then(|document| document.document_element())
        else {
            return;
        };
        let Ok(Some(style)) = window.get_computed_style(&root) else {
            return;
        };
        let read = |name: &str| css_points(&style.get_property_value(name).unwrap_or_default());
        safe.set_if_neq(SafeArea {
            left: read("--safe-left"),
            right: read("--safe-right"),
            top: read("--safe-top"),
            bottom: read("--safe-bottom"),
        });
    }
}

#[cfg(test)]
mod tests;
