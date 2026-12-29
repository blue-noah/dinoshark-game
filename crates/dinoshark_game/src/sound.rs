//! I suoni (ADR 0022): versetti brevi e morbidi, sintetizzati dal codice all'avvio invece che letti
//! da file, così il gioco nel browser non pesa di più. Mangiare suona la nota del colore del cibo,
//! sulla scala dell'arcobaleno: nel mondo arcobaleno i cibi suonano una melodia.

use std::num::NonZero;
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{AddAudioSource, AudioPlugin, Decodable, Source};
use bevy::prelude::*;
use dinoshark_core::{Event, Rainbow};

use crate::day::{DayEvent, PlateLit};

/// Campioni al secondo: bastano per dei versetti, e il calcolo all'avvio resta leggero.
pub const SAMPLE_RATE: NonZero<u32> = NonZero::new(22_050).unwrap();
/// Quanto ci mette una nota ad arrivare al massimo: abbastanza per non fare clic.
const ATTACK_SECONDS: f32 = 0.008;

/// Una nota: parte dopo `start` secondi, dura `length` e scivola dalla frequenza `from` a `to`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Note {
    pub start: f32,
    pub length: f32,
    pub from: f32,
    pub to: f32,
    pub volume: f32,
}

impl Note {
    const fn new(start: f32, length: f32, from: f32, to: f32, volume: f32) -> Self {
        Self {
            start,
            length,
            from,
            to,
            volume,
        }
    }

    /// La nota alla distanza `t` dal suo inizio, in secondi; `phase` è dove è arrivata l'onda.
    fn sample(&self, t: f32, phase: f32) -> f32 {
        let attack = (t / ATTACK_SECONDS).min(1.0);
        // Poi si spegne piano, fino a zero alla fine: nessun clic.
        let release = (1.0 - t / self.length).max(0.0).powi(2);
        // Una seconda armonica leggera: un suono da giocattolo, meno freddo di una sinusoide.
        let wave = (phase.sin() + 0.25 * (2.0 * phase).sin()) / 1.25;
        self.volume * attack * release * wave
    }

    /// La frequenza alla distanza `t` dal suo inizio: scivola in modo che ogni ottava duri uguale.
    fn frequency(&self, t: f32) -> f32 {
        self.from * (self.to / self.from).powf(t / self.length)
    }
}

/// Le note di un suono messe in fila in campioni, tra -1 e 1.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "suoni di pochi secondi"
)]
pub fn render(notes: &[Note]) -> Vec<f32> {
    let rate = SAMPLE_RATE.get() as f32;
    let end = notes
        .iter()
        .map(|note| note.start + note.length)
        .fold(0.0, f32::max);
    let mut samples = vec![0.0; (end * rate).ceil() as usize];
    for note in notes {
        let first = (note.start * rate).round() as usize;
        let count = (note.length * rate).round() as usize;
        let mut phase = 0.0;
        for (index, sample) in samples.iter_mut().skip(first).take(count).enumerate() {
            let t = index as f32 / rate;
            *sample += note.sample(t, phase);
            phase += std::f32::consts::TAU * note.frequency(t) / rate;
        }
    }
    for sample in &mut samples {
        *sample = sample.clamp(-1.0, 1.0);
    }
    samples
}

/// La nota di un colore: do, re, mi, sol, la e il do sopra, che stanno bene insieme in ogni ordine.
#[must_use]
pub fn pitch(color: Rainbow) -> f32 {
    match color {
        Rainbow::Red => 523.25,
        Rainbow::Orange => 587.33,
        Rainbow::Yellow => 659.26,
        Rainbow::Green => 783.99,
        Rainbow::Blue => 880.0,
        Rainbow::Violet => 1046.5,
    }
}

/// Un suono del gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cue {
    Jump,
    /// Gnam: due note sulla nota del colore.
    Eat(Rainbow),
    /// Un boing, rimbalzando su un animaletto.
    Bounce,
    /// Scintille: un animaletto torna buono.
    Purify,
    /// Una testata sotto una piattaforma.
    Bump,
    /// Un animaletto demoniaco spinge via il dinoshark.
    Push,
    /// Giù nella buca.
    Fall,
    /// Una placca della cresta si accende.
    Plate,
    /// La ninna nanna, raggiunto il letto.
    Lullaby,
}

impl Cue {
    /// Tutti i suoni, uno per colore per mangiare.
    pub const ALL: [Self; 14] = [
        Self::Jump,
        Self::Eat(Rainbow::Red),
        Self::Eat(Rainbow::Orange),
        Self::Eat(Rainbow::Yellow),
        Self::Eat(Rainbow::Green),
        Self::Eat(Rainbow::Blue),
        Self::Eat(Rainbow::Violet),
        Self::Bounce,
        Self::Purify,
        Self::Bump,
        Self::Push,
        Self::Fall,
        Self::Plate,
        Self::Lullaby,
    ];

    /// Il suono di un fatto della giornata, se ne ha uno: atterrare succede troppo spesso.
    #[must_use]
    pub fn of(event: Event) -> Option<Self> {
        match event {
            Event::Jumped => Some(Self::Jump),
            Event::Ate(food) => Some(Self::Eat(food.color())),
            Event::Bounced => Some(Self::Bounce),
            Event::Purified(_) => Some(Self::Purify),
            Event::Bumped(_) => Some(Self::Bump),
            Event::Pushed => Some(Self::Push),
            Event::FellInPit => Some(Self::Fall),
            Event::ReachedBed => Some(Self::Lullaby),
            Event::Landed => None,
        }
    }

    /// La posizione in [`Cue::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|cue| *cue == self)
            .unwrap_or_default()
    }

    /// Le note del suono.
    #[must_use]
    pub fn notes(self) -> Vec<Note> {
        match self {
            Self::Jump => vec![Note::new(0.0, 0.14, 330.0, 700.0, 0.35)],
            Self::Eat(color) => {
                let note = pitch(color);
                vec![
                    Note::new(0.0, 0.08, note, note * 1.12, 0.4),
                    Note::new(0.1, 0.12, note * 1.12, note, 0.4),
                ]
            }
            Self::Bounce => vec![Note::new(0.0, 0.28, 170.0, 520.0, 0.45)],
            Self::Purify => [1568.0, 2093.0, 2637.0]
                .into_iter()
                .zip([0.0, 0.06, 0.12])
                .map(|(note, start)| Note::new(start, 0.14, note, note, 0.22))
                .collect(),
            Self::Bump => vec![Note::new(0.0, 0.09, 240.0, 150.0, 0.35)],
            Self::Push => vec![Note::new(0.0, 0.3, 520.0, 260.0, 0.35)],
            Self::Fall => vec![Note::new(0.0, 0.5, 700.0, 140.0, 0.3)],
            Self::Plate => [523.25, 659.26, 783.99, 1046.5]
                .into_iter()
                .zip([0.0, 0.11, 0.22, 0.33])
                .map(|(note, start)| Note::new(start, 0.3, note, note, 0.3))
                .collect(),
            Self::Lullaby => [392.0, 329.63, 392.0, 261.63]
                .into_iter()
                .zip([0.0, 0.4, 0.8, 1.2])
                .map(|(note, start)| Note::new(start, 0.6, note, note, 0.22))
                .collect(),
        }
    }
}

/// Un suono chiesto da qualcosa che non è un fatto della giornata, come il riepilogo della sera.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chime(pub Cue);

/// Un suono già calcolato, pronto da suonare.
#[derive(Asset, TypePath, Debug, Clone, PartialEq)]
pub struct Tone(pub Arc<[f32]>);

/// Lo scorrere dei campioni di un [`Tone`].
#[derive(Debug, Clone)]
pub struct ToneDecoder {
    samples: Arc<[f32]>,
    next: usize,
}

impl Iterator for ToneDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = self.samples.get(self.next).copied();
        self.next += 1;
        sample
    }
}

impl Source for ToneDecoder {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.next))
    }

    fn channels(&self) -> NonZero<u16> {
        NonZero::<u16>::MIN
    }

    fn sample_rate(&self) -> NonZero<u32> {
        SAMPLE_RATE
    }

    #[allow(clippy::cast_precision_loss, reason = "suoni di pochi secondi")]
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.samples.len() as f32 / SAMPLE_RATE.get() as f32,
        ))
    }
}

impl Decodable for Tone {
    type Decoder = ToneDecoder;

    fn decoder(&self) -> ToneDecoder {
        ToneDecoder {
            samples: Arc::clone(&self.0),
            next: 0,
        }
    }
}

/// I suoni calcolati all'avvio, nell'ordine di [`Cue::ALL`].
#[derive(Resource, Debug, Default)]
pub struct Sounds(pub Vec<Handle<Tone>>);

impl Sounds {
    /// Il suono di un [`Cue`].
    #[must_use]
    pub fn of(&self, cue: Cue) -> Option<Handle<Tone>> {
        self.0.get(cue.index()).cloned()
    }
}

/// Suona i fatti della giornata.
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // Senza l'uscita audio (nei test) i suoni si preparano e si mettono in coda lo stesso.
        if app.is_plugin_added::<AudioPlugin>() {
            app.add_audio_source::<Tone>();
        } else {
            app.init_asset::<Tone>();
        }
        app.init_resource::<Sounds>()
            .add_message::<Chime>()
            .add_systems(Startup, prepare_sounds)
            .add_systems(Update, play_sounds);
    }
}

fn prepare_sounds(mut sounds: ResMut<Sounds>, mut tones: ResMut<Assets<Tone>>) {
    sounds.0 = Cue::ALL
        .into_iter()
        .map(|cue| tones.add(Tone(render(&cue.notes()).into())))
        .collect();
}

fn play_sounds(
    mut commands: Commands,
    sounds: Res<Sounds>,
    mut events: MessageReader<DayEvent>,
    mut plates: MessageReader<PlateLit>,
    mut chimes: MessageReader<Chime>,
) {
    let cues = events
        .read()
        .filter_map(|DayEvent(event)| Cue::of(*event))
        .chain(plates.read().map(|_| Cue::Plate))
        .chain(chimes.read().map(|Chime(cue)| *cue));
    for tone in cues.filter_map(|cue| sounds.of(cue)) {
        commands.spawn((AudioPlayer(tone), PlaybackSettings::DESPAWN));
    }
}

#[cfg(test)]
mod tests;
