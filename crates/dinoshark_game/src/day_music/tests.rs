use dinoshark_core::Settings;

use crate::sound::{Chime, Cue, SoundPlugin};

use super::*;

/// I campioni di `seconds` secondi, sinistra e destra.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "pochi secondi"
)]
fn listen(synth: &mut Synth, seconds: f32) -> Vec<[f32; 2]> {
    let count = (seconds * rate()) as usize;
    (0..count)
        .map(|_| [synth.next().unwrap(), synth.next().unwrap()])
        .collect()
}

fn loudest(samples: &[[f32; 2]]) -> f32 {
    samples
        .iter()
        .flatten()
        .fold(0.0, |top, sample| top.max(sample.abs()))
}

fn full() -> DayTune {
    let tune = DayTune::default();
    tune.set_level(1.0);
    tune
}

#[test]
fn given_the_tune_when_listening_to_it_all_then_it_is_soft_never_stops_and_starts_again() {
    let mut synth = full().decoder();
    let bar = 16.0 * step_seconds();

    for round in 0..33 {
        let top = loudest(&listen(&mut synth, bar));
        // I suoni del gioco arrivano a 0,45.
        assert!((0.03..0.2).contains(&top), "battuta {round}: {top}");
    }

    assert!(synth.now < sample_of(32), "è ricominciata");
    assert!(synth.sounding.len() < 30, "le note finite se ne vanno");
}

#[test]
fn given_the_arrangement_when_reading_it_then_it_is_in_order_and_the_chorus_is_fuller() {
    let rings = arrangement();

    assert!(rings.is_sorted_by_key(|ring| ring.start));
    assert!(rings.iter().all(|ring| ring.start < sample_of(STEPS)));
    let half = rings.partition_point(|ring| ring.start < sample_of(CHORUS));
    assert!(rings.len() - half > half + 100);
}

#[test]
fn given_the_synth_when_asking_its_format_then_it_is_stereo_and_endless() {
    let synth = DayTune::default().decoder();

    assert_eq!(synth.channels().get(), 2);
    assert_eq!(synth.sample_rate(), SAMPLE_RATE);
    assert_eq!(synth.current_span_len(), None);
    assert_eq!(synth.total_duration(), None);
}

#[test]
fn given_another_sound_when_the_level_goes_down_then_the_tune_follows_without_a_jump() {
    let tune = full();
    let mut synth = tune.decoder();
    listen(&mut synth, 2.0);

    tune.set_level(level(0.0, true));
    let before = synth.level;
    synth.next();
    assert!((before - synth.level).abs() < 0.001);
    listen(&mut synth, 1.0);
    assert!((synth.level - UNDER_SOUNDS).abs() < 0.01);

    tune.set_level(level(1.0, false));
    listen(&mut synth, 2.0);
    assert!(loudest(&listen(&mut synth, 1.0)) < 0.001, "di notte tace");
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        SoundPlugin,
        DayMusicPlugin,
    ))
    .add_message::<crate::day::DayEvent>()
    .add_message::<crate::day::PlateLit>();
    app.update();
    app.update();
    app
}

/// Il volume voluto di ogni musica che suona.
fn levels(app: &mut App) -> Vec<f32> {
    let world = app.world_mut();
    let players: Vec<_> = world
        .query::<&AudioPlayer<DayTune>>()
        .iter(world)
        .map(|player| player.0.clone())
        .collect();
    let tunes = world.resource::<Assets<DayTune>>();
    let level = |player| tunes.get(player).unwrap().level();
    players.iter().map(level).collect()
}

#[test]
fn given_a_day_when_something_sounds_or_night_falls_then_the_tune_makes_room() {
    let mut app = app();
    app.update();
    assert_eq!(levels(&mut app), [1.0]);

    app.world_mut().write_message(Chime(Cue::Lullaby));
    app.update();
    app.update();
    assert_eq!(levels(&mut app), [UNDER_SOUNDS]);

    app.insert_resource(Covered::default());
    app.insert_resource(Daylight {
        progress: 1.0,
        darkness: 1.0,
    });
    app.update();
    assert_eq!(levels(&mut app), [0.0]);
}

#[test]
fn given_the_sound_off_or_the_title_when_a_frame_runs_then_there_is_no_tune() {
    let mut app = app();
    app.insert_resource(Preferences(Settings { muted: true }));
    app.update();
    assert_eq!(levels(&mut app), [] as [f32; 0]);

    app.insert_resource(Preferences::default());
    app.update();
    assert_eq!(levels(&mut app).len(), 1);

    app.insert_resource(TitleScreen::opening());
    app.update();
    assert_eq!(levels(&mut app), [] as [f32; 0]);
}

#[test]
fn given_an_audio_output_when_the_plugin_is_added_then_the_tune_can_be_played_through_it() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        AudioPlugin::default(),
        DayMusicPlugin,
    ));

    app.update();

    assert_eq!(levels(&mut app).len(), 1);
}
