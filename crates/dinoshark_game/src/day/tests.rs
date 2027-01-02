use std::time::Duration;

use bevy::asset::AssetPlugin;
use bevy::time::TimeUpdateStrategy;
use dinoshark_core::{DAYS_PER_WORLD, Horizontal};

use super::*;
use crate::level_asset::LevelAssetPlugin;
use crate::place::LEVELS_PER_PLACE;
use crate::tests::{logged, single_threaded};

const BED_NEXT_DOOR: &str = "SB\n##";
const FLAT: &str = "S....\n#####";
/// Con l'orologio vero, su un computer carico un frame lento farebbe scattare un tick in più.
const STILL_CLOCK: TimeUpdateStrategy = TimeUpdateStrategy::ManualDuration(Duration::ZERO);

fn level(text: &str) -> Level {
    Level::from_ascii(text).unwrap()
}

/// Un'App con la giornata già iniziata su `text`.
fn app_with_day(text: &str) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin));
    app.insert_resource(Day::new(level(text)));
    app
}

fn advance(app: &mut App, intent: Intent, ticks: usize) {
    app.insert_resource(PlayerIntent(intent));
    for _ in 0..ticks {
        app.world_mut().run_schedule(FixedUpdate);
    }
}

fn written<M: Message + Clone>(app: &App) -> Vec<M> {
    let messages = app.world().resource::<Messages<M>>();
    messages.iter_current_update_messages().cloned().collect()
}

fn day(app: &App) -> &Day {
    app.world().resource::<Day>()
}

#[test]
fn given_a_level_when_a_day_begins_then_the_dinoshark_is_at_the_start_and_awake() {
    let day = Day::new(level(FLAT));

    assert_eq!(day.previous_position, Vec2::new(0.5, 1.0));
    assert_eq!(
        day.simulation.dinoshark().position.to_vec2(),
        Vec2::new(0.5, 1.0)
    );
    assert_eq!(day.night_ticks, 0);
}

#[test]
fn given_a_player_going_right_when_a_fixed_step_runs_then_the_dinoshark_moves_right() {
    let mut app = app_with_day(FLAT);
    advance(&mut app, Intent::default(), 1);
    let before = day(&app).simulation.dinoshark().position.to_vec2();

    advance(&mut app, Intent::new(Horizontal::Right, false), 1);

    assert_eq!(day(&app).previous_position, before);
    assert!(day(&app).simulation.dinoshark().position.to_vec2().x > before.x);
}

#[test]
fn given_a_player_pressing_jump_when_a_fixed_step_runs_then_the_jump_is_announced() {
    let mut app = app_with_day(FLAT);
    advance(&mut app, Intent::default(), 1);

    advance(&mut app, Intent::new(Horizontal::Still, true), 1);

    assert!(written::<DayEvent>(&app).contains(&DayEvent(Event::Jumped)));
}

/// Quanto dura la notte dopo la giornata di `app`.
fn night_of(app: &App) -> u32 {
    Show::new(&Tally::of_day(&day(app).simulation)).night()
}

/// Porta il dinoshark nel letto accanto alla partenza.
fn go_to_bed(app: &mut App) {
    for _ in 0..60 {
        advance(app, Intent::new(Horizontal::Right, false), 1);
        if day(app).simulation.day_over() {
            return;
        }
    }
    panic!("il dinoshark non è arrivato a letto");
}

#[test]
fn given_a_dinoshark_in_bed_when_the_night_is_not_over_then_it_keeps_sleeping() {
    let mut app = app_with_day(BED_NEXT_DOOR);
    go_to_bed(&mut app);
    let tick = day(&app).simulation.tick();

    advance(&mut app, Intent::new(Horizontal::Left, true), 1);

    assert!(day(&app).simulation.day_over());
    assert_eq!(day(&app).simulation.tick(), tick);
    assert_eq!(day(&app).night_ticks, 1);
}

#[test]
fn given_a_dinoshark_in_bed_when_the_night_is_over_then_a_new_day_starts_at_the_beginning() {
    let mut app = app_with_day(BED_NEXT_DOOR);
    go_to_bed(&mut app);
    let night = usize::try_from(night_of(&app)).unwrap();

    advance(&mut app, Intent::default(), night - 1);
    assert!(day(&app).simulation.day_over());
    advance(&mut app, Intent::default(), 1);

    assert!(!day(&app).simulation.day_over());
    assert_eq!(day(&app).night_ticks, 0);
    assert_eq!(
        day(&app).simulation.dinoshark().position.to_vec2(),
        Vec2::new(0.5, 1.0)
    );
    assert_eq!(written::<DayStarted>(&app), vec![DayStarted]);
}

#[test]
fn given_drawings_still_missing_when_the_day_goes_on_then_it_stands_still_and_a_night_lasts_longer()
{
    let mut app = app_with_day(BED_NEXT_DOOR);
    app.insert_resource(DrawingsReady(false));
    advance(&mut app, Intent::new(Horizontal::Right, false), 30);
    assert_eq!(day(&app).simulation.tick(), 0);

    app.insert_resource(DrawingsReady(true));
    go_to_bed(&mut app);
    let night = usize::try_from(night_of(&app)).unwrap();
    app.insert_resource(DrawingsReady(false));
    advance(&mut app, Intent::default(), night + 200);
    assert!(
        day(&app).simulation.day_over(),
        "mancano i disegni di domani"
    );

    app.insert_resource(DrawingsReady(true));
    advance(&mut app, Intent::default(), 1);
    assert!(!day(&app).simulation.day_over());
}

/// Un'App che carica i livelli come asset, con il livello corrente scelto dal test.
fn app_with_level_asset(text: &str) -> (App, Handle<LevelSource>) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), DayPlugin))
        .insert_resource(STILL_CLOCK)
        .init_asset::<LevelSource>();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<LevelSource>>()
        .add(LevelSource(text.to_owned()));
    app.insert_resource(Levels(vec![handle.clone()]));
    (app, handle)
}

/// Gli eventi degli asset escono a fine frame: la giornata li vede al frame dopo.
fn settle(app: &mut App) {
    app.update();
    app.update();
}

#[test]
fn given_a_level_asset_when_it_is_added_then_a_day_starts_on_it() {
    let (mut app, _) = app_with_level_asset(FLAT);

    app.update();
    app.update();

    assert_eq!(day(&app).simulation.level(), &level(FLAT));
    assert_eq!(written::<DayStarted>(&app), vec![DayStarted]);
}

#[test]
fn given_a_day_under_way_when_the_level_file_changes_then_a_new_day_starts_on_the_new_level() {
    let (mut app, handle) = app_with_level_asset(FLAT);
    settle(&mut app);

    app.world_mut()
        .resource_mut::<Assets<LevelSource>>()
        .get_mut(&handle)
        .unwrap()
        .0 = BED_NEXT_DOOR.to_owned();
    settle(&mut app);

    assert_eq!(day(&app).simulation.level(), &level(BED_NEXT_DOOR));
}

#[test]
fn given_an_invalid_level_asset_when_it_is_added_then_no_day_starts_and_the_error_is_logged() {
    let (mut app, _) = app_with_level_asset("#####");
    single_threaded(&mut app, Update);

    let log = logged(|| settle(&mut app));

    assert!(app.world().get_resource::<Day>().is_none());
    assert!(log.contains("livello non valido"), "{log}");
}

#[test]
fn given_another_level_asset_when_it_is_added_then_the_current_day_is_not_touched() {
    let (mut app, _) = app_with_level_asset(FLAT);
    settle(&mut app);
    advance(&mut app, Intent::new(Horizontal::Right, false), 5);

    app.world_mut()
        .resource_mut::<Assets<LevelSource>>()
        .add(LevelSource(BED_NEXT_DOOR.to_owned()));
    settle(&mut app);

    assert_eq!(day(&app).simulation.tick(), 5);
}

#[test]
fn given_the_level_asset_plugin_when_the_game_starts_then_the_level_of_every_place_is_requested() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), LevelAssetPlugin));

    app.update();

    let levels = app.world().resource::<Levels>();
    for place in Place::ALL {
        for variant in 0..LEVELS_PER_PLACE {
            let path = levels
                .of(place, variant)
                .unwrap()
                .path()
                .unwrap()
                .to_string();
            assert_eq!(path, place.level_path(variant));
        }
    }
}

#[test]
fn given_only_the_first_levels_when_asking_for_a_later_one_then_the_first_of_the_place_stands_in() {
    let mut assets = Assets::<LevelSource>::default();
    let handles: Vec<Handle<LevelSource>> = (0..Place::ALL.len())
        .map(|_| assets.add(LevelSource(String::new())))
        .collect();
    let levels = Levels(handles.clone());

    assert_eq!(levels.of(Place::Forest, 3), Some(&handles[1]));
    assert_eq!(levels.of(Place::Snow, 0), Some(&handles[2]));
    assert_eq!(Levels::default().of(Place::Beach, 0), None);
}

fn sleep_through_the_night(app: &mut App) {
    go_to_bed(app);
    let night = usize::try_from(night_of(app)).unwrap();
    advance(app, Intent::default(), night);
}

#[test]
fn given_a_dinoshark_waking_up_when_the_world_is_not_over_then_the_day_counts_but_no_plate_lights_up()
 {
    let mut app = app_with_day(BED_NEXT_DOOR);

    sleep_through_the_night(&mut app);

    assert_eq!(app.world().resource::<Journey>().0.days_completed(), 1);
    assert_eq!(written::<PlateLit>(&app), [] as [PlateLit; 0]);
}

#[test]
fn given_the_last_day_of_a_world_when_the_dinoshark_wakes_up_then_the_plate_of_that_world_lights_up()
 {
    let mut app = app_with_day(BED_NEXT_DOOR);
    app.insert_resource(Journey(Progress::from_days_completed(DAYS_PER_WORLD - 1)));

    sleep_through_the_night(&mut app);

    assert_eq!(written::<PlateLit>(&app), vec![PlateLit(Rainbow::Red)]);
    assert!(app.world().resource::<Journey>().0.is_lit(Rainbow::Red));
}

#[test]
fn given_critters_when_a_fixed_step_runs_then_their_previous_places_are_remembered_for_drawing() {
    let mut app = app_with_day("S....G\n######");
    assert_eq!(day(&app).previous_critters, vec![Vec2::new(5.5, 1.0)]);

    advance(&mut app, Intent::default(), 2);

    let day = day(&app);
    assert_eq!(day.previous_critters.len(), 1);
    assert!(day.previous_critters[0].x < 5.5);
    assert!(day.simulation.critters()[0].position.to_vec2().x < day.previous_critters[0].x);
}

/// Un'App con un livello per posto, uno più largo dell'altro, e la giornata sulla spiaggia.
fn app_with_places(count: usize) -> App {
    let texts = ["SB\n##", "S.B\n###", "S..B\n####"];
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), DayPlugin))
        .insert_resource(STILL_CLOCK)
        .init_asset::<LevelSource>();
    let handles: Vec<Handle<LevelSource>> = texts[..count]
        .iter()
        .map(|text| {
            app.world_mut()
                .resource_mut::<Assets<LevelSource>>()
                .add(LevelSource((*text).to_owned()))
        })
        .collect();
    app.insert_resource(Levels(handles));
    settle(&mut app);
    app.world_mut()
        .resource_mut::<Messages<DayStarted>>()
        .clear();
    app
}

#[test]
fn given_a_night_over_on_the_beach_when_the_next_day_starts_then_it_is_in_the_forest() {
    let mut app = app_with_places(3);
    assert_eq!(day(&app).simulation.level().width(), 2);

    sleep_through_the_night(&mut app);

    assert_eq!(*app.world().resource::<Place>(), Place::Forest);
    assert_eq!(day(&app).simulation.level().width(), 3);
    assert_eq!(written::<DayStarted>(&app), vec![DayStarted]);
}

#[test]
fn given_no_level_for_the_next_place_when_the_night_is_over_then_the_day_starts_again_where_it_was()
{
    let mut app = app_with_places(1);

    sleep_through_the_night(&mut app);

    assert_eq!(*app.world().resource::<Place>(), Place::Beach);
    assert_eq!(day(&app).simulation.level().width(), 2);
    assert!(!day(&app).simulation.day_over());
}

#[test]
fn given_no_level_for_the_current_place_when_level_assets_arrive_then_no_day_starts() {
    let (mut app, _) = app_with_level_asset(FLAT);
    app.insert_resource(Place::Snow);

    settle(&mut app);

    assert!(app.world().get_resource::<Day>().is_none());
}

#[test]
fn given_the_day_paused_when_fixed_steps_run_then_nothing_moves_until_it_goes_on() {
    let mut app = app_with_day(FLAT);
    app.insert_resource(Paused(true));

    advance(&mut app, Intent::new(Horizontal::Right, false), 5);
    assert_eq!(day(&app).simulation.tick(), 0);

    app.insert_resource(Paused(false));
    advance(&mut app, Intent::new(Horizontal::Right, false), 5);
    assert_eq!(day(&app).simulation.tick(), 5);
}

#[test]
fn given_a_day_under_way_when_a_world_is_chosen_then_it_starts_again_there_in_the_same_place() {
    let mut app = app_with_places(3);
    advance(&mut app, Intent::new(Horizontal::Right, false), 5);
    app.world_mut()
        .resource_mut::<Place>()
        .set_if_neq(Place::Forest);

    app.world_mut().write_message(WorldChosen(4));
    app.update();

    assert_eq!(app.world().resource::<Journey>().0.world(), 4);
    assert_eq!(day(&app).simulation.tick(), 0);
    assert_eq!(day(&app).simulation.level().width(), 3);
    assert_eq!(*app.world().resource::<Place>(), Place::Forest);
    assert_eq!(written::<DayStarted>(&app), vec![DayStarted]);
}

#[test]
fn given_no_level_for_the_place_when_a_world_is_chosen_then_the_day_starts_again_on_the_same_level()
{
    let mut app = app_with_day(BED_NEXT_DOOR);
    advance(&mut app, Intent::default(), 3);

    app.world_mut().write_message(WorldChosen(2));
    app.update();

    assert_eq!(app.world().resource::<Journey>().0.world(), 2);
    assert_eq!(day(&app).simulation.tick(), 0);
    assert_eq!(day(&app).simulation.level(), &level(BED_NEXT_DOOR));
}

#[test]
fn given_no_day_yet_when_a_world_is_chosen_then_the_journey_moves_and_no_day_starts() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, DayPlugin));

    app.world_mut().write_message(WorldChosen(5));
    app.update();

    assert_eq!(app.world().resource::<Journey>().0.world(), 5);
    assert!(app.world().get_resource::<Day>().is_none());
    assert_eq!(written::<DayStarted>(&app), vec![]);
}

#[test]
fn given_a_day_with_a_meal_when_the_night_is_over_then_it_joins_the_totals_and_a_world_chosen_keeps_them()
 {
    let mut app = app_with_day("S*B\n###");
    app.insert_resource(Totals(Tally::from_text("foods kiwi:4\ncritters crab:2")));
    go_to_bed(&mut app);
    assert_eq!(app.world().resource::<Totals>().0.all_foods(), 4);

    let night = usize::try_from(night_of(&app)).unwrap();
    advance(&mut app, Intent::default(), night);
    let after = app.world().resource::<Totals>().0;
    assert_eq!((after.all_foods(), after.all_critters()), (5, 2));

    // Una giornata lasciata a metà per cambiare mondo non conta.
    go_to_bed(&mut app);
    app.world_mut().write_message(WorldChosen(4));
    app.update();
    assert_eq!(app.world().resource::<Totals>().0, after);
}

/// Un livello con una fossa.
const PIT: &str = "S.......B\n###..####";

#[test]
fn given_a_difficulty_chosen_when_the_day_starts_again_then_its_level_changes_but_not_the_journey()
{
    let (mut app, _) = app_with_level_asset(PIT);
    settle(&mut app);
    let served = |difficulty: Difficulty| {
        difficulty.level(serve(level(PIT), Place::Beach, &Progress::default()))
    };
    assert_eq!(day(&app).simulation.level(), &served(Difficulty::Easy));
    assert_ne!(served(Difficulty::Easy), served(Difficulty::Hard));
    let journey = app.world().resource::<Journey>().0;
    app.world_mut()
        .resource_mut::<Messages<DayStarted>>()
        .clear();

    app.insert_resource(Challenge(Difficulty::Hard));
    app.update();

    assert_eq!(day(&app).simulation.level(), &served(Difficulty::Hard));
    assert_eq!(app.world().resource::<Journey>().0, journey);
    assert_eq!(written::<DayStarted>(&app), vec![DayStarted]);
}

#[test]
fn given_a_day_without_its_level_file_when_the_difficulty_changes_then_it_goes_on() {
    let mut app = app_with_day(FLAT);
    app.update();
    advance(&mut app, Intent::new(Horizontal::Right, false), 3);
    let tick = day(&app).simulation.tick();

    app.insert_resource(Challenge(Difficulty::Hard));
    app.update();

    assert_eq!(day(&app).simulation.tick(), tick);
}
