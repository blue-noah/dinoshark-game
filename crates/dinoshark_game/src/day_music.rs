//! La musica del giorno (ADR 0087): un sottofondo appena accennato, che sotto i suoni del gioco si abbassa e
//! la sera sfuma.
//!
//! La calcola mentre suona un piccolo sintetizzatore, dallo spartito di `dinoshark_tune`: un minuto già pronto
//! sarebbero megabyte da calcolare all'inizio della partita.

use std::num::NonZero;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use bevy::audio::{AddAudioSource, AudioPlugin, Decodable, Source};
use bevy::prelude::*;
use dinoshark_tune::{CHORDS, CHORUS, NOTES, STEPS, TEMPO, Voice};

use crate::daylight::Daylight;
use crate::sound::{Covered, SAMPLE_RATE};
use crate::sound_switch::Preferences;
use crate::title::TitleScreen;

/// Il volume di tutta la musica: la melodia resta molto sotto i suoni del gioco.
const VOLUME: f32 = 0.16;
/// Quanto ne resta mentre suona altro.
const UNDER_SOUNDS: f32 = 0.4;
/// Quanto in fretta il volume segue quello voluto, al secondo.
const FOLLOW_RATE: f32 = 9.0;
const ATTACK_SECONDS: f32 = 0.008;
const RELEASE_SECONDS: f32 = 0.03;
/// Il vibrato delle note lunghe della melodia: quanto è veloce e dopo quanto comincia.
const VIBRATO_HERTZ: f32 = 5.5;
const VIBRATO_AFTER: f32 = 0.25;

/// Che cosa suona.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Timbre {
    /// Un seno con un po' della sua ottava, come gli altri suoni del gioco, e il vibrato, in radianti.
    Bell { octave: f32, vibrato: f32 },
    /// La cassa: un seno che scende in fretta.
    Kick,
    /// Un soffio: il rullante, o il piatto se è `bright`.
    Brush { bright: bool },
}

/// Una nota che suona o deve suonare.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ring {
    /// Il campione in cui comincia, e quanto dura in secondi.
    start: usize,
    length: f32,
    hertz: f32,
    timbre: Timbre,
    /// Il volume a sinistra e a destra, e quanto in fretta si spegne, al secondo.
    sides: [f32; 2],
    decay: f32,
}

#[allow(clippy::cast_precision_loss, reason = "numeri piccoli")]
fn rate() -> f32 {
    SAMPLE_RATE.get() as f32
}

/// La frequenza di un'altezza del MIDI.
fn hertz(pitch: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(pitch) - 69.0) / 12.0)
}

/// I secondi di un sedicesimo, e il campione in cui ne comincia uno.
fn step_seconds() -> f32 {
    #[allow(clippy::cast_precision_loss, reason = "un numero piccolo")]
    let tempo = TEMPO as f32;
    15.0 / tempo
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "un minuto di campioni"
)]
fn sample_of(step: u16) -> usize {
    (f32::from(step) * step_seconds() * rate()).round() as usize
}

/// Tutto quello che suona in un giro, in ordine: lo spartito, e in più gli accordi pieni, una batteria leggera e
/// nel ritornello la melodia raddoppiata all'ottava sotto.
fn arrangement() -> Vec<Ring> {
    let mut rings = Vec::new();
    // `pan` va da 0, tutto a sinistra, a 1.
    let mut play = |at: u16, seconds: f32, hertz, timbre, volume: f32, pan: f32, decay| {
        rings.push(Ring {
            start: sample_of(at),
            length: seconds,
            hertz,
            timbre,
            sides: [volume * (1.0 - pan), volume * pan],
            decay,
        });
    };
    let bell = |octave| Timbre::Bell {
        octave,
        vibrato: 0.0,
    };
    for note in &NOTES {
        let seconds = f32::from(note.length) / 10.0 * step_seconds();
        let (at, pitch) = (note.at, hertz(note.pitch));
        match note.voice {
            Voice::Lead => {
                let singing = Timbre::Bell {
                    octave: 0.35,
                    vibrato: 0.5,
                };
                play(at, seconds, pitch, singing, 0.42, 0.42, 1.3);
                if at >= CHORUS {
                    play(at, seconds, pitch / 2.0, bell(0.25), 0.13, 0.6, 1.3);
                }
            }
            Voice::Bass => play(at, seconds, pitch, bell(0.4), 0.34, 0.45, 2.5),
            Voice::Bounce => play(at, seconds, pitch, bell(0.4), 0.2, 0.45, 2.5),
            Voice::Chord => play(at, seconds, pitch, bell(0.25), 0.15, 0.68, 4.0),
            Voice::Answer => play(at, seconds, pitch, bell(0.25), 0.11, 0.75, 5.0),
        }
    }
    for chord in &CHORDS {
        let seconds = f32::from(chord.length) * step_seconds();
        for (pan, note) in [0.25, 0.5, 0.75, 1.0].into_iter().zip(chord.notes()) {
            play(chord.at, seconds, hertz(*note), bell(0.1), 0.07, pan, 0.4);
        }
    }
    for at in (0..STEPS).step_by(2) {
        let beat = at / 2 % 8;
        if beat % 2 == 1 || at >= CHORUS {
            play(
                at,
                0.1,
                0.0,
                Timbre::Brush { bright: true },
                0.03,
                0.5,
                90.0,
            );
        }
        if matches!(beat, 0 | 3 | 4) {
            play(at, 0.18, 48.0, Timbre::Kick, 0.34, 0.5, 18.0);
        }
        if matches!(beat, 2 | 6) && at >= CHORUS / 2 {
            play(
                at,
                0.18,
                0.0,
                Timbre::Brush { bright: false },
                0.07,
                0.5,
                32.0,
            );
        }
    }
    rings.sort_by_key(|ring| ring.start);
    rings
}

/// Una nota mentre suona.
#[derive(Debug, Clone)]
struct Sounding {
    ring: Ring,
    /// I secondi passati dal suo inizio.
    age: f32,
    /// L'ultimo soffio, per renderlo più chiaro.
    last: f32,
}

impl Sounding {
    /// Il prossimo campione, prima del volume dei due lati; `noise` è a caso, tra -1 e 1.
    fn sample(&mut self, noise: f32) -> f32 {
        let (ring, t) = (self.ring, self.age);
        let turn = std::f32::consts::TAU * t;
        let wave = match ring.timbre {
            Timbre::Bell { octave, vibrato } => {
                let depth = vibrato * ((t - VIBRATO_AFTER) * 4.0).clamp(0.0, 1.0);
                let phase = turn * ring.hertz + depth * (turn * VIBRATO_HERTZ).sin();
                (phase.sin() + octave * (2.0 * phase).sin()) / (1.0 + octave)
            }
            Timbre::Kick => {
                let fall = 3.2 * (1.0 - (-35.0 * t).exp());
                (turn * ring.hertz + std::f32::consts::TAU * fall).sin()
            }
            Timbre::Brush { bright } => {
                let before = std::mem::replace(&mut self.last, noise);
                1.7 * if bright { noise - before } else { noise }
            }
        };
        let attack = (t / ATTACK_SECONDS).min(1.0);
        let release = ((ring.length - t) / RELEASE_SECONDS).clamp(0.0, 1.0);
        self.age += 1.0 / rate();
        wave * attack * release * (-ring.decay * t).exp()
    }
}

/// La musica del giorno, e il volume che deve avere adesso, da 0 a 1.
#[derive(Asset, TypePath, Debug, Clone, Default)]
pub struct DayTune(Arc<AtomicU32>);

impl DayTune {
    fn set_level(&self, level: f32) {
        self.0.store(level.to_bits(), Ordering::Relaxed);
    }

    fn level(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// Il sintetizzatore: un campione a sinistra e uno a destra, senza fine.
#[derive(Debug, Clone)]
pub struct Synth {
    tune: DayTune,
    level: f32,
    rings: Arc<[Ring]>,
    /// La prossima nota dello spartito, e il campione a cui siamo.
    next: usize,
    now: usize,
    sounding: Vec<Sounding>,
    /// Il campione di destra, se è già pronto.
    right: Option<f32>,
    seed: u32,
}

impl Synth {
    fn new(tune: DayTune) -> Self {
        Self {
            tune,
            level: 0.0,
            rings: arrangement().into(),
            next: 0,
            now: 0,
            sounding: Vec::new(),
            right: None,
            seed: 0x2545_F491,
        }
    }

    /// Un numero a caso tra -1 e 1, sempre la stessa serie.
    #[allow(clippy::cast_precision_loss, reason = "è rumore")]
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / (u32::MAX / 2) as f32 - 1.0
    }

    fn frame(&mut self) -> [f32; 2] {
        while let Some(ring) = self
            .rings
            .get(self.next)
            .filter(|ring| ring.start <= self.now)
        {
            self.sounding.push(Sounding {
                ring: *ring,
                age: 0.0,
                last: 0.0,
            });
            self.next += 1;
        }
        self.now += 1;
        if self.now == sample_of(STEPS) {
            // Da capo: le ultime note finiscono sopra le prime.
            (self.now, self.next) = (0, 0);
        }
        let noise = self.noise();
        let mut sides = [0.0; 2];
        for note in &mut self.sounding {
            let sample = note.sample(noise);
            for (side, volume) in sides.iter_mut().zip(note.ring.sides) {
                *side += sample * volume;
            }
        }
        self.sounding.retain(|note| note.age < note.ring.length);
        self.level += (self.tune.level() - self.level) * FOLLOW_RATE / rate();
        sides.map(|side| side * self.level * VOLUME)
    }
}

impl Iterator for Synth {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let right = self.right.take();
        Some(right.unwrap_or_else(|| {
            let [left, right] = self.frame();
            self.right = Some(right);
            left
        }))
    }
}

impl Source for Synth {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> NonZero<u16> {
        const { NonZero::new(2).unwrap() }
    }

    fn sample_rate(&self) -> NonZero<u32> {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

impl Decodable for DayTune {
    type Decoder = Synth;

    fn decoder(&self) -> Synth {
        Synth::new(self.clone())
    }
}

/// La musica del giorno, in sottofondo durante la partita.
pub struct DayMusicPlugin;

impl Plugin for DayMusicPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_audio_source::<DayTune>();
        } else {
            app.init_asset::<DayTune>();
        }
        app.init_resource::<Covered>()
            .init_resource::<Daylight>()
            .init_resource::<Preferences>()
            .init_resource::<TitleScreen>()
            .add_systems(Update, play_the_day);
    }
}

/// Il volume della musica, da 0 a 1: la sera sfuma, sotto gli altri suoni si abbassa.
#[must_use]
pub fn level(darkness: f32, covered: bool) -> f32 {
    (1.0 - darkness) * if covered { UNDER_SOUNDS } else { 1.0 }
}

/// La musica c'è quando la schermata iniziale se n'è andata e il suono è acceso.
fn play_the_day(
    mut commands: Commands,
    title: Res<TitleScreen>,
    preferences: Res<Preferences>,
    daylight: Res<Daylight>,
    covered: Res<Covered>,
    mut tunes: ResMut<Assets<DayTune>>,
    playing: Query<(Entity, &AudioPlayer<DayTune>)>,
) {
    if title.is_up() || preferences.0.muted {
        for (entity, _) in &playing {
            commands.entity(entity).despawn();
        }
        return;
    }
    let level = level(daylight.darkness, covered.is_covered());
    for tune in playing
        .iter()
        .filter_map(|(_, player)| tunes.get(&player.0))
    {
        tune.set_level(level);
    }
    if playing.is_empty() {
        commands.spawn(AudioPlayer(tunes.add(DayTune::default())));
    }
}

#[cfg(test)]
mod tests;
