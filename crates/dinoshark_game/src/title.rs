//! La schermata iniziale (ADR 0062): il titolo, START e, piccola, la difficoltà scritta per l'adulto,
//! in inglese perché il gioco è per tutto il mondo.
//! Si comincia con il salto o toccando dovunque; destra, sinistra o le due frecce cambiano la
//! difficoltà, che parte sempre dalla più facile. Finché c'è, la giornata sotto è ferma. Esc la fa
//! tornare (ADR 0092).

use bevy::prelude::*;
use dinoshark_controls::Action;
use dinoshark_core::{Difficulty, Horizontal, Intent};

use crate::art::load_art;
use crate::day::{Challenge, PlayerIntent};
use crate::input::read_player_intent;
use crate::keys::pressed;
use crate::map::{MapInput, Presses, WorldMap, hold_world, use_map};
use crate::quit::{Question, asking};
use crate::ready::DrawingsReady;
use crate::sound::{Chime, Cue};
use crate::touch::Screen;
use crate::view::spawn_camera;

pub mod art;
pub mod scene;
pub mod shine;

use art::TitleArt;

/// Quanto ci mette il velo a scoprire la schermata, e poi a coprirla e a scoprire il gioco.
pub const VEIL_SECONDS: f32 = 0.45;

/// A che punto è la schermata iniziale.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Phase {
    /// Non c'è: si gioca. È così anche nei test e negli esempi.
    #[default]
    Gone,
    /// Si è chiesto di tornarci, e il velo sta coprendo il gioco; da quanti secondi.
    Returning(f32),
    /// Aspetta i suoi disegni, dietro al velo.
    Loading,
    /// Si vede; da quanti secondi.
    Open(f32),
    /// Si è scelto di cominciare, ma mancano ancora dei disegni della giornata; da quanti secondi.
    Waiting(f32),
    /// Si comincia; da quanti secondi.
    Leaving(f32),
}

/// La schermata iniziale: a che punto è e che cosa si è scelto.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct TitleScreen {
    pub phase: Phase,
    pub difficulty: Difficulty,
    /// L'intenzione del fotogramma prima: un tasto conta quando si preme, non mentre resta giù.
    last: Intent,
}

impl TitleScreen {
    /// La schermata all'avvio del gioco vero.
    #[must_use]
    pub fn opening() -> Self {
        Self {
            phase: Phase::Loading,
            ..Self::default()
        }
    }

    /// C'è ancora: il gioco sotto aspetta.
    #[must_use]
    pub fn is_up(&self) -> bool {
        self.phase != Phase::Gone
    }

    /// La musica del titolo suona finché non si comincia.
    #[must_use]
    pub fn has_music(&self) -> bool {
        matches!(
            self.phase,
            Phase::Returning(_) | Phase::Loading | Phase::Open(_) | Phase::Waiting(_)
        )
    }

    /// Quanto è coperto lo schermo dal velo, da 0 a 1.
    #[must_use]
    pub fn veil(&self) -> f32 {
        match self.phase {
            Phase::Gone | Phase::Waiting(_) => 0.0,
            Phase::Returning(since) => (since / VEIL_SECONDS).min(1.0),
            Phase::Loading => 1.0,
            Phase::Open(since) => (1.0 - since / VEIL_SECONDS).max(0.0),
            Phase::Leaving(since) => (1.0 - (since / VEIL_SECONDS - 1.0).abs()).max(0.0),
        }
    }

    /// Il titolo si vede. Prima e dopo c'è solo il velo, sopra il gioco.
    #[must_use]
    pub fn shows_scene(&self) -> bool {
        match self.phase {
            Phase::Gone | Phase::Returning(_) => false,
            Phase::Loading | Phase::Open(_) | Phase::Waiting(_) => true,
            Phase::Leaving(since) => since < VEIL_SECONDS,
        }
    }

    /// Passano `seconds` secondi; `ready` dice se sono arrivati i disegni che si aspettano: quelli del
    /// titolo per scoprirlo, quelli della giornata per cominciare.
    pub fn advance(&mut self, seconds: f32, ready: bool) {
        self.phase = match self.phase {
            Phase::Returning(since) if since + seconds < VEIL_SECONDS => {
                Phase::Returning(since + seconds)
            }
            Phase::Returning(_) => Phase::Loading,
            Phase::Loading if ready => Phase::Open(0.0),
            Phase::Open(since) => Phase::Open(since + seconds),
            Phase::Waiting(_) if ready => Phase::Leaving(0.0),
            Phase::Waiting(since) => Phase::Waiting(since + seconds),
            Phase::Leaving(since) if since + seconds < 2.0 * VEIL_SECONDS => {
                Phase::Leaving(since + seconds)
            }
            Phase::Leaving(_) => Phase::Gone,
            phase => phase,
        };
    }

    /// Un fotogramma di comandi. Restituisce `true` quando si comincia.
    pub fn steer(&mut self, presses: &Presses, screen: &Screen, intent: Intent) -> bool {
        let last = std::mem::replace(&mut self.last, intent);
        if !matches!(self.phase, Phase::Open(_)) {
            return false;
        }
        let newly = |side: Horizontal| intent.horizontal == side && last.horizontal != side;
        if newly(Horizontal::Left) {
            self.difficulty = self.difficulty.previous();
        }
        if newly(Horizontal::Right) {
            self.difficulty = self.difficulty.next();
        }
        let mut start = intent.jump && !last.jump;
        for tap in &presses.taps {
            match scene::arrow_at(screen, *tap) {
                _ if screen.on_sound_button(*tap) => {}
                Some(Horizontal::Left) => self.difficulty = self.difficulty.previous(),
                Some(_) => self.difficulty = self.difficulty.next(),
                None => start = true,
            }
        }
        if start {
            self.phase = Phase::Waiting(0.0);
        }
        start
    }
}

/// Mostra la schermata iniziale, se la risorsa [`TitleScreen`] la chiede.
pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        // Senza la grafica (nei test) le forme e i colori si preparano lo stesso.
        if !app.world().contains_resource::<Assets<Mesh>>() {
            app.init_asset::<Mesh>();
        }
        if !app.world().contains_resource::<Assets<ColorMaterial>>() {
            app.init_asset::<ColorMaterial>();
        }
        app.init_resource::<TitleScreen>()
            .init_resource::<TitleArt>()
            .init_resource::<WorldMap>()
            .init_resource::<Question>()
            .init_resource::<DrawingsReady>()
            .init_resource::<ButtonInput<KeyCode>>()
            // Prima dei disegni del gioco: sono i primi che servono.
            .add_systems(PreStartup, art::load_title_art.run_if(up).before(load_art))
            .add_systems(Startup, scene::spawn_scene.run_if(up).after(spawn_camera))
            .add_systems(
                PreUpdate,
                (art::load_title_art, scene::spawn_scene, come_back)
                    .chain()
                    .run_if(leaves_the_day)
                    .after(read_player_intent)
                    // Con la mappa aperta Esc chiude solo lei.
                    .before(use_map),
            )
            .add_systems(
                PreUpdate,
                use_title
                    .run_if(up)
                    .run_if(not(asking))
                    .run_if(resource_exists::<Touches>)
                    .after(read_player_intent)
                    // La mappa è ancora chiusa: il tocco che comincia non deve arrivarle.
                    .after(use_map)
                    .before(hold_world),
            )
            .add_systems(
                Update,
                (
                    pass_time,
                    scene::clear_scene,
                    scene::animate,
                    scene::settle_plants,
                    shine::sweep.run_if(shows_scene),
                )
                    .chain()
                    .run_if(up),
            );
    }
}

/// C'è la schermata iniziale.
pub(crate) fn up(title: Res<TitleScreen>) -> bool {
    title.is_up()
}

/// Il titolo si vede, e non c'è solo il velo.
fn shows_scene(title: Res<TitleScreen>) -> bool {
    title.shows_scene()
}

/// Mentre si gioca, a mappa chiusa, si è premuto Esc.
fn leaves_the_day(
    keys: Res<ButtonInput<KeyCode>>,
    map: Res<WorldMap>,
    question: Res<Question>,
    title: Res<TitleScreen>,
) -> bool {
    pressed(&keys, Action::ToTitle) && !map.open && !question.0 && !title.is_up()
}

/// La difficoltà resta quella scelta: se non si cambia, la giornata riprende da dov'era.
fn come_back(mut title: ResMut<TitleScreen>) {
    title.phase = Phase::Returning(0.0);
}

pub(crate) fn use_title(
    input: MapInput,
    intent: Res<PlayerIntent>,
    mut title: ResMut<TitleScreen>,
    mut challenge: ResMut<Challenge>,
    mut chimes: MessageWriter<Chime>,
) {
    let before = title.difficulty;
    if title.steer(&input.presses(), &input.screen(), intent.0) {
        challenge.set_if_neq(Challenge(title.difficulty));
        chimes.write(Chime(Cue::Plate));
    } else if title.difficulty != before {
        chimes.write(Chime(Cue::Bump));
    }
}

fn pass_time(
    time: Res<Time>,
    assets: Res<AssetServer>,
    day: Res<DrawingsReady>,
    mut art: ResMut<TitleArt>,
    mut title: ResMut<TitleScreen>,
) {
    let ready = match title.phase {
        Phase::Loading => art.settled(&assets),
        Phase::Waiting(_) => day.0,
        _ => true,
    };
    title.advance(time.delta_secs(), ready);
    if !title.is_up() {
        // Non serve più: si libera la memoria grafica.
        *art = TitleArt::default();
    }
}

#[cfg(test)]
mod tests;
