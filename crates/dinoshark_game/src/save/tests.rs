use std::ffi::OsString;
use std::fs;

use dinoshark_core::{DAYS_PER_WORLD, Progress};

use super::*;
use crate::tests::{logged, single_threaded};

/// Una cartella vuota tutta per il test `name`.
fn empty_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dinoshark-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    |name| {
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| OsString::from(value))
    }
}

/// Un'App con la giornata e il salvataggio in `slot`.
fn app_saving_to(slot: SaveSlot) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, crate::day::DayPlugin, SavePlugin))
        .insert_resource(slot);
    app
}

#[test]
fn given_each_system_when_looking_for_the_data_folder_then_its_usual_place_is_chosen() {
    let unix = [("HOME", "/home/bimba"), ("XDG_DATA_HOME", "/dati")];

    // Una cartella assoluta su qualunque sistema giri il test.
    let roaming = std::env::temp_dir();
    let windows = [("APPDATA", roaming.to_str().unwrap())];

    assert_eq!(data_dir("windows", env(&windows)), Some(roaming.clone()));
    assert_eq!(
        data_dir("macos", env(&unix)),
        Some(PathBuf::from("/home/bimba/Library/Application Support"))
    );
    assert_eq!(data_dir("linux", env(&unix)), Some(PathBuf::from("/dati")));
    assert_eq!(
        data_dir("linux", env(&unix[..1])),
        Some(PathBuf::from("/home/bimba/.local/share"))
    );
}

#[test]
fn given_missing_or_relative_folders_when_looking_for_the_data_folder_then_none_is_trusted() {
    let relative = [
        ("HOME", "bimba"),
        ("XDG_DATA_HOME", "dati"),
        ("APPDATA", "dati"),
    ];

    for os in ["windows", "macos", "linux"] {
        assert_eq!(data_dir(os, env(&[])), None, "{os}");
        assert_eq!(data_dir(os, env(&relative)), None, "{os}");
    }
}

#[test]
fn given_this_device_when_choosing_where_to_save_then_it_is_a_file_in_the_data_folder() {
    let slot = SaveSlot::for_this_device();

    assert_eq!(
        slot,
        data_dir(std::env::consts::OS, |name| std::env::var_os(name))
            .map_or(SaveSlot::Nowhere, |dir| SaveSlot::File(save_file(&dir)))
    );
    assert!(save_file(Path::new("/dati")).ends_with("Dinoshark/progress.txt"));
}

#[test]
fn given_no_slot_when_saving_and_reading_then_nothing_is_kept() {
    let slot = SaveSlot::Nowhere;

    assert!(slot.write("dinoshark 1").is_ok());
    assert_eq!(slot.read(), None);
}

#[test]
fn given_a_file_slot_when_saving_twice_then_the_last_text_is_read_and_no_spare_file_is_left() {
    let dir = empty_dir("file-slot");
    let slot = SaveSlot::File(dir.join("deep").join("progress.txt"));

    assert_eq!(slot.read(), None);
    slot.write("primo").unwrap();
    slot.write("secondo").unwrap();

    assert_eq!(slot.read().as_deref(), Some("secondo"));
    assert_eq!(fs::read_dir(dir.join("deep")).unwrap().count(), 1);
}

#[test]
fn given_a_saved_progress_when_the_game_starts_then_it_resumes_from_there_in_the_right_place() {
    let dir = empty_dir("resume");
    let saved = Progress::from_days_completed(DAYS_PER_WORLD + 1);
    let slot = SaveSlot::File(dir.join("progress.txt"));
    let totals = Tally::from_text("foods fig:3\ncritters imp:2");
    slot.write(&(saved.to_text() + &totals.to_text())).unwrap();
    let mut app = app_saving_to(slot);

    app.update();

    assert_eq!(app.world().resource::<Journey>().0, saved);
    assert_eq!(app.world().resource::<Totals>().0, totals);
    assert_eq!(
        *app.world().resource::<Place>(),
        Place::of_day(saved.days_completed())
    );
}

#[test]
fn given_a_broken_save_when_the_game_starts_then_it_starts_anew_and_says_why() {
    let dir = empty_dir("broken");
    let slot = SaveSlot::File(dir.join("progress.txt"));
    slot.write("non è un salvataggio").unwrap();
    let mut app = app_saving_to(slot);
    single_threaded(&mut app, PreStartup);

    let log = logged(|| app.update());

    assert_eq!(app.world().resource::<Journey>().0, Progress::default());
    assert!(log.contains("salvataggio non valido"), "{log}");
}

#[test]
fn given_the_progress_changing_when_the_frame_ends_then_it_is_saved() {
    let dir = empty_dir("save");
    let path = dir.join("progress.txt");
    let mut app = app_saving_to(SaveSlot::File(path.clone()));
    app.update();

    let totals = Tally::from_text("foods kiwi:8");
    app.world_mut().resource_mut::<Totals>().0 = totals;
    app.world_mut().resource_mut::<Journey>().0.go_to_world(3);
    app.update();

    let text = fs::read_to_string(path).unwrap();
    assert_eq!(Progress::from_text(&text).unwrap().world(), 3);
    assert_eq!(Tally::from_text(&text), totals);
}

#[test]
fn given_a_save_that_cannot_be_written_when_the_progress_changes_then_the_game_says_why() {
    let dir = empty_dir("unwritable");
    fs::create_dir_all(&dir).unwrap();
    // La cartella del salvataggio è un file: non si può creare.
    fs::write(dir.join("blocked"), "").unwrap();
    let mut app = app_saving_to(SaveSlot::File(dir.join("blocked").join("progress.txt")));
    single_threaded(&mut app, Last);

    let log = logged(|| app.update());

    assert!(log.contains("non riesco a salvare"), "{log}");
}

#[test]
fn given_the_spare_file_blocked_when_the_progress_changes_then_the_old_save_stays_and_the_game_says_why()
 {
    let dir = empty_dir("spare-blocked");
    let path = dir.join("progress.txt");
    let slot = SaveSlot::File(path.clone());
    slot.write("prima").unwrap();
    // Al posto del file accanto c'è una cartella: non si può scrivere.
    fs::create_dir_all(path.with_extension("tmp")).unwrap();
    let mut app = app_saving_to(slot.clone());
    single_threaded(&mut app, Last);

    let log = logged(|| app.update());

    assert!(log.contains("non riesco a salvare"), "{log}");
    assert_eq!(slot.read().as_deref(), Some("prima"));
}

#[test]
fn given_the_sound_switched_off_when_the_game_starts_again_then_it_stays_off_and_old_saves_have_it_on()
 {
    let slot = SaveSlot::File(empty_dir("sound").join("progress.txt"));
    // Un salvataggio di prima, senza la riga del suono.
    let saved = Progress::from_days_completed(DAYS_PER_WORLD);
    slot.write(&saved.to_text()).unwrap();
    let mut app = app_saving_to(slot.clone());
    app.update();
    assert!(!app.world().resource::<Preferences>().0.muted);

    app.world_mut().resource_mut::<Preferences>().0.muted = true;
    app.update();
    let mut again = app_saving_to(slot);
    again.update();

    assert!(again.world().resource::<Preferences>().0.muted);
    assert_eq!(again.world().resource::<Journey>().0, saved);
}
