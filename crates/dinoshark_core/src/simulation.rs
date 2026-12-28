//! La simulazione di una giornata: lo stesso oggetto usato dal gioco e dagli agenti (ADR 0003, ADR 0008).

use glam::{IVec2, Vec2};

use crate::controller::{Dinoshark, Event, step, tile_of};
use crate::critter::{CRITTER_SIZE, Critter};
use crate::food::Food;
use crate::intent::Intent;
use crate::level::{Level, Tile};
use crate::tuning::Tuning;

/// Una giornata in corso: livello, parametri, dinoshark e passi trascorsi.
#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    level: Level,
    tuning: Tuning,
    dinoshark: Dinoshark,
    critters: Vec<Critter>,
    tick: u64,
    day_over: bool,
    eaten: Vec<bool>,
    meal: Vec<Food>,
    day_progress: f32,
}

impl Simulation {
    /// Una giornata appena iniziata: il dinoshark è sulla partenza.
    #[must_use]
    pub fn new(level: Level, tuning: Tuning) -> Self {
        let dinoshark = Dinoshark::new(level.start());
        let eaten = vec![false; level.foods().len()];
        let critters = level
            .critters()
            .iter()
            .map(|(tile, species)| Critter::new(*species, *tile))
            .collect();
        Self {
            level,
            tuning,
            dinoshark,
            critters,
            tick: 0,
            day_over: false,
            eaten,
            meal: Vec::new(),
            day_progress: 0.0,
        }
    }

    /// Avanza di un passo. Il letto viene segnalato solo la prima volta che lo si raggiunge.
    pub fn step(&mut self, intent: Intent) -> Vec<Event> {
        let before = self.dinoshark;
        let (dinoshark, mut events) = step(&self.dinoshark, intent, &self.level, &self.tuning);
        self.dinoshark = dinoshark;
        for critter in &mut self.critters {
            *critter = critter.step(&self.level);
        }
        self.purify_bumped(&mut events);
        self.meet_critters(&before, &mut events);
        self.tick += 1;
        if self.day_over {
            events.retain(|event| *event != Event::ReachedBed);
        } else if events.contains(&Event::ReachedBed) {
            self.day_over = true;
        }
        self.eat(&mut events);
        self.advance_time();
        events
    }

    /// Il tempo passa con la strada fatta verso il letto, mai con l'orologio, e non torna
    /// indietro.
    fn advance_time(&mut self) {
        let start = self.level.start().x;
        let width = self.level.width();
        #[allow(clippy::cast_precision_loss)]
        let far_edge = width as f32 - 0.5;
        let bed = self.level.bed().map_or(far_edge, |bed| bed.x);
        // Con il letto proprio sopra la partenza la strada è zero e, finché il dinoshark non si
        // sposta di lato, la divisione dà NaN: `max` lo ignora e la giornata resta dov'è.
        let walked = ((self.dinoshark.position.x - start) / (bed - start)).clamp(0.0, 1.0);
        self.day_progress = self.day_progress.max(walked);
        if self.day_over {
            self.day_progress = 1.0;
        }
    }

    /// Quanto è avanzata la giornata: 0 al risveglio, 1 a letto.
    #[must_use]
    pub fn day_progress(&self) -> f32 {
        self.day_progress
    }

    /// Il rettangolo del corpo del dinoshark: angolo in basso a sinistra e in alto a destra.
    fn body(&self) -> (Vec2, Vec2) {
        let half_width = self.tuning.body_size.x / 2.0;
        (
            self.dinoshark.position - Vec2::new(half_width, 0.0),
            self.dinoshark.position + Vec2::new(half_width, self.tuning.body_size.y),
        )
    }

    /// Una testata a una piattaforma fa perdere il potere demoniaco a chi ci cammina sopra.
    fn purify_bumped(&mut self, events: &mut Vec<Event>) {
        let bumped: Vec<IVec2> = events
            .iter()
            .filter_map(|event| match event {
                Event::Bumped(tile) => Some(*tile),
                _ => None,
            })
            .collect();
        for tile in bumped {
            let platform = self.level.platform_of(tile);
            for (index, critter) in self.critters.iter_mut().enumerate() {
                if critter.demonic && platform.contains(&critter.standing_on()) {
                    critter.purify();
                    events.push(Event::Purified(index));
                }
            }
        }
    }

    /// Il dinoshark che cade su un animaletto demoniaco gli toglie il potere e rimbalza; se lo
    /// tocca in un altro modo, l'animaletto lo spinge via e se ne va dall'altra parte.
    ///
    /// Un animaletto normale è solido: cadendoci sopra si rimbalza piano, di lato lo si spinge.
    fn meet_critters(&mut self, before: &Dinoshark, events: &mut Vec<Event>) {
        for index in 0..self.critters.len() {
            let critter = self.critters[index];
            let (body_min, body_max) = self.body();
            let (critter_min, critter_max) = critter.bounds();
            let touching = body_min.cmplt(critter_max).all() && body_max.cmpgt(critter_min).all();
            // Un angioletto non tocca più nessuno.
            let angel = critter.species.flies() && !critter.demonic;
            if !touching || angel {
                continue;
            }
            let above = before.position.y >= critter.position.y + CRITTER_SIZE.y / 2.0;
            let rising = self.dinoshark.velocity.y > 0.0;
            if above && !rising {
                let speed = if critter.demonic {
                    self.critters[index].purify();
                    events.push(Event::Purified(index));
                    self.tuning.bounce_speed
                } else {
                    self.tuning.soft_bounce_speed
                };
                self.dinoshark.bounce(speed);
                events.push(Event::Bounced);
            } else if above {
                // Risale dopo un rimbalzo e si sta staccando: spingerlo di lato lo farebbe
                // scivolare via, anche dentro un muro.
            } else if !critter.demonic {
                self.shove(index);
            } else if !self.dinoshark.shielded(&self.tuning) {
                let away = (self.dinoshark.position.x - critter.position.x).signum();
                self.dinoshark.push(away, &self.tuning);
                self.critters[index].direction = -away;
                events.push(Event::Pushed);
            }
        }
    }

    /// Il dinoshark spinge di lato un animaletto normale: l'animaletto si sposta quanto basta per
    /// non sovrapporsi e il dinoshark rallenta; se l'animaletto non può spostarsi, il dinoshark si
    /// ferma contro di lui.
    fn shove(&mut self, index: usize) {
        let critter = &mut self.critters[index];
        let gap = critter.position.x - self.dinoshark.position.x;
        // Quanto si sovrappongono, verso il lato dell'animaletto.
        let push =
            (f32::midpoint(CRITTER_SIZE.x, self.tuning.body_size.x) - gap.abs()).copysign(gap);
        let speed = &mut self.dinoshark.velocity.x;
        if critter.shove(push, &self.level) {
            *speed = speed.clamp(-self.tuning.shove_speed, self.tuning.shove_speed);
        } else {
            self.dinoshark.position.x -= push;
            // Contro l'animaletto il dinoshark perde la velocità verso di lui, ma può sempre
            // andarsene.
            *speed = if gap.is_sign_positive() {
                speed.min(0.0)
            } else {
                speed.max(0.0)
            };
        }
    }

    /// Mangia i cibi che il dinoshark tocca.
    fn eat(&mut self, events: &mut Vec<Event>) {
        let reach = Vec2::splat(self.tuning.food_reach);
        let (body_min, body_max) = self.body();
        for (index, (tile, food)) in self.level.foods().iter().enumerate() {
            let food_min = tile.as_vec2() - reach;
            let food_max = tile.as_vec2() + Vec2::ONE + reach;
            let touching = body_min.cmplt(food_max).all() && body_max.cmpgt(food_min).all();
            if touching && !self.eaten[index] {
                self.eaten[index] = true;
                self.meal.push(*food);
                events.push(Event::Ate(*food));
            }
        }
    }

    /// Il cibo ancora da mangiare in questa casella, se c'è.
    fn food_at(&self, tile: IVec2) -> Option<Food> {
        let mut foods = self.level.foods().iter().enumerate();
        foods
            .find(|(index, (at, _))| *at == tile && !self.eaten[*index])
            .map(|(_, (_, food))| *food)
    }

    /// L'animaletto ancora demoniaco il cui corpo ha il centro in questa casella, se c'è.
    fn demonic_critter_at(&self, tile: IVec2) -> Option<&Critter> {
        self.critters
            .iter()
            .find(|critter| critter.demonic && critter.standing_on() + IVec2::Y == tile)
    }

    /// I cibi mangiati oggi, nell'ordine: il riepilogo della sera.
    #[must_use]
    pub fn meal(&self) -> &[Food] {
        &self.meal
    }

    /// Il cibo `index` di [`Level::foods`] è già stato mangiato.
    #[must_use]
    pub fn is_eaten(&self, index: usize) -> bool {
        self.eaten.get(index).copied().unwrap_or(false)
    }

    /// Gli animaletti, nell'ordine di [`Level::critters`].
    #[must_use]
    pub fn critters(&self) -> &[Critter] {
        &self.critters
    }

    /// I parametri del movimento di questa giornata.
    #[must_use]
    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    #[must_use]
    pub fn level(&self) -> &Level {
        &self.level
    }

    #[must_use]
    pub fn dinoshark(&self) -> &Dinoshark {
        &self.dinoshark
    }

    /// Passi trascorsi dall'inizio della giornata.
    #[must_use]
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Il dinoshark ha raggiunto il letto.
    #[must_use]
    pub fn day_over(&self) -> bool {
        self.day_over
    }

    /// Il livello disegnato a caratteri, `columns` colonne centrate sul dinoshark.
    ///
    /// `#` solido, `=` ponte, `.` vuoto, `B` letto, `D` il dinoshark, una lettera maiuscola un
    /// animaletto ancora demoniaco (vedi [`crate::Species::symbol`]), una lettera minuscola un cibo
    /// ancora da mangiare (vedi [`Food::symbol`]).
    #[must_use]
    pub fn render_view(&self, columns: i32) -> String {
        let width = self.level.width();
        let visible = columns.clamp(1, width);
        let body_center = self.dinoshark.center(self.tuning.body_size);
        let center = tile_of(body_center.x);
        let left = (center - visible / 2).clamp(0, width - visible);
        let marker = (center, tile_of(body_center.y));

        (0..self.level.height())
            .rev()
            .map(|y| {
                (left..left + visible)
                    .map(|x| {
                        if (x, y) == marker {
                            'D'
                        } else if let Some(critter) = self.demonic_critter_at(IVec2::new(x, y)) {
                            critter.species.symbol()
                        } else if let Some(food) = self.food_at(IVec2::new(x, y)) {
                            food.symbol()
                        } else {
                            match self.level.tile(x, y) {
                                Tile::Solid => '#',
                                Tile::Bed => 'B',
                                Tile::Bridge => '=',
                                Tile::Empty => '.',
                            }
                        }
                    })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::Horizontal;

    fn simulation(text: &str) -> Simulation {
        Simulation::new(Level::from_ascii(text).unwrap(), Tuning::default())
    }

    fn right() -> Intent {
        Intent::new(Horizontal::Right, false)
    }

    #[test]
    fn given_a_new_day_when_it_starts_then_the_dinoshark_is_on_the_start_at_tick_zero() {
        let simulation = simulation("S.\n##");

        assert_eq!(simulation.tick(), 0);
        assert_eq!(simulation.dinoshark().position, simulation.level().start());
        assert!(!simulation.day_over());
    }

    #[test]
    fn given_a_new_day_when_stepping_then_the_tick_advances_and_events_are_returned() {
        let mut simulation = simulation("S.\n##");

        let first = simulation.step(Intent::default());
        let second = simulation.step(Intent::default());

        assert_eq!(first, vec![Event::Landed]);
        assert_eq!(second, [] as [Event; 0]);
        assert_eq!(simulation.tick(), 2);
    }

    #[test]
    fn given_a_bed_ahead_when_the_dinoshark_reaches_it_then_the_bed_is_reported_once_and_the_day_is_over()
     {
        let mut simulation = simulation("S.B\n###");

        let events: Vec<Event> = (0..120).flat_map(|_| simulation.step(right())).collect();

        assert_eq!(
            events
                .iter()
                .filter(|event| **event == Event::ReachedBed)
                .count(),
            1
        );
        assert!(simulation.day_over());
    }

    #[test]
    fn given_a_narrow_level_when_rendering_a_wide_view_then_the_whole_level_is_drawn() {
        let mut simulation = simulation("....\nS..B\n#==#");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(80), "....\nD..B\n#==#");
    }

    #[test]
    fn given_a_wide_level_when_rendering_a_narrow_view_then_it_is_centered_on_the_dinoshark() {
        let mut simulation = simulation("..........\n....S.....\n##########");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(4), "....\n..D.\n####");
    }

    #[test]
    fn given_the_dinoshark_near_an_edge_when_rendering_a_narrow_view_then_the_view_stays_inside_the_level()
     {
        let mut at_left = simulation("S........B\n##########");
        let mut at_right = simulation("........BS\n##########");
        at_left.step(Intent::default());
        at_right.step(Intent::default());

        assert_eq!(at_left.render_view(4), "D...\n####");
        assert_eq!(at_right.render_view(4), "..BD\n####");
    }

    #[test]
    fn given_a_view_of_zero_columns_when_rendering_then_one_column_is_drawn() {
        let mut simulation = simulation("S.\n##");
        simulation.step(Intent::default());

        assert_eq!(simulation.render_view(0), "D\n#");
    }

    #[test]
    fn given_a_dinoshark_rising_in_a_jump_when_rendering_then_it_is_drawn_where_the_center_of_its_body_is()
     {
        let mut simulation = simulation("...\n...\nS..\n###");
        simulation.step(Intent::default());
        simulation.step(Intent::new(Horizontal::Still, true));
        simulation.step(Intent::new(Horizontal::Still, true));
        let center = simulation.dinoshark().center(Tuning::default().body_size);
        assert!(center.y > 1.75 && center.y < 2.0, "centro a {center}");

        assert_eq!(simulation.render_view(3), "...\n...\nD..\n###");
    }

    fn ate(events: &[Event]) -> Vec<Food> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Ate(food) => Some(*food),
                _ => None,
            })
            .collect()
    }

    fn run(simulation: &mut Simulation, intent: Intent, ticks: usize) -> Vec<Event> {
        (0..ticks).flat_map(|_| simulation.step(intent)).collect()
    }

    #[test]
    fn given_a_food_on_the_way_when_the_dinoshark_walks_over_it_then_it_eats_it_once() {
        let mut simulation = simulation("S...f.\n######");

        let events = run(&mut simulation, right(), 90);

        assert_eq!(ate(&events), vec![Food::Strawberry]);
        assert_eq!(simulation.meal(), &[Food::Strawberry]);
        assert!(simulation.is_eaten(0));
    }

    #[test]
    fn given_a_food_right_next_to_the_dinoshark_when_it_stands_still_then_it_reaches_it_anyway() {
        let mut simulation = simulation("Sc\n##");

        let events = simulation.step(Intent::default());

        assert_eq!(ate(&events), vec![Food::Cherry]);
    }

    #[test]
    fn given_a_food_two_tiles_away_when_the_dinoshark_stands_still_then_it_is_not_eaten() {
        let mut simulation = simulation("S.c\n###");

        let events = run(&mut simulation, Intent::default(), 30);

        assert_eq!(ate(&events), [] as [Food; 0]);
        assert_eq!(simulation.meal(), []);
        assert!(!simulation.is_eaten(0));
    }

    #[test]
    fn given_a_food_just_above_the_head_when_the_dinoshark_stands_still_then_it_is_not_eaten() {
        let mut simulation = simulation("c\nS\n#");

        let events = run(&mut simulation, Intent::default(), 30);

        assert_eq!(ate(&events), [] as [Food; 0]);
    }

    #[test]
    fn given_a_food_high_up_when_the_dinoshark_jumps_then_it_eats_it_in_the_air() {
        let mut simulation = simulation("o\n.\nS\n#");
        simulation.step(Intent::default());

        let events = run(&mut simulation, Intent::new(Horizontal::Still, true), 30);

        assert_eq!(ate(&events), vec![Food::Orange]);
    }

    #[test]
    fn given_several_foods_when_the_dinoshark_eats_them_then_the_meal_keeps_the_order() {
        let mut simulation = simulation("S..t..f.\n########");

        run(&mut simulation, right(), 120);

        assert_eq!(simulation.meal(), &[Food::Carrot, Food::Strawberry]);
        assert!(simulation.is_eaten(0) && simulation.is_eaten(1));
        assert!(!simulation.is_eaten(2));
    }

    #[test]
    fn given_a_food_when_rendering_then_it_is_drawn_until_it_is_eaten() {
        let mut simulation = simulation("S..f\n####");
        simulation.step(Intent::default());
        assert_eq!(simulation.render_view(4), "D..f\n####");

        run(&mut simulation, right(), 60);

        assert_eq!(simulation.render_view(4), "...D\n####");
    }

    #[test]
    fn given_a_food_right_behind_the_dinoshark_when_it_stands_still_then_it_reaches_it_too() {
        let mut simulation = simulation("cS\n##");

        let events = simulation.step(Intent::default());

        assert_eq!(ate(&events), vec![Food::Cherry]);
    }

    #[test]
    fn given_no_extra_reach_when_a_food_is_in_the_next_tile_then_the_body_alone_does_not_touch_it()
    {
        let tuning = Tuning {
            food_reach: 0.0,
            ..Tuning::default()
        };
        let mut simulation = Simulation::new(Level::from_ascii("Sc\n##").unwrap(), tuning);

        let events = simulation.step(Intent::default());

        assert_eq!(ate(&events), [] as [Food; 0]);
    }

    fn progress_after(simulation: &mut Simulation, intent: Intent, ticks: usize) -> f32 {
        run(simulation, intent, ticks);
        simulation.day_progress()
    }

    #[test]
    fn given_a_new_day_when_nothing_happened_yet_then_it_is_early_morning() {
        let simulation = simulation("S.........B\n###########");

        assert!(simulation.day_progress().abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_dinoshark_half_way_to_bed_when_measuring_the_day_then_it_is_half_over() {
        let mut simulation = simulation("S.........B\n###########");
        run(&mut simulation, right(), 40);
        let x = simulation.dinoshark().position.x;

        let progress = simulation.day_progress();

        assert!(
            (progress - (x - 0.5) / 10.0).abs() < 1e-5,
            "{progress} a x {x}"
        );
        assert!(progress > 0.2 && progress < 0.8);
    }

    #[test]
    fn given_a_dinoshark_going_back_when_measuring_the_day_then_the_time_does_not_go_back() {
        let mut simulation = simulation("S.........B\n###########");
        run(&mut simulation, right(), 40);
        let forward = progress_after(&mut simulation, Intent::default(), 30);

        let after_going_back =
            progress_after(&mut simulation, Intent::new(Horizontal::Left, false), 40);

        assert!((after_going_back - forward).abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_dinoshark_in_bed_when_measuring_the_day_then_it_is_evening() {
        let mut simulation = simulation("S..B\n####");

        let progress = progress_after(&mut simulation, right(), 120);

        assert!(simulation.day_over());
        assert!((progress - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_bed_on_the_left_when_walking_towards_it_then_the_day_goes_on_too() {
        let mut simulation = simulation("B.........S\n###########");

        let progress = progress_after(&mut simulation, Intent::new(Horizontal::Left, false), 40);

        assert!(progress > 0.2, "{progress}");
    }

    #[test]
    fn given_a_level_without_a_bed_when_walking_to_the_far_edge_then_the_day_ends_there() {
        let mut simulation = simulation("S....\n#####");

        let progress = progress_after(&mut simulation, right(), 120);

        assert!((progress - 1.0).abs() < 1e-5, "{progress}");
    }

    #[test]
    fn given_a_bed_right_above_the_start_when_jumping_then_the_day_does_not_move_on() {
        let mut simulation = simulation("B\n.\nS\n#");

        let progress = progress_after(&mut simulation, Intent::new(Horizontal::Still, true), 10);

        assert!(progress.abs() < f32::EPSILON);
    }

    fn purified(events: &[Event]) -> Vec<usize> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Purified(index) => Some(*index),
                _ => None,
            })
            .collect()
    }

    fn jump() -> Intent {
        Intent::new(Horizontal::Still, true)
    }

    #[test]
    fn given_a_level_with_critters_when_the_day_starts_then_they_are_all_demonic_where_drawn() {
        let simulation = simulation("S..G..L\n#######");
        assert_eq!(simulation.tuning(), &Tuning::default());

        let critters = simulation.critters();
        assert_eq!(critters.len(), 2);
        assert_eq!(critters[0].species, crate::Species::Crab);
        assert_eq!(critters[0].position, Vec2::new(3.5, 1.0));
        assert!(critters.iter().all(|critter| critter.demonic));
    }

    #[test]
    fn given_a_critter_when_time_passes_then_it_walks_on_its_own() {
        let mut simulation = simulation("S.....G\n#######");

        run(&mut simulation, Intent::default(), 10);

        assert!(simulation.critters()[0].position.x < 6.5);
    }

    #[test]
    fn given_a_demonic_critter_below_when_the_dinoshark_falls_on_it_then_it_is_purified_and_the_dinoshark_bounces()
     {
        let mut simulation = simulation("S\n.\n.\nL\n#");

        let events = run(&mut simulation, Intent::default(), 40);

        assert_eq!(purified(&events), vec![0]);
        assert_eq!(
            events
                .iter()
                .filter(|event| **event == Event::Bounced)
                .count(),
            1
        );
        assert!(!simulation.critters()[0].demonic);
        assert!(events.iter().all(|event| *event != Event::Pushed));
    }

    #[test]
    fn given_a_demonic_critter_ahead_when_the_dinoshark_walks_into_it_then_it_is_pushed_back_and_the_critter_walks_away()
     {
        let mut simulation = simulation("S...L....\n#########");

        let events = run(&mut simulation, right(), 40);

        assert_eq!(
            events
                .iter()
                .filter(|event| **event == Event::Pushed)
                .count(),
            1
        );
        assert_eq!(purified(&events), [] as [usize; 0]);
        assert!(simulation.critters()[0].demonic);
        assert!(simulation.critters()[0].direction > 0.0);
        assert!(simulation.dinoshark().position.x < simulation.critters()[0].position.x);
    }

    /// Una giornata in cui gli animaletti sono già tornati normali.
    fn calm(text: &str) -> Simulation {
        let mut simulation = simulation(text);
        simulation.critters.iter_mut().for_each(Critter::purify);
        simulation
    }

    fn gap(simulation: &Simulation) -> f32 {
        f32::midpoint(CRITTER_SIZE.x, simulation.tuning().body_size.x)
    }

    #[test]
    fn given_a_purified_critter_ahead_when_the_dinoshark_walks_into_it_then_it_pushes_it_slowly() {
        let mut simulation = calm("S..L......\n##########");

        let events = run(&mut simulation, right(), 90);

        assert!(events.iter().all(|event| *event != Event::Pushed));
        let critter = simulation.critters()[0];
        let dinoshark = simulation.dinoshark();
        assert!(critter.position.x > 5.0, "{}", critter.position.x);
        assert!(critter.position.x - dinoshark.position.x >= gap(&simulation) - 1e-4);
        assert!(dinoshark.velocity.x <= simulation.tuning().shove_speed + 1e-4);
        assert!((critter.direction - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_purified_critter_against_a_wall_when_the_dinoshark_pushes_it_then_both_stop() {
        let mut simulation = calm("S..L#\n#####");

        run(&mut simulation, right(), 120);

        let critter = simulation.critters()[0];
        let dinoshark = simulation.dinoshark();
        assert!(critter.position.x + CRITTER_SIZE.x / 2.0 <= 4.0);
        assert!(critter.position.x - dinoshark.position.x >= gap(&simulation) - 1e-4);
        assert!(dinoshark.velocity.x.abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_purified_critter_against_a_wall_on_the_left_when_the_dinoshark_pushes_it_then_both_stop()
     {
        let mut simulation = calm("#L..S\n#####");

        run(&mut simulation, Intent::new(Horizontal::Left, false), 120);

        let critter = simulation.critters()[0];
        let dinoshark = simulation.dinoshark();
        assert!(critter.position.x - CRITTER_SIZE.x / 2.0 >= 1.0);
        assert!(dinoshark.position.x - critter.position.x >= gap(&simulation) - 1e-4);
        assert!(dinoshark.velocity.x.abs() < f32::EPSILON);
    }

    #[test]
    fn given_a_purified_critter_overlapping_the_dinoshark_when_a_step_runs_then_it_is_pushed_just_enough()
     {
        let mut simulation = calm("S.L.....\n########");
        simulation.dinoshark.position = Vec2::new(2.0, 1.0);
        simulation.dinoshark.velocity = Vec2::ZERO;
        simulation.dinoshark.grounded = true;
        simulation.critters[0] = Critter {
            position: Vec2::new(2.5, 1.0),
            direction: -1.0,
            ..Critter::new(crate::critter::Species::Snail, IVec2::new(2, 1))
        };
        simulation.critters[0].purify();

        simulation.step(Intent::default());

        let critter = simulation.critters()[0];
        let distance = critter.position.x - simulation.dinoshark().position.x;
        assert!((distance - gap(&simulation)).abs() < 1e-4, "{distance}");
    }

    #[test]
    fn given_the_dinoshark_rising_from_a_bounce_when_it_still_overlaps_the_critter_then_nobody_is_pushed()
     {
        let mut simulation = calm("S.L.....\n########");
        let critter = simulation.critters()[0];
        let start = critter.position + Vec2::new(0.3, CRITTER_SIZE.y * 0.75);
        simulation.dinoshark.position = start;
        simulation.dinoshark.velocity = Vec2::new(0.0, simulation.tuning.soft_bounce_speed);
        simulation.dinoshark.grounded = false;

        let events = simulation.step(Intent::default());

        // L'animaletto fa solo il suo passetto: nessuno lo ha spinto.
        let walked = simulation.critters()[0].position - critter.position;
        assert!(walked.length() < 0.01, "{walked}");
        assert!((simulation.dinoshark().position.x - start.x).abs() < f32::EPSILON);
        assert!(!events.contains(&Event::Pushed), "{events:?}");
    }

    #[test]
    fn given_the_dinoshark_standing_still_when_an_imp_pokes_up_under_its_feet_then_it_counts_as_from_above()
     {
        let mut simulation = simulation("...\nS.D\n###");
        simulation.step(Intent::default());
        let feet = simulation.dinoshark().position;
        simulation.critters[0].position = feet - Vec2::new(0.0, CRITTER_SIZE.y / 2.0 + 0.1);

        let events = simulation.step(Intent::default());

        assert!(events.contains(&Event::Purified(0)), "{events:?}");
        assert!(events.contains(&Event::Bounced), "{events:?}");
    }

    #[test]
    fn given_a_custom_tuning_when_starting_a_day_then_the_day_keeps_it() {
        let tuning = Tuning {
            run_speed: 1.0,
            ..Tuning::default()
        };

        let simulation = Simulation::new(Level::from_ascii("S\n#").unwrap(), tuning);

        assert_eq!(*simulation.tuning(), tuning);
    }

    #[test]
    fn given_a_purified_critter_at_the_edge_when_the_dinoshark_pushes_it_then_it_does_not_fall() {
        let mut simulation = calm("S..L..\n####..");

        run(&mut simulation, right(), 120);

        let critter = simulation.critters()[0];
        assert!(critter.position.x + CRITTER_SIZE.x / 2.0 <= 4.0);
        assert!((critter.position.y - 1.0).abs() < f32::EPSILON);
        assert!(simulation.dinoshark().position.x < critter.position.x);
    }

    #[test]
    fn given_a_purified_critter_when_the_dinoshark_walks_into_it_from_the_right_then_it_pushes_it_left()
     {
        let mut simulation = calm("......L..S\n##########");

        run(&mut simulation, Intent::new(Horizontal::Left, false), 90);

        let critter = simulation.critters()[0];
        let dinoshark = simulation.dinoshark();
        assert!(critter.position.x < 5.0, "{}", critter.position.x);
        assert!(dinoshark.position.x - critter.position.x >= gap(&simulation) - 1e-4);
        assert!((critter.direction + 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn given_the_dinoshark_falling_on_the_upper_half_of_a_critter_when_they_meet_then_it_counts_as_from_above()
     {
        let mut simulation = simulation("S...\n..G.\n####");
        let critter = simulation.critters()[0];
        simulation.dinoshark.position = critter.position + Vec2::new(0.0, CRITTER_SIZE.y * 0.75);
        simulation.dinoshark.velocity = Vec2::new(0.0, -1.0);
        simulation.dinoshark.grounded = false;

        let events = simulation.step(Intent::default());

        assert!(events.contains(&Event::Purified(0)), "{events:?}");
    }

    #[test]
    fn given_a_demonic_imp_below_when_the_dinoshark_falls_on_it_then_it_becomes_an_angel_and_flies_away()
     {
        let mut simulation = simulation("S.\n..\n..\nD.\n..\n##");

        let events = run(&mut simulation, Intent::default(), 40);

        assert!(events.contains(&Event::Purified(0)));
        assert!(events.contains(&Event::Bounced));
        let imp = simulation.critters()[0];
        assert!(!imp.demonic && imp.position.y > imp.home.y);
    }

    #[test]
    fn given_an_angel_in_the_way_when_the_dinoshark_walks_into_it_then_it_passes_through() {
        let mut simulation = calm("S..D....\n##......\n########");
        simulation.critters[0].position = Vec2::new(3.5, 1.0);

        let events = run(&mut simulation, right(), 90);

        assert!(
            events
                .iter()
                .all(|event| !matches!(event, Event::Bounced | Event::Pushed))
        );
        assert!(simulation.dinoshark().position.x > 5.0);
    }

    #[test]
    fn given_a_purified_critter_below_when_the_dinoshark_lands_on_it_then_it_bounces_softly() {
        let mut simulation = calm("S.\n..\nL.\n##");

        let events = run(&mut simulation, Intent::default(), 30);

        assert!(events.contains(&Event::Bounced));
        assert!(
            events
                .iter()
                .all(|event| !matches!(event, Event::Purified(_)))
        );
        assert!(simulation.dinoshark().position.y > 1.0 + CRITTER_SIZE.y - 1e-4);
    }

    #[test]
    fn given_a_demonic_critter_on_a_platform_when_the_dinoshark_bumps_the_platform_from_below_then_it_is_purified()
     {
        let mut simulation = simulation("...G...\n.####G.\n.......\n.S.....\n#######");
        simulation.step(Intent::default());

        let events = run(&mut simulation, jump(), 30);

        assert!(events.iter().any(|event| matches!(event, Event::Bumped(_))));
        assert_eq!(purified(&events), vec![0]);
        assert!(!simulation.critters()[0].demonic);
        assert!(simulation.critters()[1].demonic);
    }

    #[test]
    fn given_demonic_critters_when_rendering_then_they_are_drawn_until_they_are_purified() {
        let mut simulation = simulation("S\n.\n.\nL..G\n####");
        simulation.step(Intent::default());
        assert_eq!(simulation.render_view(4), "D...\n....\n....\nL..G\n####");

        run(&mut simulation, Intent::default(), 40);

        assert!(!simulation.render_view(4).contains('L'));
        assert!(simulation.render_view(4).contains('G'));
    }
}
