//! La mappa dei mondi (ADR 0020): sette isole su un sentiero, una per colore dell'arcobaleno e
//! l'ultima arcobaleno. Le isole dei mondi finiti hanno una stellina e il dinoshark sta sull'isola
//! scelta. Si apre e si chiude con il pulsante in alto a sinistra, il tasto M o Start del gamepad;
//! si va in un mondo toccando la sua isola, oppure con destra, sinistra e il salto. Mentre è aperta
//! la giornata è ferma e i comandi touch sono spenti. In basso ci sono i conti dall'inizio del gioco,
//! i cibi e gli animaletti (ADR 0055).

use bevy::ecs::system::SystemParam;
use bevy::input::touch::Touch;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use dinoshark_controls::Action;
use dinoshark_core::{Horizontal, Intent, Progress, RAINBOW_WORLD, Rainbow, Tally};

use crate::anim::Frame;
use crate::art::Art;
use crate::day::{Journey, Paused, PlayerIntent, Totals, WorldChosen};
use crate::input::read_player_intent;
use crate::keys::pressed;
use crate::numbers::{ICON_RATIO, Number, TotalsLine, WriteNumbers};
use crate::palette::VEIL;
use crate::quit::{Question, asking};
use crate::title::{TitleScreen, up};
use crate::touch::{IDLE_ALPHA, MAP_BUTTON_SIZE, SafeArea, Screen, TouchControls};
use crate::view::{DINOSHARK_SIZE, spawn_camera};

/// I mondi sulla mappa: i sei colorati e quello arcobaleno.
pub const WORLDS: u32 = RAINBOW_WORLD + 1;
/// L'isola scelta è un po' più grande delle altre.
pub const SELECTED_SCALE: f32 = 1.2;
/// Quanto spazio c'è ai due lati del sentiero, in isole: a sinistra della prima ci sta il dinoshark.
const MARGIN: f32 = 0.1;
/// Passi del sentiero tra un'isola e la successiva.
pub const DOTS_BETWEEN: u32 = 3;
/// Davanti a tutto, anche ai comandi touch.
const MAP_Z: f32 = 600.0;
const TOGGLE_BUTTONS: [GamepadButton; 2] = [GamepadButton::Start, GamepadButton::Select];

/// La mappa: se è aperta e su quale isola sta il dinoshark.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
pub struct WorldMap {
    pub open: bool,
    pub selected: u32,
    /// L'intenzione del fotogramma prima: si cambia isola quando un tasto si preme, non mentre
    /// resta premuto.
    last: Intent,
}

/// Che cosa è stato premuto in questo fotogramma, per la mappa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Presses {
    /// Il tasto o il pulsante del gamepad che apre e chiude la mappa.
    pub toggle: bool,
    /// Il tasto che la chiude soltanto.
    pub close: bool,
    /// Dove si è cliccato o toccato, in punti dello schermo.
    pub taps: Vec<Vec2>,
}

impl WorldMap {
    /// Apre la mappa con il dinoshark sull'isola del mondo `world`.
    pub fn open_on(&mut self, world: u32, intent: Intent) {
        *self = Self {
            open: true,
            selected: world.min(RAINBOW_WORLD),
            last: intent,
        };
    }

    /// Destra e sinistra spostano il dinoshark di un'isola a ogni pressione; il salto sceglie
    /// l'isola dove si trova.
    pub fn steer(&mut self, intent: Intent) -> Option<u32> {
        let last = std::mem::replace(&mut self.last, intent);
        let pressed = |side: Horizontal| intent.horizontal == side && last.horizontal != side;
        if pressed(Horizontal::Left) {
            self.selected = self.selected.saturating_sub(1);
        }
        if pressed(Horizontal::Right) {
            self.selected = (self.selected + 1).min(RAINBOW_WORLD);
        }
        (intent.jump && !last.jump).then_some(self.selected)
    }

    /// Un fotogramma di mappa: apre, chiude o sceglie un mondo, che restituisce. `here` è il
    /// mondo in corso, dove la mappa si apre.
    pub fn update(
        &mut self,
        presses: &Presses,
        screen: &Screen,
        here: u32,
        intent: Intent,
    ) -> Option<u32> {
        let toggle = presses.toggle || presses.taps.iter().any(|tap| screen.on_map_button(*tap));
        if !self.open {
            if toggle {
                self.open_on(here, intent);
            }
            return None;
        }
        if toggle || presses.close {
            self.open = false;
            return None;
        }
        let chosen = presses
            .taps
            .iter()
            .find_map(|tap| island_at(screen, *tap))
            .or_else(|| self.steer(intent));
        self.open = chosen.is_none();
        chosen
    }
}

/// Il lato di un'isola, in punti: le sette isole stanno nella larghezza sicura, e non sono mai più
/// alte di tre decimi dello schermo.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "i mondi sono sette")]
pub fn island_size(screen: &Screen) -> f32 {
    (step(screen) * 0.98).min(screen.size.y * 0.3)
}

/// Dove sta l'isola del mondo `world`, in punti: da sinistra a destra, su un sentiero che sale e
/// scende.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "i mondi sono sette")]
pub fn island(screen: &Screen, world: u32) -> Vec2 {
    let middle = (screen.safe.top + screen.size.y - screen.safe.bottom) / 2.0;
    // Un po' sotto la metà: sopra c'è il pulsante della mappa.
    let rise = if world.is_multiple_of(2) { -0.25 } else { 0.45 };
    Vec2::new(
        screen.safe.left + step(screen) * (world as f32 + 0.5 + MARGIN / 2.0),
        middle + rise * island_size(screen),
    )
}

/// Il mondo dell'isola sotto il punto, se ce n'è una.
#[must_use]
pub fn island_at(screen: &Screen, point: Vec2) -> Option<u32> {
    (0..WORLDS).find(|world| point.distance(island(screen, *world)) <= island_size(screen) / 2.0)
}

/// Dove sta il passo `dot` del sentiero, in punti: [`DOTS_BETWEEN`] passi tra un'isola e l'altra, nello
/// spazio libero tra la terra delle due.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "i passi tra due isole sono pochi"
)]
pub fn dot(screen: &Screen, dot: u32) -> Vec2 {
    let from = dot / DOTS_BETWEEN;
    let along = 0.4 + 0.2 * (dot % DOTS_BETWEEN) as f32 / (DOTS_BETWEEN - 1) as f32;
    island(screen, from).lerp(island(screen, from + 1), along)
        + Vec2::new(0.0, island_size(screen) * 0.25)
}

/// I passi del sentiero, tra la prima isola e l'ultima.
pub const DOTS: u32 = (WORLDS - 1) * DOTS_BETWEEN;

/// Quanto un'isola dista dalla successiva, in orizzontale.
#[allow(clippy::cast_precision_loss, reason = "i mondi sono sette")]
fn step(screen: &Screen) -> f32 {
    safe_width(screen) / (WORLDS as f32 + MARGIN)
}

fn safe_width(screen: &Screen) -> f32 {
    screen.size.x - screen.safe.left - screen.safe.right
}

/// La stellina sull'isola di un mondo: c'è se il mondo è finito. Il mondo arcobaleno la ha quando
/// tutte le placche sono accese.
#[must_use]
pub fn has_star(progress: Progress, world: u32) -> bool {
    Progress::color_of(world).map_or_else(
        || Rainbow::ALL.into_iter().all(|color| progress.is_lit(color)),
        |color| progress.is_lit(color),
    )
}

/// La riga dei conti dall'inizio del gioco: in basso al centro, piccola.
#[must_use]
pub fn totals_line(screen: &Screen, totals: &Tally) -> TotalsLine {
    let height = (screen.size.y * 0.11).clamp(30.0, 72.0);
    let center = Vec2::new(
        screen.safe.left + safe_width(screen) / 2.0,
        screen.size.y - screen.safe.bottom - TOTALS_MARGIN - height / 2.0,
    );
    TotalsLine::new(center, Vec2::new(safe_width(screen) * 0.9, height), totals)
}

/// Quanto la riga dei conti sta sopra il bordo sicuro, in punti.
const TOTALS_MARGIN: f32 = 10.0;

/// Un pezzo della riga dei conti sulla mappa.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapTotal {
    Basket,
    Foods,
    Heart,
    Critters,
}

/// Un pezzo della mappa disegnata.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapPart {
    /// Il pulsante che apre e chiude la mappa: si vede sempre.
    Button,
    Veil,
    Island(u32),
    Star(u32),
    Dot(u32),
    Dinoshark,
}

impl MapPart {
    /// Larghezza e altezza del disegno, per un'altezza di uno: solo il dinoshark non è quadrato.
    fn shape(self) -> Vec2 {
        match self {
            Self::Dinoshark => DINOSHARK_SIZE / DINOSHARK_SIZE.y,
            _ => Vec2::ONE,
        }
    }
}

/// Il contenitore della mappa, figlio della telecamera.
#[derive(Component, Debug)]
pub struct MapRoot;

/// Come appare un pezzo della mappa: centro e altezza in punti dello schermo, e se si vede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub center: Vec2,
    pub size: f32,
    pub shown: bool,
}

/// Come appare un pezzo della mappa.
#[must_use]
pub fn look(part: MapPart, map: &WorldMap, progress: Progress, screen: &Screen) -> Look {
    let size = island_size(screen);
    let shown = |center: Vec2, size: f32| Look {
        center,
        size,
        shown: true,
    };
    match part {
        MapPart::Button => shown(screen.map_button(), MAP_BUTTON_SIZE),
        // Grande abbastanza da coprire anche gli schermi più larghi.
        MapPart::Veil => shown(screen.size / 2.0, screen.size.max_element() * 2.0),
        MapPart::Island(world) if world == map.selected => {
            shown(island(screen, world), size * SELECTED_SCALE)
        }
        MapPart::Island(world) => shown(island(screen, world), size),
        // Accanto alla casetta: più in alto, su un telefono, coprirebbe il pulsante della mappa.
        MapPart::Star(world) => Look {
            shown: has_star(progress, world),
            ..shown(
                island(screen, world) - Vec2::new(0.34, 0.25) * size,
                size * 0.3,
            )
        },
        MapPart::Dot(index) => shown(dot(screen, index), size * 0.08),
        // Sul prato, accanto alla porta: la casetta si vede tutta.
        MapPart::Dinoshark => shown(
            island(screen, map.selected) + Vec2::new(-0.3, 0.1) * size,
            size * 0.34,
        ),
    }
}

/// Gli input che la mappa ascolta.
#[derive(SystemParam)]
pub struct MapInput<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    gamepads: Query<'w, 's, &'static Gamepad>,
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    safe: Res<'w, SafeArea>,
}

impl MapInput<'_, '_> {
    /// Si è toccato o cliccato qualcosa che non è il pulsante della mappa né quello del suono.
    pub(crate) fn tapped_scene(&self) -> bool {
        let screen = self.screen();
        let taps = self.presses().taps;
        taps.iter()
            .any(|tap| !screen.on_map_button(*tap) && !screen.on_sound_button(*tap))
    }

    pub(crate) fn screen(&self) -> Screen {
        Screen::new(self.window.size(), *self.safe)
    }

    pub(crate) fn presses(&self) -> Presses {
        let click = self
            .window
            .cursor_position()
            .filter(|_| self.mouse.just_pressed(MouseButton::Left));
        Presses {
            toggle: pressed(&self.keys, Action::OpenMap)
                || self
                    .gamepads
                    .iter()
                    .any(|gamepad| gamepad.any_just_pressed(TOGGLE_BUTTONS)),
            close: pressed(&self.keys, Action::CloseMap),
            taps: self
                .touches
                .iter_just_pressed()
                .map(Touch::position)
                .chain(click)
                .collect(),
        }
    }
}

/// Apre, chiude e usa la mappa dei mondi.
pub struct WorldMapPlugin;

impl Plugin for WorldMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldMap>()
            .init_resource::<Totals>()
            .init_resource::<TitleScreen>()
            .init_resource::<Question>()
            .add_systems(Startup, spawn_map.after(spawn_camera))
            .add_systems(
                PreUpdate,
                (use_map.run_if(not(up)).run_if(not(asking)), hold_world)
                    .chain()
                    .after(read_player_intent)
                    .run_if(resource_exists::<Touches>),
            )
            .add_systems(Update, (draw_map, draw_totals.in_set(WriteNumbers)));
    }
}

fn spawn_map(mut commands: Commands, art: Res<Art>, camera: Single<Entity, With<Camera2d>>) {
    commands.spawn((
        MapPart::Button,
        Sprite {
            image: art.map_button.clone(),
            color: Color::WHITE.with_alpha(IDLE_ALPHA),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, MAP_Z + 1.0),
        ChildOf(*camera),
    ));
    let root = commands
        .spawn((
            MapRoot,
            Transform::from_xyz(0.0, 0.0, MAP_Z),
            Visibility::Hidden,
            ChildOf(*camera),
        ))
        .id();
    let mut part = |part: MapPart, sprite: Sprite, z: f32| {
        commands.spawn((
            part,
            sprite,
            Transform::from_xyz(0.0, 0.0, z),
            ChildOf(root),
        ));
    };
    part(MapPart::Veil, Sprite::from_color(VEIL, Vec2::ONE), 0.0);
    for index in 0..DOTS {
        part(
            MapPart::Dot(index),
            Sprite::from_image(art.map_dot.clone()),
            0.1,
        );
    }
    for world in 0..WORLDS {
        part(
            MapPart::Island(world),
            Sprite::from_image(art.island(world)),
            0.2,
        );
        part(
            MapPart::Star(world),
            Sprite::from_image(art.star.clone()),
            0.3,
        );
    }
    part(
        MapPart::Dinoshark,
        Sprite::from_image(art.frame(Frame::Stand)),
        0.4,
    );
    for (total, image) in [
        (MapTotal::Basket, art.basket.clone()),
        (MapTotal::Heart, art.heart.clone()),
    ] {
        commands.spawn((
            total,
            Sprite::from_image(image),
            Transform::from_xyz(0.0, 0.0, 0.2),
            ChildOf(root),
        ));
    }
    for total in [MapTotal::Foods, MapTotal::Critters] {
        commands.spawn((
            total,
            Number {
                value: 0,
                height: 0.0,
            },
            Transform::from_xyz(0.0, 0.0, 0.2),
            ChildOf(root),
        ));
    }
}

pub(crate) fn use_map(
    input: MapInput,
    intent: Res<PlayerIntent>,
    journey: Res<Journey>,
    mut map: ResMut<WorldMap>,
    mut chosen: MessageWriter<WorldChosen>,
) {
    let mut next = *map;
    if let Some(world) = next.update(
        &input.presses(),
        &input.screen(),
        journey.0.world(),
        intent.0,
    ) {
        chosen.write(WorldChosen(world));
    }
    map.set_if_neq(next);
}

/// Con la mappa aperta, nella schermata iniziale, o mentre si chiede se uscire, la giornata si ferma e i comandi touch si
/// spengono.
pub(crate) fn hold_world(
    map: Res<WorldMap>,
    title: Res<TitleScreen>,
    question: Res<Question>,
    mut paused: ResMut<Paused>,
    mut controls: ResMut<TouchControls>,
) {
    let held = map.open || title.is_up() || question.0;
    paused.set_if_neq(Paused(held));
    if held && !controls.held_off {
        controls.held_off = true;
    }
}

fn draw_map(
    map: Res<WorldMap>,
    title: Res<TitleScreen>,
    journey: Res<Journey>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut root: Single<&mut Visibility, (With<MapRoot>, Without<MapPart>)>,
    mut parts: Query<(&MapPart, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let screen = Screen::new(window.size(), *safe);
    root.set_if_neq(if map.open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    for (part, mut sprite, mut transform, mut visibility) in &mut parts {
        // A mappa chiusa si vede solo il pulsante: il resto non serve aggiornarlo.
        if !map.open && *part != MapPart::Button {
            continue;
        }
        let mut look = look(*part, &map, journey.0, &screen);
        // Il pulsante compare con il gioco, non sopra il titolo.
        look.shown &= !title.shows_scene();
        let at = screen.to_view(look.center);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        sprite.custom_size = Some(part.shape() * look.size * screen.tiles_per_point());
        visibility.set_if_neq(if look.shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn draw_totals(
    map: Res<WorldMap>,
    totals: Res<Totals>,
    window: Single<&Window, With<PrimaryWindow>>,
    safe: Res<SafeArea>,
    mut parts: Query<(
        &MapTotal,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&mut Number>,
    )>,
) {
    if !map.open {
        return;
    }
    let screen = Screen::new(window.size(), *safe);
    let line = totals_line(&screen, &totals.0);
    let tiles = screen.tiles_per_point();
    for (total, mut transform, sprite, number) in &mut parts {
        let (at, value) = match total {
            MapTotal::Basket => (line.basket, 0),
            MapTotal::Foods => (line.foods, totals.0.all_foods()),
            MapTotal::Heart => (line.heart, 0),
            MapTotal::Critters => (line.critters, totals.0.all_critters()),
        };
        let at = screen.to_view(at);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        if let Some(mut sprite) = sprite {
            sprite.custom_size = Some(Vec2::new(ICON_RATIO, 1.0) * line.icon * tiles);
        }
        if let Some(mut number) = number {
            number.set_if_neq(Number {
                value,
                height: line.number * tiles,
            });
        }
    }
}

#[cfg(test)]
mod tests;
