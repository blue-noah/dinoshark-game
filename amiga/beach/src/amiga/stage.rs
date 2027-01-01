//! Tutto ciò che serve per mostrare il livello, in Chip: si prende subito, e si legge dal disco e si
//! dipinge a pezzi mentre si vede la schermata iniziale (ADR 0063, ADR 0066).

use dinoshark_core::{Difficulty, Food, Level, Pit};

use super::loader::{Loader, Part};
use super::{Memory, Sprites};
use crate::backdrop;
use crate::bank::{self, Bank};
use crate::copper;
use crate::data;
use crate::pantry::{self, Pantry};
use crate::planes::{Geometry, first_food, level_parts, paint_part};
use crate::scoreboard;

/// I byte dei bitplane del livello che si puliscono insieme.
const WIPE_BYTES: usize = 4096;

/// Com'è andato un pezzo di lavoro.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Done,
    /// Quello che manca deve ancora arrivare dal disco.
    Waiting,
    /// È tutto pronto.
    Ready,
}

/// La memoria con i disegni dei cibi: i quadri fermi e, se i cibi si animano, gli altri.
#[derive(Default)]
pub struct Larder {
    still: Option<Memory>,
    moving: Option<Memory>,
}

impl Larder {
    /// Se i cibi si animano.
    pub fn moving(&self) -> bool {
        self.moving.is_some()
    }

    /// La dà a chi gioca, e qui non resta niente.
    pub fn take(&mut self) -> Self {
        core::mem::take(self)
    }

    pub fn pantry(&self) -> Pantry<'_> {
        fn longs(memory: Option<&Memory>) -> &[u32] {
            memory.map_or(&[], Memory::longs)
        }
        Pantry::new(longs(self.still.as_ref()), longs(self.moving.as_ref()))
    }
}

pub struct Stage {
    /// Il livello alla difficoltà scelta, e alle altre. Si preparano subito: fatti dopo, resterebbero
    /// nell'arena sopra la schermata iniziale, che non potrebbe restituire la sua memoria.
    levels: [Level; Difficulty::ALL.len()],
    pub difficulty: Difficulty,
    /// Le stesse a ogni difficoltà: cambiano solo i ponti.
    pits: alloc::vec::Vec<Pit>,
    pub geometry: Geometry,
    pub planes: Memory,
    pub sprites: Sprites,
    pub background: Memory,
    pub copper: Memory,
    pub layout: copper::Layout,
    /// Senza memoria per il riepilogo si gioca lo stesso, e la notte passa senza.
    pub board_planes: Option<Memory>,
    pub larder: Larder,
    /// Per gli altri quadri dei cibi è mancata la memoria.
    pub starved: bool,
    /// Il prossimo pezzo degli sprite che stanno nel programma, di quello che arriva dal disco, nell'ordine
    /// di [`Stage::ask`], e del livello.
    fixed: usize,
    loaded: usize,
    painted: usize,
    /// Fin dove i bitplane del livello vanno puliti prima di ridipingerli, e fin dove lo sono.
    dirty: usize,
    wiped: usize,
}

impl Stage {
    /// Prende la memoria per `drawn`; `None` se non basta.
    pub fn new(exec: u32, drawn: Level, difficulty: Difficulty) -> Option<Self> {
        let geometry = Geometry::of(&drawn);
        let planes = Memory::chip(exec, geometry.bytes())?;
        let bank = Bank::new(drawn.critters().iter().map(|(_, species)| *species)).with_effects();
        let chip = Memory::chip(exec, 2 * bank.words())?;
        let sprites = Sprites {
            bank,
            chip,
            shown: [bank::BLANK; 8],
            covered: [None; 8],
        };
        let background = Memory::chip(exec, backdrop::BYTES)?;
        let (list, layout) = copper::build(geometry, sprites.pointers());
        let mut copper = Memory::chip(exec, 2 * list.len())?;
        copper.words().copy_from_slice(&list);
        Some(Self {
            pits: drawn.pits(),
            levels: Difficulty::ALL.map(|difficulty| difficulty.level(drawn.clone())),
            difficulty,
            geometry,
            planes,
            sprites,
            background,
            copper,
            layout,
            board_planes: Memory::chip(exec, scoreboard::geometry().bytes()),
            larder: Larder {
                still: Some(Memory::any(exec, pantry::STILL_BYTES)?),
                moving: None,
            },
            starved: false,
            fixed: 0,
            loaded: 0,
            painted: 0,
            dirty: 0,
            wiped: 0,
        })
    }

    /// Il livello alla difficoltà scelta.
    pub fn level(&self) -> &Level {
        &self.levels[self.difficulty.index()]
    }

    /// Cambia la difficoltà: il livello si ridipinge da capo.
    pub fn choose(&mut self, difficulty: Difficulty) {
        if self.difficulty == difficulty {
            return;
        }
        self.difficulty = difficulty;
        if self.painted > 0 {
            self.dirty = self.geometry.bytes();
            self.wiped = 0;
        }
        self.painted = 0;
    }

    /// Chiede al disco quello che serve a questo livello, nell'ordine in cui è comodo averlo, e niente
    /// degli altri: i cibi, lo sfondo, le specie che ci vivono.
    pub fn ask(&self, loader: &mut Loader) {
        let offset = |bytes: usize| u32::try_from(bytes).unwrap_or(0);
        if let Some(still) = &self.larder.still {
            loader.ask(Part::Foods, data::FOODS, still.address);
        }
        let to = self.background.address + offset(backdrop::SOURCE_AT);
        loader.ask(Part::Background, data::BACKGROUND, to);
        for (index, species) in self.sprites.bank.species().iter().enumerate() {
            let to = self.sprites.chip.address + offset(2 * Bank::raw(index).start);
            loader.ask(Part::Critters(*species), data::critters(*species), to);
        }
    }

    /// Chiede anche gli altri quadri dei cibi del livello, per animarli, se non l'ha già fatto.
    pub fn animate(&mut self, exec: u32, loader: &mut Loader) {
        if self.larder.moving() {
            return;
        }
        let Some(moving) = Memory::any(exec, pantry::MOVING_BYTES) else {
            self.starved = true;
            return;
        };
        self.starved = false;
        for food in Food::ALL {
            if self.level().foods().iter().any(|(_, other)| *other == food) {
                let offset = u32::try_from(food.index() * pantry::FOOD_BYTES).unwrap_or(0);
                loader.ask(Part::Moving, data::moving(food), moving.address + offset);
            }
        }
        self.larder.moving = Some(moving);
    }

    /// Mette a posto il prossimo pezzo di quello che `loader` ha già letto, se ce n'è uno.
    fn unpack(&mut self, loader: &Loader) -> Work {
        let Sprites { bank, chip, .. } = &mut self.sprites;
        if self.loaded < backdrop::PARTS {
            if !loader.has(Part::Background) {
                return Work::Waiting;
            }
            backdrop::paint_part(self.background.bytes(), self.loaded);
        } else {
            let part = self.loaded - backdrop::PARTS;
            let index = part / bank::SPECIES_PARTS;
            let Some(species) = bank.species().get(index) else {
                return if loader.has(Part::Moving) {
                    Work::Ready
                } else {
                    Work::Waiting
                };
            };
            if !loader.has(Part::Critters(*species)) {
                return Work::Waiting;
            }
            Bank::spread(chip.words(), index, part % bank::SPECIES_PARTS);
        }
        self.loaded += 1;
        Work::Done
    }

    /// Prepara il prossimo pezzo. Se una cosa non è ancora arrivata si va avanti con le altre.
    pub fn work(&mut self, loader: &Loader) -> Work {
        if self.fixed < bank::FIXED_PARTS {
            let Sprites { bank, chip, .. } = &mut self.sprites;
            bank.fill_part(chip.words(), self.fixed);
            self.fixed += 1;
            return Work::Done;
        }
        if self.wiped < self.dirty {
            let end = (self.wiped + WIPE_BYTES).min(self.dirty);
            self.planes.bytes()[self.wiped..end].fill(0);
            self.wiped = end;
            return Work::Done;
        }
        let level = (&self.levels[self.difficulty.index()], &self.pits[..]);
        let painted = self.painted == level_parts(level.0, level.1);
        let can_paint = self.painted < first_food(level.0, level.1) || loader.has(Part::Foods);
        if !painted && can_paint {
            paint_part(
                self.planes.bytes(),
                self.geometry,
                level,
                self.larder.pantry(),
                self.painted,
            );
            self.painted += 1;
            return Work::Done;
        }
        match self.unpack(loader) {
            Work::Ready if !painted => Work::Waiting,
            work => work,
        }
    }
}
