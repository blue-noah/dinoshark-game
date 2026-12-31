#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "i suoni durano pochi secondi: i conti tra campioni e secondi sono esatti"
)]

use bevy::audio::PlaybackMode;
use bevy::ecs::message::Messages;
use dinoshark_core::Food;

use super::*;

/// Quante volte l'onda passa per lo zero tra due istanti: più passaggi, nota più alta.
fn crossings(samples: &[f32], from: f32, to: f32) -> usize {
    let rate = SAMPLE_RATE.get() as f32;
    let part = &samples[(from * rate) as usize..(to * rate) as usize];
    part.windows(2)
        .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
        .count()
}

#[test]
fn given_every_sound_when_rendering_it_then_it_is_short_soft_and_ends_in_silence() {
    for cue in Cue::ALL {
        let samples = render(&cue.notes());

        assert!(!samples.is_empty(), "{cue:?}");
        assert!(samples.len() <= 2 * SAMPLE_RATE.get() as usize, "{cue:?}");
        assert!(samples.iter().all(|sample| sample.abs() <= 1.0), "{cue:?}");
        assert!(samples[0].abs() < 0.05, "{cue:?} parte con un clic");
        assert!(
            samples.last().unwrap().abs() < 0.01,
            "{cue:?} finisce con un clic"
        );
    }
}

#[test]
fn given_a_note_when_rendering_it_then_it_lasts_as_long_as_it_says_and_starts_when_it_says() {
    let notes = [Note::new(0.25, 0.5, 440.0, 440.0, 0.5)];

    let samples = render(&notes);

    assert_eq!(
        samples.len(),
        (0.75 * SAMPLE_RATE.get() as f32).ceil() as usize
    );
    assert!(samples[..5000].iter().all(|sample| *sample == 0.0));
    assert!(samples.iter().any(|sample| sample.abs() > 0.2));
}

#[test]
fn given_a_note_when_rendering_it_then_it_plays_its_frequency() {
    let samples = render(&[Note::new(0.0, 1.0, 440.0, 440.0, 0.5)]);

    // Due passaggi per lo zero a ogni giro dell'onda, più quelli della seconda armonica.
    let per_second = crossings(&samples, 0.1, 0.9) as f32 / 0.8;
    assert!((per_second / 2.0 - 440.0).abs() < 25.0, "{per_second}");
}

#[test]
fn given_a_sliding_note_when_rendering_it_then_it_ends_where_it_was_going() {
    let rising = render(&[Note::new(0.0, 1.0, 200.0, 800.0, 0.5)]);
    let falling = render(&[Note::new(0.0, 1.0, 800.0, 200.0, 0.5)]);

    assert!(crossings(&rising, 0.8, 0.9) > 2 * crossings(&rising, 0.05, 0.15));
    assert!(crossings(&falling, 0.05, 0.15) > 2 * crossings(&falling, 0.8, 0.9));
}

#[test]
fn given_loud_notes_together_when_rendering_them_then_the_sound_never_goes_past_full_volume() {
    let notes = [Note::new(0.0, 0.2, 300.0, 300.0, 1.0); 4];

    let samples = render(&notes);

    assert!(
        samples
            .iter()
            .any(|sample| (sample.abs() - 1.0).abs() < f32::EPSILON)
    );
    assert!(samples.iter().all(|sample| sample.abs() <= 1.0));
}

#[test]
fn given_no_notes_when_rendering_then_there_is_silence() {
    assert_eq!(render(&[]), [] as [f32; 0]);
}

#[test]
fn given_the_rainbow_when_eating_its_colors_in_order_then_the_notes_go_up() {
    let pitches: Vec<f32> = Rainbow::ALL.into_iter().map(pitch).collect();

    assert!(pitches.is_sorted(), "{pitches:?}");
    assert!(
        (pitches[5] / pitches[0] - 2.0).abs() < 1e-3,
        "dal do al do sopra"
    );
    for color in Rainbow::ALL {
        let notes = Cue::Eat(color).notes();
        assert!(
            (notes[0].from - pitch(color)).abs() < f32::EPSILON,
            "{color:?}"
        );
        assert!(
            (notes[1].to - pitch(color)).abs() < f32::EPSILON,
            "{color:?}"
        );
    }
}

#[test]
fn given_the_sounds_when_listing_them_then_each_has_its_own_place_and_its_own_notes() {
    for (index, cue) in Cue::ALL.into_iter().enumerate() {
        assert_eq!(cue.index(), index, "{cue:?}");
    }
    let rendered: Vec<Vec<f32>> = Cue::ALL
        .into_iter()
        .map(|cue| render(&cue.notes()))
        .collect();
    for (index, samples) in rendered.iter().enumerate() {
        assert!(
            rendered[index + 1..].iter().all(|other| other != samples),
            "{:?}",
            Cue::ALL[index]
        );
    }
}

#[test]
fn given_the_sounds_that_go_up_or_down_when_rendering_them_then_they_go_the_right_way() {
    let rises = |cue: Cue| {
        let notes = cue.notes();
        notes[0].to > notes[0].from
    };

    assert!(rises(Cue::Jump));
    assert!(rises(Cue::Bounce));
    assert!(!rises(Cue::Bump));
    assert!(!rises(Cue::Push));
    assert!(!rises(Cue::Fall));
    let plate: Vec<f32> = Cue::Plate.notes().iter().map(|note| note.from).collect();
    assert!(plate.is_sorted(), "la fanfara sale");
    let purify: Vec<f32> = Cue::Purify.notes().iter().map(|note| note.from).collect();
    assert!(purify.is_sorted(), "le scintille salgono");
    let lullaby = Cue::Lullaby.notes();
    assert!(
        lullaby.iter().all(|note| note.length >= 0.5),
        "la ninna nanna è lenta"
    );
    assert!(
        lullaby.last().unwrap().from < lullaby[0].from,
        "e scende a dormire"
    );
}

#[test]
fn given_the_news_of_the_day_when_choosing_a_sound_then_each_has_its_own_and_landing_is_quiet() {
    let expected = [
        (Event::Jumped, Some(Cue::Jump)),
        (Event::Ate(Food::Carrot), Some(Cue::Eat(Rainbow::Orange))),
        (Event::Ate(Food::Cherry), Some(Cue::Eat(Rainbow::Red))),
        (Event::Bounced, Some(Cue::Bounce)),
        (Event::Purified(3), Some(Cue::Purify)),
        (Event::Bumped(IVec2::ONE), Some(Cue::Bump)),
        (Event::Pushed, Some(Cue::Push)),
        (Event::FellInPit, Some(Cue::Fall)),
        (Event::ReachedBed, Some(Cue::Lullaby)),
        (Event::Landed, None),
    ];

    for (event, cue) in expected {
        assert_eq!(Cue::of(event), cue, "{event:?}");
    }
}

#[test]
fn given_a_tone_when_decoding_it_then_its_samples_come_out_in_order_once_in_mono() {
    let tone = Tone(vec![0.1, -0.2, 0.3].into());
    let mut decoder = tone.decoder();

    assert_eq!(decoder.channels().get(), 1);
    assert_eq!(decoder.sample_rate(), SAMPLE_RATE);
    assert_eq!(decoder.current_span_len(), Some(3));
    assert_eq!(decoder.next(), Some(0.1));
    assert_eq!(decoder.current_span_len(), Some(2));
    assert_eq!(decoder.by_ref().collect::<Vec<f32>>(), [-0.2, 0.3]);
    assert_eq!(decoder.next(), None);
    assert_eq!(decoder.current_span_len(), Some(0));
}

#[test]
fn given_a_tone_of_a_second_when_asking_how_long_it_lasts_then_it_is_a_second() {
    let tone = Tone(vec![0.0; SAMPLE_RATE.get() as usize].into());

    assert_eq!(
        tone.decoder().total_duration(),
        Some(Duration::from_secs(1))
    );
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), SoundPlugin))
        .add_message::<DayEvent>()
        .add_message::<PlateLit>();
    app.update();
    app
}

fn playing(app: &mut App) -> Vec<Handle<Tone>> {
    app.world_mut()
        .query::<(&AudioPlayer<Tone>, &PlaybackSettings)>()
        .iter(app.world())
        .map(|(player, settings)| {
            assert!(matches!(settings.mode, PlaybackMode::Despawn));
            player.0.clone()
        })
        .collect()
}

#[test]
fn given_the_game_starting_when_the_sounds_are_prepared_then_every_cue_has_its_tone() {
    let app = app();

    let sounds = app.world().resource::<Sounds>();
    let tones = app.world().resource::<Assets<Tone>>();

    assert_eq!(sounds.0.len(), Cue::ALL.len());
    for cue in Cue::ALL {
        let tone = tones.get(&sounds.of(cue).unwrap()).unwrap();
        assert_eq!(*tone.0, *render(&cue.notes()), "{cue:?}");
    }
}

#[test]
fn given_news_of_the_day_and_a_plate_when_a_frame_runs_then_their_sounds_play() {
    let mut app = app();
    app.world_mut()
        .write_message(DayEvent(Event::Ate(Food::Pumpkin)));
    app.world_mut().write_message(DayEvent(Event::Landed));
    app.world_mut().write_message(PlateLit(Rainbow::Orange));

    app.update();

    let sounds = app.world().resource::<Sounds>();
    let expected = [
        sounds.of(Cue::Eat(Rainbow::Orange)).unwrap(),
        sounds.of(Cue::Plate).unwrap(),
    ];
    let mut played = playing(&mut app);
    played.sort();
    let mut expected = expected.to_vec();
    expected.sort();
    assert_eq!(played, expected);
}

#[test]
fn given_nothing_happening_when_frames_run_then_nothing_plays() {
    let mut app = app();
    app.world_mut().resource_mut::<Messages<DayEvent>>().clear();

    app.update();

    assert_eq!(playing(&mut app), [] as [Handle<Tone>; 0]);
}

#[test]
fn given_an_audio_output_when_the_plugin_is_added_then_tones_can_be_played_through_it() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        AudioPlugin::default(),
        SoundPlugin,
    ))
    .add_message::<DayEvent>()
    .add_message::<PlateLit>();

    app.update();

    assert_eq!(app.world().resource::<Sounds>().0.len(), Cue::ALL.len());
}

#[test]
fn given_a_chime_asked_by_the_recap_when_a_frame_runs_then_it_plays() {
    let mut app = app();
    app.world_mut().write_message(Chime(Cue::Purify));

    app.update();

    let expected = app.world().resource::<Sounds>().of(Cue::Purify).unwrap();
    assert_eq!(playing(&mut app), [expected]);
}

#[test]
fn given_the_title_music_when_rendering_it_then_it_is_eight_bars_long_soft_and_loops_without_clicks()
 {
    let samples = render(&music());

    let seconds = samples.len() as f32 / SAMPLE_RATE.get() as f32;
    assert!((seconds - 32.0 * BEAT).abs() < 0.01, "{seconds}");
    assert!(
        samples.iter().all(|sample| sample.abs() < 1.0),
        "non satura"
    );
    assert!(samples.iter().any(|sample| sample.abs() > 0.2));
    assert!(samples[0].abs() < 0.05 && samples.last().unwrap().abs() < 0.01);
}

#[test]
fn given_the_title_when_frames_run_then_its_music_loops_once_and_stops_when_the_game_starts() {
    let mut app = app();
    app.insert_resource(TitleScreen::opening());
    app.update();
    app.update();

    let loops: Vec<bool> = app
        .world_mut()
        .query_filtered::<&PlaybackSettings, With<Music>>()
        .iter(app.world())
        .map(|settings| matches!(settings.mode, PlaybackMode::Loop))
        .collect();
    assert_eq!(loops, [true]);

    app.insert_resource(TitleScreen::default());
    app.update();

    assert_eq!(playing(&mut app), [] as [Handle<Tone>; 0]);
}

#[test]
fn given_the_sound_off_when_something_happens_then_nothing_plays_not_even_what_was_playing_nor_later()
 {
    let mut app = app();
    app.world_mut().write_message(Chime(Cue::Purify));
    app.update();
    assert_eq!(playing(&mut app).len(), 1);

    app.world_mut().resource_mut::<Preferences>().0.muted = true;
    app.world_mut().write_message(Chime(Cue::Plate));
    app.update();
    assert_eq!(playing(&mut app), [] as [Handle<Tone>; 0]);

    app.world_mut().resource_mut::<Preferences>().0.muted = false;
    app.update();
    assert_eq!(
        playing(&mut app),
        [] as [Handle<Tone>; 0],
        "niente arretrati"
    );
}
