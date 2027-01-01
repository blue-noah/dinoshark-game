//! Il ciclo del gioco: 60 passi al secondo, e tanti quadri quanti ne riesce a disegnare.
//!
//! L'interruzione conta i quadri. A ogni giro si fanno i passi dovuti, poi si prepara il quadro: gli sprite e
//! lo scorrimento si vedono insieme dal prossimo. Tra un passo e l'altro il motore dei comandi riceve le
//! caselle delle colonne che stanno per entrare.

use core::mem::MaybeUninit;
use core::ptr::{addr_of, addr_of_mut};

use dinoshark_core::{Difficulty, Event, Horizontal, Intent, Simulation};

use super::assets::{self, CREATURES, DINOSHARK_SET, HEAVEN, SCENERY, SIGNS};
use super::call::{fm_find, sound_play, sound_start, tune_play};
use super::cast::{self, GHOST};
use super::controls::{self, Presses};
use super::scene::Scene;
use super::start::{self, Morning};
use super::{far, marks, note, title, vdp};
use crate::gait::{Gait, Going};
use crate::sound::{self, Tune};
use crate::view::{self, HEIGHT, TILE};

/// La descrizione della macchina nel BIOS: il bit 7 è acceso a 50 Hz.
const MSX_ID: *const u8 = 0x002B as *const u8;
/// I passi che si recuperano al più in un giro: se il gioco è più lento di così, rallenta.
const CATCH_UP: u8 = 6;
/// Quanto dura la sera: la notte scende in `NIGHT` quadri, poi si vede il conto.
const NIGHT: u16 = 90;
const COUNT: u16 = 180;
const MORNING: u16 = 900;
const DAY_STEPS: u8 = 32;

/// Se il suono è spento, per `sound.s`.
#[unsafe(no_mangle)]
static mut MUTED: u8 = 0;
/// Se c'è l'MSX-MUSIC, lo YM2413.
static mut MUSIC_CHIP: u8 = 0;
/// La giornata, lo schermo e gli sprite: ce n'è uno solo, e a un indirizzo fisso costano meno.
/// Il loro primo valore lo scrive [`run`]: all'avvio ogni variabile statica è a zero, qualunque cosa ci sia
/// scritto qui.
static mut DAY: MaybeUninit<Option<Simulation>> = MaybeUninit::uninit();
static mut SCENE: MaybeUninit<Scene> = MaybeUninit::uninit();
static mut SHOW: MaybeUninit<Show> = MaybeUninit::uninit();

pub fn muted() -> bool {
    // SAFETY: un solo filo la scrive.
    unsafe { addr_of!(MUTED).read() != 0 }
}

pub fn toggle_sound() {
    // SAFETY: un byte che l'interruzione legge soltanto.
    unsafe { MUTED ^= 1 };
}

/// Suona `tune`: il canale degli effetti è l'ultimo.
pub fn play(tune: &'static Tune) {
    // SAFETY: le note restano dove sono, nei banchi che l'interruzione vede.
    unsafe { sound_play(2, tune.as_ptr()) };
}

/// La musica del titolo.
pub fn theme() {
    for (channel, part) in (0..).zip(&sound::THEME) {
        // SAFETY: come in `play`.
        unsafe { sound_play(channel, part.as_ptr()) };
    }
}

/// La musica del giorno (ADR 0087), in sottofondo: con l'FM dell'MSX-MUSIC, o con i primi due canali del PSG.
fn begin_tune() {
    // SAFETY: scritta una volta sola, all'avvio.
    let list = if unsafe { addr_of!(MUSIC_CHIP).read() } == 0 {
        assets::DAY_PSG
    } else {
        assets::DAY_FM
    };
    // SAFETY: una lista di `artgen`, tutta in un banco.
    unsafe { tune_play(list.bank, list.address) };
}

fn end_tune() {
    // SAFETY: senza lista la musica smette.
    unsafe { tune_play(0, 0) };
}

/// Tace.
pub fn hush() {
    for channel in 0..3 {
        // SAFETY: senza note il canale tace.
        unsafe { sound_play(channel, core::ptr::null()) };
    }
}

/// Il titolo, una giornata dopo l'altra, e di nuovo il titolo.
pub fn run() -> ! {
    // SAFETY: il BIOS sta in pagina 0.
    let fifty = unsafe { MSX_ID.read_volatile() } & 0x80 != 0;
    vdp::start(fifty);
    assets::SHEET.load(assets::SHEET_PAGE);
    assets::CELLS.load(assets::CELLS_PAGE);
    // SAFETY: il PSG, e gli unici riferimenti a queste variabili, in una funzione che non finisce.
    let (day, scene, show) = unsafe {
        MUSIC_CHIP = fm_find();
        sound_start();
        (
            &mut *addr_of_mut!(DAY),
            &mut *addr_of_mut!(SCENE),
            &mut *addr_of_mut!(SHOW),
        )
    };
    let day = day.write(None);
    let mut difficulty = Difficulty::Easy;
    let scene = scene.write(Scene::new());
    loop {
        difficulty = title::open(difficulty);
        loop {
            morning(difficulty, day);
            let Some(simulation) = day else { break };
            if !live(simulation, difficulty, scene, show, fifty) {
                break;
            }
        }
    }
}

/// Un cibo del livello, pronto da disegnare.
#[derive(Clone, Copy)]
struct Served {
    x: i16,
    y: i16,
    /// Il suo primo quadro, e il suo posto nel livello.
    frame: u8,
    index: u8,
}

/// I cibi di un livello, al più.
const FOODS: usize = 40;

/// Qualcosa che sparisce: un cibo mangiato, o il cuore di un animaletto tornato buono.
#[derive(Clone, Copy)]
struct Pop {
    x: i16,
    y: i16,
    /// Il quadro del cibo, o [`HEART`].
    what: u8,
    left: u8,
}
const HEART: u8 = 0xFF;
const POP: u8 = 12;

/// Ciò che serve per disegnare, oltre alla simulazione.
struct Show {
    foods: [Served; FOODS],
    /// Il primo cibo che può vedersi.
    first_food: usize,
    bed: (i16, i16),
    /// La larghezza del livello in punti.
    width: i16,
    gait: Gait,
    facing_right: bool,
    pops: [Pop; 3],
    next_pop: u8,
    time: u8,
    /// Il momento della giornata, dove comincia il prossimo, e ogni quanti punti di strada ne comincia uno.
    moment: u8,
    next_moment: i16,
    stretch: i16,
    /// La prima colonna che si vede.
    first: u8,
    scroll: (i16, i16),
}

/// Una giornata, dal mattino alla sera: se dopo ne comincia un'altra, e non si torna al titolo.
fn live(
    simulation: &mut Simulation,
    difficulty: Difficulty,
    scene: &mut Scene,
    show: &mut MaybeUninit<Show>,
    fifty: bool,
) -> bool {
    let show = show.write(Show::new(simulation));
    vdp::screen_off();
    #[allow(clippy::cast_sign_loss)]
    scene.open(difficulty, (show.width / TILE) as u8);
    show.look(simulation);
    scene.fill(show.first);
    scene.light(0);
    show.draw(simulation, scene, 0);
    vdp::wait_after(vdp::frames());
    vdp::screen_on(true);
    begin_tune();
    note(marks::GAME);

    let mut presses = Presses::new();
    let (mut seen, mut fifths) = (vdp::frames(), 0_u8);
    let mut night = 0_u16;
    loop {
        let now = vdp::frames();
        let mut owed = now.wrapping_sub(seen);
        if owed == 0 {
            if !scene.pump(show.first) {
                vdp::wait_after(now);
            }
            continue;
        }
        seen = now;
        show.time = show.time.wrapping_add(owed);
        if fifty {
            // Sei passi ogni cinque quadri.
            fifths += owed;
            while fifths >= 5 {
                fifths -= 5;
                owed += 1;
            }
        }
        let held = controls::held();
        let fresh = presses.new_in(held);
        if fresh & controls::MUTE != 0 {
            toggle_sound();
        }
        if fresh & controls::BACK != 0 {
            end_tune();
            return false;
        }
        if simulation.day_over() {
            let before = night;
            night = night.saturating_add(u16::from(owed));
            if before <= COUNT && night > COUNT {
                note(marks::EVENING);
            }
            if night >= MORNING || night > COUNT + 60 && fresh & controls::JUMP != 0 {
                return true;
            }
        }
        for _ in 0..owed.min(CATCH_UP) {
            note(marks::TICK);
            let events = simulation.step(intent(held, simulation.day_over()));
            note(marks::TICKED);
            for event in events {
                show.react(event, simulation);
            }
            scene.pump(show.first);
        }
        show.look(simulation);
        // Un quadro con le caselle che mancano non si deve vedere.
        while !scene.covers(show.first) {
            scene.pump(show.first);
        }
        if night > 0 {
            #[allow(clippy::cast_possible_truncation)]
            let step =
                (night.min(NIGHT) * u16::from(assets::MOMENTS - 1 - DAY_STEPS) / NIGHT) as u8;
            scene.light(DAY_STEPS + step);
        } else if show.later(simulation) {
            scene.light(show.moment);
        }
        show.draw(simulation, scene, night);
        note(marks::DRAWN);
    }
}

/// Il testo di un livello, al più: 72 colonne e 9 righe.
const LEVEL: usize = 672;

/// Legge dalla ROM il livello a questa difficoltà e ne comincia la giornata. Il testo sta sulla pila:
/// nella memoria del core c'è posto solo per la giornata.
#[inline(never)]
fn morning(difficulty: Difficulty, day: &mut Option<Simulation>) {
    let part = match difficulty {
        Difficulty::Easy => assets::LEVEL_EASY,
        Difficulty::Normal => assets::LEVEL_NORMAL,
        Difficulty::Hard => assets::LEVEL_HARD,
    };
    let mut text = [0; LEVEL];
    for (offset, piece) in (0..).step_by(32).zip(text.as_chunks_mut::<32>().0) {
        part.read(offset, piece);
    }
    let Some(text) = text.get(..usize::from(part.length)) else {
        return;
    };
    far(
        start::load,
        &mut Morning {
            text,
            difficulty,
            day,
        },
    );
}

/// Che cosa chiede chi gioca; a letto si dorme.
fn intent(held: u8, asleep: bool) -> Intent {
    if asleep {
        return Intent::default();
    }
    let horizontal = match held & (controls::LEFT | controls::RIGHT) {
        controls::LEFT => Horizontal::Left,
        controls::RIGHT => Horizontal::Right,
        _ => Horizontal::Still,
    };
    Intent::new(horizontal, held & controls::JUMP != 0)
}

impl Show {
    fn new(simulation: &Simulation) -> Self {
        let level = simulation.level();
        let corner = |x: i32, y: i32| (x as i16 * TILE, HEIGHT - (y as i16 + 1) * TILE);
        // In ordine da sinistra: a ogni quadro si guardano solo i vicini. Dopo l'ultimo, uno fuori dal mondo.
        let mut foods = [Served {
            x: i16::MAX,
            y: 0,
            frame: 0,
            index: 0,
        }; FOODS];
        for (index, (tile, food)) in (0..).zip(level.foods()).take(FOODS - 1) {
            let (x, y) = corner(tile.x, tile.y);
            let frame = assets::FOOD_PLACES[food.index()] * assets::FOOD_FRAMES;
            let after = foods.iter().position(|other| other.x > x).unwrap_or(0);
            foods.copy_within(after..FOODS - 1, after + 1);
            foods[after] = Served { x, y, frame, index };
        }
        let bed = level
            .bed()
            .map_or((0, HEIGHT), |bed| corner(bed.x.floor(), bed.y.floor()));
        let (start, _) = view::place(level.start());
        let stretch = (bed.0 - start) / i16::from(DAY_STEPS);
        Self {
            foods,
            first_food: 0,
            bed,
            width: level.width() as i16 * TILE,
            gait: Gait::default(),
            facing_right: true,
            pops: [Pop {
                x: 0,
                y: 0,
                what: 0,
                left: 0,
            }; 3],
            next_pop: 0,
            time: 0,
            moment: 0,
            next_moment: start + stretch / 2,
            stretch,
            first: 0,
            scroll: (0, 0),
        }
    }

    /// Porta lo schermo sul dinoshark.
    fn look(&mut self, simulation: &Simulation) {
        self.scroll = view::scroll(view::place(simulation.dinoshark().position), self.width);
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
        let first = (self.scroll.0 >> 5) as u8;
        self.first = first;
    }

    /// Se è passata un'altra parte della giornata. È la strada verso il letto, come `day_progress` del core,
    /// ma senza la sua divisione: basta sapere a che punto comincia la prossima.
    fn later(&mut self, simulation: &Simulation) -> bool {
        let (x, _) = view::place(simulation.dinoshark().position);
        let passed = x >= self.next_moment && self.moment < DAY_STEPS;
        if passed {
            self.moment += 1;
            self.next_moment += self.stretch;
        }
        passed
    }

    /// Il suono e il segno di ciò che è successo.
    fn react(&mut self, event: Event, simulation: &Simulation) {
        if event == Event::ReachedBed {
            // La sera è della ninna nanna; la musica torna la mattina.
            end_tune();
        }
        if let Some(tune) = sound::of(event) {
            play(tune);
        }
        let (x, feet) = view::place(simulation.dinoshark().position);
        let pop = match event {
            Event::Ate(food) => {
                // Il cibo mangiato più vicino è quello appena sparito.
                let what = assets::FOOD_PLACES[food.index()] * assets::FOOD_FRAMES;
                Pop {
                    x: x - TILE / 2,
                    y: feet - TILE,
                    what,
                    left: POP,
                }
            }
            Event::Purified(_) => Pop {
                x: x - TILE / 2,
                y: feet - TILE,
                what: HEART,
                left: 2 * POP,
            },
            _ => return,
        };
        if let Some(place) = self.pops.get_mut(usize::from(self.next_pop)) {
            *place = pop;
        }
        self.next_pop = if self.next_pop == 2 {
            0
        } else {
            self.next_pop + 1
        };
    }

    /// Prepara gli sprite e li mostra con lo scorrimento. I primi stanno davanti.
    #[inline(never)]
    fn draw(&mut self, simulation: &Simulation, scene: &mut Scene, night: u16) {
        let (left, top) = self.scroll;
        cast::clear();
        if night > COUNT {
            count(simulation);
        }

        let dinoshark = simulation.dinoshark();
        let (x, feet) = view::place(dinoshark.position);
        let speed = dinoshark.velocity.x.raw();
        if speed != 0 {
            self.facing_right = speed > 0;
        }
        let going = if !dinoshark.grounded {
            if dinoshark.velocity.y.raw() > 0 {
                Going::Up
            } else {
                Going::Down
            }
        } else if speed.abs() > 0x4CCC {
            Going::Walking
        } else {
            Going::Still
        };
        let pose = self.gait.pose(x, going, self.time);
        if let Some(pieces) = assets::DINOSHARK.get(usize::from(pose)) {
            // Dopo uno spintone per un po' niente lo tocca: lampeggia, mezzo trasparente.
            let ghost = self.time & 4 != 0 && dinoshark.shielded(simulation.tuning());
            let look = DINOSHARK_SET | if ghost { GHOST } else { 0 };
            cast::put(
                pieces,
                (x - 24 - left, feet - 32 - top),
                48,
                self.facing_right,
                look,
            );
        }
        scene.pump(self.first);

        for pop in &mut self.pops {
            if pop.left == 0 {
                continue;
            }
            pop.left -= 1;
            let at = (pop.x - left, pop.y - top);
            if pop.what == HEART {
                pop.y -= 2;
                cast::put(assets::HEART[0], (at.0 + 1, at.1 - 8), 48, true, SIGNS);
            } else if let Some(pieces) = assets::FOODS.get(usize::from(pop.what)) {
                pop.y -= 1;
                cast::shrunk(pieces, at, (POP - pop.left) >> 2, food_look(pop.what));
            }
        }

        for critter in simulation.critters() {
            let (x, feet) = view::place(critter.position);
            let at = x - 24 - left;
            if at <= -48 || at >= view::WIDE {
                continue;
            }
            let right = critter.direction >= 0;
            // Chi vola batte le ali col tempo, chi cammina al passo della strada.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let road = if critter.species.flies() {
                self.time >> 3
            } else if right {
                (x >> 2) as u8
            } else {
                (-x >> 2) as u8
            };
            let kind = assets::SPECIES[critter.species.index()] * 2 + u8::from(critter.demonic);
            let frame = kind * assets::CRITTER_FRAMES + road % assets::CRITTER_FRAMES;
            if let Some(pieces) = assets::CRITTERS.get(usize::from(frame)) {
                let look = if critter.demonic { HEAVEN } else { CREATURES };
                cast::put(pieces, (at, feet - 40 - top), 48, right, look);
            }
            scene.pump(self.first);
        }

        let shake = self.time >> 4 & 1;
        while self
            .foods
            .get(self.first_food)
            .is_some_and(|food| food.x <= left - TILE)
        {
            self.first_food += 1;
        }
        while self.first_food > 0
            && self
                .foods
                .get(self.first_food - 1)
                .is_some_and(|food| food.x > left - TILE)
        {
            self.first_food -= 1;
        }
        for food in self.foods.iter().skip(self.first_food) {
            let at = food.x - left;
            if at >= view::WIDE {
                break;
            }
            if simulation.is_eaten(usize::from(food.index)) {
                continue;
            }
            // I vicini non si muovono insieme.
            let frame = food.frame + (shake ^ (food.index & 1));
            if let Some(pieces) = assets::FOODS.get(usize::from(frame)) {
                cast::put(pieces, (at, food.y - top), 32, true, food_look(frame));
            }
        }
        scene.pump(self.first);

        let (x, y) = self.bed;
        cast::put(
            assets::BED[usize::from(self.time >> 5 & 1)],
            (x - 8 - left, y - 16 - top),
            48,
            true,
            SCENERY,
        );
        self.heaven(night);
        #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
        vdp::show(cast::finish(), (left as u16, top as u8));
    }

    /// Il sole attraversa il cielo mentre si cammina verso il letto; di notte c'è la luna.
    fn heaven(&self, night: u16) {
        if night > NIGHT / 2 {
            // Respira: ogni quadro dura poco più di un secondo.
            cast::put(
                assets::MOON[usize::from(self.time >> 6 & 1)],
                (188, 18),
                26,
                true,
                HEAVEN,
            );
        } else {
            // Sei punti ogni momento.
            let x = 20 + 6 * i16::from(self.moment);
            let low = (x - 90).abs() >> 2;
            // I raggi girano, e ogni tanto fa l'occhiolino: l'ultimo quadro.
            let beat = self.time >> 4;
            let face = if beat < 3 { 4 } else { beat & 3 };
            cast::put(
                assets::SUN[usize::from(face)],
                (x, 8 + low),
                32,
                true,
                HEAVEN,
            );
        }
    }
}

/// Il conto della giornata: i cibi mangiati accanto al cesto, gli animaletti tornati buoni accanto al cuore.
fn count(simulation: &Simulation) {
    let good = simulation
        .critters()
        .iter()
        .filter(|critter| !critter.demonic)
        .count();
    cast::put(assets::BASKET[0], (62, 61), 24, true, SIGNS);
    number(simulation.meal().len() as u8, (94, 68));
    cast::put(assets::HEART[0], (134, 57), 48, true, SIGNS);
    number(good as u8, (184, 68));
}

/// Un numero sotto il cento.
fn number(value: u8, (mut x, y): (i16, i16)) {
    let tens = value / 10;
    if tens > 0 {
        cast::put(
            assets::DIGITS[usize::from(tens % 10)],
            (x, y),
            16,
            true,
            SIGNS,
        );
        x += 11;
    }
    cast::put(
        assets::DIGITS[usize::from(value % 10)],
        (x, y),
        16,
        true,
        SIGNS,
    );
}

/// Il gruppo di colori del quadro `frame` di un cibo.
fn food_look(frame: u8) -> u8 {
    *assets::FOOD_LOOKS
        .get(usize::from(frame))
        .unwrap_or(&SCENERY)
}
