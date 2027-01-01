//! La schermata iniziale sull'hardware: la memoria Chip, gli sprite e il giro dei quadri. Che cosa si
//! vede lo decide [`crate::title`].

use dinoshark_amiga_rt::{frames, print};
use dinoshark_core::Species;

use super::loader::{Loader, Part};
use super::paula::Paula;
use super::records::Records;
use super::stage::{Stage, Work};
use super::{
    BELOW_SCREEN, CIA_A_SDR, DMA_NEEDED, DMA_SET, DMACON, FIELD_LINES, Memory, Sprites, beam_line,
    options, read_cia, read_stick, start_copper, wait_watching, write_custom,
};
use crate::art::title::BOAT;
use crate::art::{CRITTER_ROWS, critter_frame};
use crate::bank::{self, Bank};
use crate::cast::Kind;
use crate::data;
use crate::gallery::ROWS;
use crate::joystick::Keyboard;
use crate::machine::Machine;
use crate::options::{Facts, Feature, Foods};
use crate::sound::Cue;
use crate::sprite;
use crate::title::{self, Layout, Shades, Step, Swaying, TWINKLE_ROWS, TWINKLES, Title};
use crate::view::FINE;

/// Come si esce dalla schermata.
pub enum Exit {
    /// Si gioca, alla difficoltà del livello preparato; START è stato premuto al quadro `since`.
    Play {
        since: u32,
    },
    Quit,
}

/// La barca e le scintille, in Chip dopo i quadri della serie: la barca nei due versi, poi le
/// scintille, ognuna una coppia agganciata.
const BOAT_WORDS: usize = 2 * sprite::words(BOAT.len());
const TWINKLE_WORDS: usize = 2 * sprite::words(TWINKLE_ROWS);
/// Dopo questa riga, contata da sotto lo schermo, non si comincia un altro pezzo del livello: il più
/// lungo ci sta ancora prima del quadro dopo.
const LAST_PIECE: u32 = 190;
/// Se il quadro comincia più tardi di così, le lettere stanno ferme: il pennello le sta già disegnando.
const LAST_SWAY: u32 = 40;

/// La schermata pronta in Chip. Resta viva finché il gioco non ha preso il suo posto.
pub struct Screen {
    planes: Memory,
    /// I ritagli che cambiano l'immagine e i passi delle lettere.
    patches: Memory,
    steps: Memory,
    /// Quanti quadri del granchio sono a posto.
    crab: usize,
    sprites: Sprites,
    boat: usize,
    twinkles: usize,
    copper: Memory,
    layout: Layout,
    shades: Shades,
    machine: Machine,
    exec: u32,
    preparing: u32,
}

/// Il quadro in cui siamo, contato dalla riga sotto lo schermo.
fn lines() -> u32 {
    (beam_line() + FIELD_LINES - BELOW_SCREEN) % FIELD_LINES
}

impl Screen {
    /// Prepara la schermata, cominciata al quadro `preparing`; `None` se manca memoria. Aspetta solo
    /// l'immagine: le lettere ondeggiano e il granchio passa quando arrivano i loro disegni.
    pub fn new(exec: u32, machine: Machine, preparing: u32, loader: &mut Loader) -> Option<Self> {
        let planes = Memory::chip(exec, title::BYTES)?;
        let patches = Memory::any(exec, title::PATCH_BYTES)?;
        let steps = Memory::any(exec, title::STEPS_BYTES)?;
        let bank = Bank::new([Species::Crab]);
        let boat = bank.words();
        let twinkles = boat + 2 * BOAT_WORDS;
        let words = twinkles + TWINKLES.len() * TWINKLE_WORDS;
        let mut chip = Memory::chip(exec, 2 * words)?;
        for part in 0..bank::FIXED_PARTS {
            bank.fill_part(chip.words(), part);
        }
        for (index, right) in [true, false].into_iter().enumerate() {
            put(chip.words(), boat + index * BOAT_WORDS, &BOAT, right);
        }
        for (index, art) in TWINKLES.iter().enumerate() {
            put(chip.words(), twinkles + index * TWINKLE_WORDS, art, true);
        }
        let (list, layout) = title::build(planes.address);
        let mut copper = Memory::chip(exec, 2 * list.len())?;
        copper.words().copy_from_slice(&list);
        // Si chiede solo adesso, che nessuna memoria può più mancare.
        loader.ask(Part::Picture, data::PICTURE, planes.address);
        loader.ask(Part::Picture, data::PATCHES, patches.address);
        loader.ask(Part::Letters, data::LETTERS, steps.address);
        let raw = u32::try_from(2 * Bank::raw(0).start).unwrap_or(0);
        let crab = data::critters(Species::Crab);
        loader.ask(Part::TitleCrab, crab, chip.address + raw);
        loader.wait_for(Part::Picture);
        Some(Self {
            planes,
            patches,
            steps,
            crab: 0,
            sprites: Sprites {
                bank,
                chip,
                shown: [bank::BLANK; 8],
                covered: [None; 8],
            },
            boat,
            twinkles,
            copper,
            layout,
            shades: Shades::default(),
            machine,
            exec,
            preparing,
        })
    }

    /// Mostra la schermata finché non si comincia o si esce, e nel tempo che avanza prepara `stage`.
    /// Con `watch` nessuno la tocca: dopo quei quadri si esce, per misurarla.
    pub fn show(
        &mut self,
        stage: &mut Stage,
        loader: &mut Loader,
        mut paula: Option<&mut Paula>,
        records: &mut Records,
        watch: Option<u32>,
    ) -> Exit {
        // Tornando da una partita resta la difficoltà che si era scelta.
        let mut title = Title::default();
        title.difficulty = stage.difficulty;
        title::write_label(self.planes.bytes(), self.patches.bytes(), title.difficulty);
        let mut swaying = Swaying::default();
        let fast = self.machine.is_reference();
        // I quadri passati nelle impostazioni.
        let mut away = 0;
        title::draw_sound(
            self.planes.bytes(),
            self.patches.bytes(),
            records.settings.muted,
        );
        if let Some(paula) = &mut paula {
            paula.band.start_tune();
        }
        self.place(&title);
        self.layout.light(self.copper.words(), &self.shades, 0);
        start_copper(self.copper.address);
        write_custom(DMACON, DMA_SET | DMA_NEEDED);
        let started = frames();
        let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
        let (mut busiest, mut swayed, mut ready, mut pressed) = (0, 0, None, None);
        let exit = loop {
            wait_watching(&mut keyboard);
            loader.poll();
            if let Some(paula) = &mut paula {
                paula.step();
            }
            // Premuto START, se il livello non è pronto i colori si fermano: il tempo serve a lui. Se però si
            // aspetta il disco continuano, e si vede che il gioco sta partendo.
            let moving = !title.begun() || ready.is_some() || loader.reading();
            // Prima di tutto le lettere: il pennello sta per arrivarci.
            if moving && loader.has(Part::Letters) && lines() < LAST_SWAY {
                swaying.step(self.planes.words(), self.steps.bytes(), title.frame);
                swayed = swayed.max(lines());
            }
            let step = title.step(read_stick().or(keyboard.stick()));
            self.place(&title);
            if moving {
                self.layout
                    .live(self.copper.words(), &self.shades, title.frame, fast);
            }
            if step == Step::Relabel {
                title::write_label(self.planes.bytes(), self.patches.bytes(), title.difficulty);
                stage.choose(title.difficulty);
                ready = None;
                if let Some(paula) = &mut paula {
                    paula.band.play(Cue::Bump);
                }
            }
            if step == Step::Sound || keyboard.sound() {
                records.toggle_sound(paula.as_deref_mut());
                title::draw_sound(
                    self.planes.bytes(),
                    self.patches.bytes(),
                    records.settings.muted,
                );
            }
            if keyboard.settings() && !title.begun() {
                let opened = frames();
                self.settings(stage, loader, paula.as_deref_mut(), records);
                // La schermata riparte da qui: quello che si teneva premuto nella pagina non conta.
                title.pause();
                keyboard = Keyboard::new(read_cia(CIA_A_SDR));
                ready = None;
                away += frames().wrapping_sub(opened) & 0x00FF_FFFF;
                continue;
            }
            if keyboard.quit() && !title.begun() {
                let asked = frames();
                if options::confirm_quit(self.exec, self.copper.address, paula.as_deref_mut()) {
                    break Exit::Quit;
                }
                title.pause();
                keyboard = Keyboard::new(read_cia(CIA_A_SDR));
                away += frames().wrapping_sub(asked) & 0x00FF_FFFF;
                continue;
            }
            if title.begun() && pressed.is_none() {
                pressed = Some(frames());
                if let Some(paula) = &mut paula {
                    paula.band.stop_tune();
                    paula.band.play(Cue::Plate);
                }
            }
            busiest = busiest.max(lines());
            while ready.is_none() && lines() < LAST_PIECE {
                if self.crab < bank::SPECIES_PARTS && loader.has(Part::TitleCrab) {
                    Bank::spread(self.sprites.chip.words(), 0, self.crab);
                    self.crab += 1;
                    continue;
                }
                match stage.work(loader) {
                    Work::Done => {}
                    Work::Waiting => break,
                    Work::Ready => ready = Some(title.frame),
                }
            }
            if let (Step::Begin, Some(_), Some(since)) = (step, ready, pressed) {
                break Exit::Play { since };
            }
            if loader.failed() || watch.is_some_and(|frames| title.frame >= frames) {
                break Exit::Quit;
            }
        };
        let elapsed = (frames().wrapping_sub(started) & 0x00FF_FFFF).saturating_sub(away);
        print(
            b"schermata: visibile dopo %ld quadri, riga piu' tarda %ld\n\0",
            started.wrapping_sub(self.preparing) & 0x00FF_FFFF,
            busiest,
        );
        print(
            b"schermata: %ld quadri mostrati, %ld persi\n\0",
            title.frame,
            elapsed.saturating_sub(title.frame),
        );
        print(
            b"schermata: livello pronto al quadro %ld, lettere spostate entro la riga %ld\n\0",
            ready.unwrap_or(0),
            swayed,
        );
        exit
    }

    /// La schermata resta com'è finché non la si sostituisce: i colori che la animano non servono più.
    pub fn forget(&mut self) {
        self.shades.forget();
        self.layout.forget();
    }

    /// Apre le impostazioni, e poi applica quello che riguarda il livello e l'icona del suono.
    fn settings(
        &mut self,
        stage: &mut Stage,
        loader: &mut Loader,
        paula: Option<&mut Paula>,
        records: &mut Records,
    ) {
        let facts = Facts {
            machine: self.machine,
            foods: if stage.starved {
                Foods::NoMemory
            } else {
                Foods::Ready
            },
            cost: None,
        };
        options::open(self.exec, self.copper.address, paula, records, facts);
        if records.choices.on(Feature::Foods, self.machine) {
            stage.animate(self.exec, loader);
        }
        title::draw_sound(
            self.planes.bytes(),
            self.patches.bytes(),
            records.settings.muted,
        );
    }

    /// Mette gli sprite dove li vuole `title`.
    fn place(&mut self, title: &Title) {
        let sprites = &mut self.sprites;
        let (pose, right, place) = title.dinoshark();
        sprites.show(0, bank::dinoshark(pose, right), ROWS, fine(place));
        let (right, place) = title.crab();
        // Finché il suo disegno non c'è, il granchio non passa.
        let here = self.crab == bank::SPECIES_PARTS;
        let kind = Kind {
            species: Species::Crab,
            demonic: false,
        };
        let frame = critter_frame(Species::Crab, place.0, right, title.frame);
        if here {
            let at = sprites.bank.critter(kind, frame, right);
            sprites.show(2, at, CRITTER_ROWS, fine(place));
        } else {
            sprites.hide(2);
        }
        let (right, place) = title.boat();
        let at = self.boat + usize::from(!right) * BOAT_WORDS;
        sprites.show(4, at, BOAT.len(), fine(place));
        match title.twinkle() {
            Some((art, place)) => {
                let at = self.twinkles + art * TWINKLE_WORDS;
                sprites.show(6, at, TWINKLE_ROWS, fine(place));
            }
            None => sprites.hide(6),
        }
        self.layout
            .point_sprites(self.copper.words(), sprites.pointers());
    }
}

/// Un punto dello schermo con `x` in quarti, come lo vogliono gli sprite.
fn fine((x, y): (i32, i32)) -> (i32, i32) {
    (FINE * x, y)
}

/// Scrive in `words`, dalla parola `at`, la coppia agganciata del disegno `art`.
fn put<const LINES: usize>(
    words: &mut [u16],
    at: usize,
    art: &'static [&'static str; LINES],
    right: bool,
) {
    let length = sprite::words(LINES);
    for piece in 0..2 {
        let start = at + piece * length;
        let shift = if piece == 1 { 2 } else { 0 };
        let data = sprite::data(art, right, shift);
        sprite::place(
            &mut words[start..start + length],
            data.as_flattened(),
            0,
            -1,
            false,
        );
    }
}
