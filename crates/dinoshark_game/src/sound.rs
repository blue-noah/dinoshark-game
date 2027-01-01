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
use crate::sound_switch::Preferences;
use crate::title::TitleScreen;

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

/// Quanto dura un quarto della musica del titolo, in secondi.
const BEAT: f32 = 0.38;
/// La melodia del titolo, una battuta da quattro quarti per riga: quando, quanto dura e la nota, in
/// semitoni dal do centrale.
const MELODY: [&[(f32, f32, i32)]; 8] = [
    &[
        (0.0, 1.0, 12),
        (1.0, 0.5, 16),
        (1.5, 1.0, 19),
        (2.5, 0.5, 16),
        (3.0, 1.0, 19),
    ],
    &[
        (0.0, 1.0, 21),
        (1.0, 0.5, 19),
        (1.5, 1.0, 16),
        (2.5, 0.5, 14),
        (3.0, 1.0, 16),
    ],
    &[
        (0.0, 1.0, 17),
        (1.0, 0.5, 21),
        (1.5, 1.0, 24),
        (2.5, 0.5, 21),
        (3.0, 1.0, 24),
    ],
    &[
        (0.0, 0.5, 23),
        (0.5, 0.5, 21),
        (1.0, 1.0, 19),
        (2.5, 0.5, 14),
        (3.0, 1.0, 19),
    ],
    &[
        (0.0, 1.0, 12),
        (1.0, 0.5, 16),
        (1.5, 1.0, 19),
        (2.5, 0.5, 16),
        (3.0, 1.0, 24),
    ],
    &[
        (0.0, 0.5, 23),
        (0.5, 0.5, 24),
        (1.0, 1.0, 21),
        (2.5, 0.5, 19),
        (3.0, 1.0, 16),
    ],
    &[
        (0.0, 0.5, 17),
        (0.5, 0.5, 19),
        (1.0, 0.5, 21),
        (1.5, 0.5, 17),
        (2.0, 1.0, 19),
        (3.0, 1.0, 14),
    ],
    &[(0.0, 1.5, 12), (1.5, 0.5, 7), (2.0, 1.0, 12)],
];
/// L'accordo di ogni battuta: il basso e le due note sopra.
const CHORDS: [[i32; 3]; 8] = [
    [-12, 4, 7],
    [-15, 0, 4],
    [-7, 0, 5],
    [-5, 2, 7],
    [-12, 4, 7],
    [-15, 0, 4],
    [-7, 0, 5],
    [-12, 4, 7],
];

/// Le note della musica del titolo: una marcetta di otto battute che ricomincia da capo. Melodia da
/// carillon, basso sui tempi forti e accordi in levare.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "note e battute sono poche")]
pub fn music() -> Vec<Note> {
    let tone = |semitones: i32| 261.63 * 2f32.powf(semitones as f32 / 12.0);
    let note = |at: f32, length: f32, semitones: i32, volume: f32| {
        let pitch = tone(semitones);
        Note::new(at * BEAT, length * BEAT, pitch, pitch, volume)
    };
    let mut notes = Vec::new();
    for (bar, (melody, [bass, low, high])) in MELODY.into_iter().zip(CHORDS).enumerate() {
        let first = 4.0 * bar as f32;
        for (at, length, semitones) in melody {
            // Lascia risuonare: ogni nota sfuma un po' sopra la seguente, ma non oltre la battuta.
            let ringing = (length * 1.6).min(4.0 - at);
            notes.push(note(first + at, ringing, *semitones, 0.2));
            notes.push(note(first + at, ringing * 0.6, semitones + 12, 0.05));
        }
        // Il basso alterna la nota dell'accordo e la quinta.
        for (beat, fifth) in [(0.0, 0), (2.0, 7)] {
            notes.push(note(first + beat, 1.4, bass + fifth, 0.24));
            for semitones in [low, high] {
                notes.push(note(first + beat + 1.0, 0.7, semitones, 0.08));
            }
        }
    }
    // L'ultima battuta finisce con una pausa: una nota muta la tiene lunga quanto le altre.
    notes.push(note(31.0, 1.0, 0, 0.0));
    notes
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

/// Per quanti secondi ancora un suono copre la musica del giorno.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Covered(f32);

impl Covered {
    #[must_use]
    pub fn is_covered(self) -> bool {
        self.0 > 0.0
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

/// La musica del titolo mentre suona.
#[derive(Component, Debug)]
pub struct Music;

/// Suona i fatti della giornata, e la musica del titolo.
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
            .init_resource::<Covered>()
            .init_resource::<Preferences>()
            .init_resource::<TitleScreen>()
            .add_message::<Chime>()
            .add_systems(Startup, prepare_sounds)
            .add_systems(
                Update,
                (
                    hush.run_if(resource_changed::<Preferences>),
                    uncover,
                    play_sounds,
                    play_music,
                )
                    .chain(),
            );
    }
}

fn prepare_sounds(mut sounds: ResMut<Sounds>, mut tones: ResMut<Assets<Tone>>) {
    sounds.0 = Cue::ALL
        .into_iter()
        .map(|cue| tones.add(Tone(render(&cue.notes()).into())))
        .collect();
}

fn uncover(time: Res<Time>, mut covered: ResMut<Covered>) {
    covered.0 = (covered.0 - time.delta_secs()).max(0.0);
}

fn play_sounds(
    mut commands: Commands,
    mut covered: ResMut<Covered>,
    sounds: Res<Sounds>,
    preferences: Res<Preferences>,
    mut events: MessageReader<DayEvent>,
    mut plates: MessageReader<PlateLit>,
    mut chimes: MessageReader<Chime>,
) {
    let cues = events
        .read()
        .filter_map(|DayEvent(event)| Cue::of(*event))
        .chain(plates.read().map(|_| Cue::Plate))
        .chain(chimes.read().map(|Chime(cue)| *cue));
    // Senza suono i fatti si leggono lo stesso, se no suonerebbero tutti insieme riaccendendolo.
    let tones = cues.filter_map(|cue| sounds.of(cue).map(|tone| (cue, tone)));
    for (cue, tone) in tones.filter(|_| !preferences.0.muted) {
        let ends = cue.notes().into_iter().map(|note| note.start + note.length);
        covered.0 = ends.fold(covered.0, f32::max);
        commands.spawn((AudioPlayer(tone), PlaybackSettings::DESPAWN));
    }
}

/// Spento il suono, tace anche quello che si stava sentendo.
fn hush(
    mut commands: Commands,
    preferences: Res<Preferences>,
    playing: Query<Entity, With<AudioPlayer<Tone>>>,
) {
    if preferences.0.muted {
        for entity in &playing {
            commands.entity(entity).despawn();
        }
    }
}

/// La musica c'è con la schermata iniziale e il suono acceso; la prima volta si calcola.
fn play_music(
    mut commands: Commands,
    title: Res<TitleScreen>,
    preferences: Res<Preferences>,
    playing: Query<Entity, With<Music>>,
    mut tones: ResMut<Assets<Tone>>,
    mut tune: Local<Option<Handle<Tone>>>,
) {
    let wanted = title.has_music() && !preferences.0.muted;
    if wanted && playing.is_empty() {
        let tune = tune.get_or_insert_with(|| tones.add(Tone(render(&music()).into())));
        commands.spawn((Music, AudioPlayer(tune.clone()), PlaybackSettings::LOOP));
    } else if !wanted {
        for entity in &playing {
            commands.entity(entity).despawn();
        }
        *tune = tune.take().filter(|_| title.is_up());
    }
}

#[cfg(test)]
mod tests;
