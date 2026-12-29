use bevy::input::ButtonState;
use bevy::input::mouse::MouseButtonInput;
use bevy::window::PrimaryWindow;
use dinoshark_core::{Horizontal, Intent, Level, Rainbow};

use super::*;
use crate::day::DayStarted;
use crate::numbers::NumbersPlugin;

const PLAIN: SafeArea = SafeArea {
    left: 0.0,
    right: 0.0,
    top: 0.0,
    bottom: 0.0,
};

/// Gli schermi da provare: computer, tablet, telefono in orizzontale e in verticale con le tacche.
fn screens() -> [Screen; 4] {
    let screen = |x, y, safe| Screen::new(Vec2::new(x, y), safe);
    let lying = SafeArea {
        left: 47.0,
        right: 47.0,
        top: 0.0,
        bottom: 21.0,
    };
    let standing = SafeArea {
        top: 47.0,
        bottom: 34.0,
        ..PLAIN
    };
    [
        screen(1920.0, 1080.0, PLAIN),
        screen(1024.0, 768.0, PLAIN),
        screen(844.0, 390.0, lying),
        screen(390.0, 844.0, standing),
    ]
}

/// Tre fragole, una ciliegia e due granchi.
fn some() -> Tally {
    Tally::from_text("foods strawberry:3 cherry:1\ncritters crab:2")
}

/// Il giorno più pieno: quattordici cibi diversi e tutte le specie.
fn plenty() -> Tally {
    let foods: Vec<String> = Food::ALL
        .iter()
        .take(14)
        .map(|food| format!("{}:12", food.name()))
        .collect();
    let critters = Species::ALL.map(|species| format!("{}:3", species.name()));
    Tally::from_text(&format!(
        "foods {}\ncritters {}",
        foods.join(" "),
        critters.join(" ")
    ))
}

#[test]
fn given_the_tally_of_a_day_when_showing_it_then_foods_come_first_one_after_another_then_critters()
{
    let show = Show::new(&some());

    let entry = |item, count, at| Entry { item, count, at };
    let second = FIRST_TICK + ITEM_TICKS + 2 * COUNT_TICKS;
    let third = second + ITEM_TICKS;
    let foods_at = third + ITEM_TICKS + COUNT_TICKS;
    assert_eq!(
        show,
        Show {
            entries: vec![
                entry(Item::Food(Food::Strawberry), 3, FIRST_TICK),
                entry(Item::Food(Food::Cherry), 1, second),
                entry(Item::Critter(Species::Crab), 2, third),
            ],
            foods_at,
            critters_at: foods_at + TOTAL_TICKS,
            complete: foods_at + 2 * TOTAL_TICKS,
        }
    );
}

#[test]
fn given_a_short_or_a_full_day_when_the_night_comes_then_it_lasts_enough_to_see_everything() {
    assert_eq!(Show::new(&Tally::default()).entries, []);
    for day in [Tally::default(), some(), plenty()] {
        let show = Show::new(&day);

        assert!(show.night() >= NIGHT_TICKS);
        assert!(show.night() >= show.complete + HOLD_TICKS);
    }
}

#[test]
fn given_a_press_when_skipping_then_first_everything_shows_and_only_later_the_night_ends() {
    let show = Show::new(&some());

    assert_eq!(show.skip(0), None);
    assert_eq!(show.skip(FIRST_TICK - 1), None);
    assert_eq!(show.skip(FIRST_TICK), Some(show.complete));
    assert_eq!(show.skip(show.complete), None);
    assert_eq!(show.skip(show.complete + REST_TICKS - 1), None);
    assert_eq!(
        show.skip(show.complete + REST_TICKS),
        Some(show.night() - 1)
    );
}

#[test]
fn given_the_night_going_by_when_something_appears_then_it_sounds_once_and_a_jump_ahead_only_the_last()
 {
    let show = Show::new(&some());

    assert_eq!(show.chime(0, FIRST_TICK - 1), None);
    assert_eq!(
        show.chime(FIRST_TICK - 1, FIRST_TICK),
        Some(Cue::Eat(Rainbow::Red))
    );
    assert_eq!(show.chime(FIRST_TICK, FIRST_TICK + 1), None);
    let crab = show.entries[2].at;
    assert_eq!(show.chime(crab - 1, crab), Some(Cue::Purify));
    assert_eq!(
        show.chime(show.foods_at - 1, show.foods_at),
        Some(Cue::Plate)
    );
    assert_eq!(show.chime(FIRST_TICK, show.complete), Some(Cue::Purify));
}

#[test]
fn given_a_count_when_time_passes_then_it_goes_up_to_its_number_and_stops() {
    assert_eq!(counted(3, 0), 1);
    assert_eq!(counted(3, COUNT_TICKS), 2);
    assert_eq!(counted(3, 100 * COUNT_TICKS), 3);

    assert_eq!(climbed(10, 20, 0), 10);
    assert!((14..=15).contains(&climbed(10, 20, TOTAL_TICKS / 2)));
    assert_eq!(climbed(10, 20, TOTAL_TICKS * 3), 20);
    assert_eq!(climbed(0, u32::MAX, TOTAL_TICKS), u32::MAX);
}

#[test]
fn given_a_picture_appearing_when_it_pops_then_it_grows_beyond_its_size_and_settles() {
    assert!(pop_scale(0).abs() < f32::EPSILON);
    assert!(pop_scale(POP_TICKS / 2) > 1.0);
    assert!((pop_scale(POP_TICKS) - 1.0).abs() < f32::EPSILON);
    assert!((pop_scale(POP_TICKS * 10) - 1.0).abs() < f32::EPSILON);
}

/// Il rettangolo di un pezzo grande `size` con il centro in `center`.
fn rect(center: Vec2, size: Vec2) -> Rect {
    Rect::from_center_size(center, size)
}

fn within(inner: Rect, outer: Rect) -> bool {
    let outer = outer.inflate(0.01);
    outer.contains(inner.min) && outer.contains(inner.max)
}

fn overlap(a: Rect, b: Rect) -> bool {
    !a.intersect(b).is_empty()
}

#[test]
fn given_any_screen_and_day_when_laying_out_the_boards_then_they_stay_in_sight_off_the_map_button()
{
    for screen in screens() {
        let safe = Rect::from_corners(
            Vec2::new(screen.safe.left, screen.safe.top),
            screen.size - Vec2::new(screen.safe.right, screen.safe.bottom),
        );
        let button = rect(screen.map_button(), Vec2::splat(MAP_BUTTON_SIZE));
        for day in [Tally::default(), some(), plenty()] {
            let layout = Layout::new(&screen, &Show::new(&day), &day);
            let today = rect(layout.today.center, layout.today.size);
            let total = rect(layout.total.center, layout.total.size);
            let sun = rect(layout.sun, Vec2::splat(layout.sun_size));

            for part in [today, total, sun] {
                assert!(within(part, safe), "{screen:?} {part:?}");
                assert!(!overlap(part, button), "{screen:?} {part:?}");
            }
            assert!(!overlap(today, total));
            assert!(sun.min.y < today.min.y && sun.max.y > today.min.y);
        }
    }
}

#[test]
fn given_any_screen_and_day_when_laying_out_the_pictures_then_each_has_its_number_and_its_own_room()
{
    for screen in screens() {
        for day in [some(), plenty()] {
            let show = Show::new(&day);
            let layout = Layout::new(&screen, &show, &day);
            let today = rect(layout.today.center, layout.today.size);
            let cells: Vec<Rect> = (0..show.entries.len())
                .map(|index| {
                    let picture =
                        look(RecapPart::Picture(index), &show, &layout, &screen, u32::MAX);
                    let number = look(RecapPart::Count(index), &show, &layout, &screen, u32::MAX);
                    let long = width(show.entries[index].count) * number.size.y;
                    let middle = number.at + Vec2::new(long / 2.0, 0.0);
                    let picture = rect(picture.at, picture.size);
                    let number = rect(middle, Vec2::new(long, number.size.y));
                    assert!(!overlap(picture, number), "{screen:?} {index}");
                    picture.union(number)
                })
                .collect();

            assert_eq!(cells.len(), show.entries.len());
            for (index, cell) in cells.iter().enumerate() {
                assert!(within(*cell, today), "{screen:?} {index}");
                for other in &cells[..index] {
                    assert!(!overlap(*cell, *other), "{screen:?} {index}");
                }
            }
        }
    }
}

#[test]
fn given_the_night_when_time_passes_then_the_veil_falls_and_the_pictures_wait_their_turn() {
    let [screen, ..] = screens();
    let show = Show::new(&some());
    let layout = Layout::new(&screen, &show, &some());
    let seen = |part, ticks| look(part, &show, &layout, &screen, ticks);

    assert!(seen(RecapPart::Veil, VEIL_TICK).alpha.abs() < 1e-6);
    let half = seen(RecapPart::Veil, VEIL_TICK + VEIL_TICKS / 2).alpha;
    assert!((half - 0.5).abs() < 1e-6);
    assert!((seen(RecapPart::Veil, u32::MAX).alpha - 1.0).abs() < 1e-6);
    let last = show.entries[2].at;
    assert!(seen(RecapPart::Picture(2), last - 1).scale.abs() < 1e-6);
    assert!((seen(RecapPart::Picture(2), last + POP_TICKS).scale - 1.0).abs() < 1e-6);
}

/// Una giornata finita con due cibi mangiati e un granchio tornato buono, se `busy`.
fn finished_day(busy: bool) -> Day {
    let level = if busy {
        "S.......\n........\n........\nG#.**..B\n########"
    } else {
        "S.B\n###"
    };
    let mut day = Day::new(Level::from_ascii(level).unwrap());
    if busy {
        for _ in 0..240 {
            day.simulation.step(Intent::default());
        }
    }
    for tick in 0..2000 {
        if day.simulation.day_over() {
            break;
        }
        // Un saltello ogni tanto, per uscire dalla buca del granchio.
        let jump = busy && tick < 30;
        day.simulation.step(Intent::new(Horizontal::Right, jump));
    }
    assert!(day.simulation.day_over());
    let tally = Tally::of_day(&day.simulation);
    let expected = if busy { (2, 1) } else { (0, 0) };
    assert_eq!((tally.all_foods(), tally.all_critters()), expected);
    day
}

fn app(day: Day) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::input::InputPlugin,
        RecapPlugin,
        NumbersPlugin,
    ))
    .add_message::<DayStarted>()
    .init_resource::<PlayerIntent>()
    .init_resource::<Art>()
    .insert_resource(Totals(Tally::from_text("foods kiwi:5")))
    .insert_resource(day);
    app.world_mut().spawn(Camera2d);
    let window = Window {
        resolution: (800, 400).into(),
        ..default()
    };
    let window = app.world_mut().spawn((window, PrimaryWindow)).id();
    (app, window)
}

fn set_night(app: &mut App, ticks: u32) {
    app.world_mut().resource_mut::<Day>().night_ticks = ticks;
    app.update();
}

fn night(app: &App) -> u32 {
    app.world().resource::<Day>().night_ticks
}

fn parts(app: &mut App) -> Vec<RecapPart> {
    let mut parts = app.world_mut().query::<&RecapPart>();
    parts.iter(app.world()).copied().collect()
}

fn read(app: &mut App, part: RecapPart) -> u32 {
    let mut numbers = app.world_mut().query::<(&RecapPart, &Number)>();
    let mut numbers = numbers.iter(app.world());
    let (_, number) = numbers.find(|(one, _)| **one == part).unwrap();
    number.value
}

#[test]
fn given_the_dinoshark_just_asleep_when_the_night_begins_then_only_the_night_is_seen() {
    let (mut app, _) = app(finished_day(true));

    set_night(&mut app, VEIL_TICK - 1);

    assert_eq!(parts(&mut app), []);
}

#[test]
fn given_a_full_day_when_the_night_goes_by_then_the_recap_counts_today_and_adds_it_to_the_totals() {
    let (mut app, _) = app(finished_day(true));
    let show = Show::new(&Tally::of_day(&app.world().resource::<Day>().simulation));

    set_night(&mut app, VEIL_TICK);
    assert_eq!(read(&mut app, RecapPart::AllFoods), 5);
    assert_eq!(read(&mut app, RecapPart::AllCritters), 0);
    let first = parts(&mut app);
    set_night(&mut app, show.complete);

    assert_eq!(read(&mut app, RecapPart::Count(0)), show.entries[0].count);
    assert_eq!(read(&mut app, RecapPart::AllFoods), 7);
    assert_eq!(read(&mut app, RecapPart::AllCritters), 1);
    assert_eq!(parts(&mut app).len(), first.len(), "nasce una volta sola");
    assert!(!first.contains(&RecapPart::Dinoshark));
}

#[test]
fn given_a_day_with_nothing_when_the_recap_shows_then_the_dinoshark_smiles_from_the_board() {
    let (mut app, _) = app(finished_day(false));

    set_night(&mut app, FIRST_TICK + POP_TICKS);

    let parts = parts(&mut app);
    assert!(parts.contains(&RecapPart::Dinoshark));
    assert!(!parts.contains(&RecapPart::Picture(0)));
}

#[test]
fn given_the_map_open_when_the_recap_is_up_then_it_hides_until_the_map_closes() {
    let (mut app, _) = app(finished_day(true));
    set_night(&mut app, VEIL_TICK);
    let mut roots = app
        .world_mut()
        .query_filtered::<&Visibility, With<RecapRoot>>();

    app.world_mut().resource_mut::<Paused>().0 = true;
    app.update();
    assert_eq!(roots.single(app.world()).unwrap(), Visibility::Hidden);

    app.world_mut().resource_mut::<Paused>().0 = false;
    app.update();
    assert_eq!(roots.single(app.world()).unwrap(), Visibility::Inherited);
}

#[test]
fn given_the_recap_up_when_a_new_day_starts_then_it_goes_away() {
    let (mut app, _) = app(finished_day(true));
    set_night(&mut app, VEIL_TICK);
    assert!(parts(&mut app).contains(&RecapPart::Veil));

    app.insert_resource(Day::new(Level::from_ascii("S.B\n###").unwrap()));
    app.update();

    assert_eq!(parts(&mut app), []);
}

fn hold_jump(app: &mut App, jump: bool) {
    app.world_mut().resource_mut::<PlayerIntent>().0.jump = jump;
    app.update();
}

#[test]
fn given_a_jump_held_since_the_day_when_the_recap_shows_then_only_a_new_press_moves_it_on() {
    let (mut app, _) = app(finished_day(true));
    let show = Show::new(&Tally::of_day(&app.world().resource::<Day>().simulation));
    hold_jump(&mut app, true);
    set_night(&mut app, FIRST_TICK);
    app.update();
    assert_eq!(night(&app), FIRST_TICK);

    hold_jump(&mut app, false);
    hold_jump(&mut app, true);
    assert_eq!(night(&app), show.complete);

    hold_jump(&mut app, false);
    hold_jump(&mut app, true);
    assert_eq!(night(&app), show.complete, "due pressioni di fila");
}

#[test]
fn given_a_click_when_it_lands_on_the_scene_then_it_moves_on_but_not_on_the_map_button_or_paused() {
    let (mut app, window) = app(finished_day(true));
    let show = Show::new(&Tally::of_day(&app.world().resource::<Day>().simulation));
    let screen = Screen::new(Vec2::new(800.0, 400.0), PLAIN);
    let click = |app: &mut App, at: Vec2| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let mut windows = app.world_mut().query::<&mut Window>();
            let mut window_now = windows.single_mut(app.world_mut()).unwrap();
            window_now.set_cursor_position(Some(at));
            app.world_mut().write_message(MouseButtonInput {
                button: MouseButton::Left,
                state,
                window,
            });
            app.update();
        }
    };
    set_night(&mut app, FIRST_TICK);

    click(&mut app, screen.map_button());
    assert_eq!(night(&app), FIRST_TICK);
    app.world_mut().resource_mut::<Paused>().0 = true;
    click(&mut app, Vec2::new(400.0, 200.0));
    assert_eq!(night(&app), FIRST_TICK);
    app.world_mut().resource_mut::<Paused>().0 = false;
    click(&mut app, Vec2::new(400.0, 200.0));
    assert_eq!(night(&app), show.complete);
}

#[test]
fn given_the_recap_when_a_picture_appears_then_its_sound_is_asked_once() {
    let (mut app, _) = app(finished_day(true));

    set_night(&mut app, FIRST_TICK);
    app.update();

    let chimes = app.world().resource::<Messages<Chime>>();
    assert_eq!(chimes.get_cursor().read(chimes).count(), 1);
}
