//! Tutto ciò che serve per mostrare il livello, in Chip: si prende subito, e si dipinge a pezzi mentre
//! si vede la schermata iniziale (ADR 0063).

use dinoshark_core::{Difficulty, Level, Pit};

use super::{Chip, Sprites};
use crate::backdrop;
use crate::bank::{self, Bank};
use crate::copper;
use crate::planes::{Geometry, level_parts, paint_part};
use crate::scoreboard;

/// I byte dei bitplane del livello che si puliscono insieme.
const WIPE_BYTES: usize = 4096;

pub struct Stage {
    /// Il livello com'è disegnato, e alla difficoltà scelta.
    drawn: Level,
    pub level: Level,
    pub difficulty: Difficulty,
    pits: alloc::vec::Vec<Pit>,
    pub geometry: Geometry,
    pub planes: Chip,
    pub sprites: Sprites,
    pub background: Chip,
    pub copper: Chip,
    pub layout: copper::Layout,
    /// Senza memoria per il riepilogo si gioca lo stesso, e la notte passa senza.
    pub board_planes: Option<Chip>,
    /// Il prossimo pezzo degli sprite e dello sfondo, che sono sempre quelli, e del livello.
    fixed: usize,
    painted: usize,
    /// Fin dove i bitplane del livello vanno puliti prima di ridipingerli, e fin dove lo sono.
    dirty: usize,
    wiped: usize,
}

impl Stage {
    /// Prende la memoria per `drawn`; `None` se non basta.
    pub fn new(exec: u32, drawn: Level, difficulty: Difficulty) -> Option<Self> {
        let geometry = Geometry::of(&drawn);
        let planes = Chip::new(exec, geometry.bytes())?;
        let bank = Bank::new(drawn.critters().iter().map(|(_, species)| *species)).with_effects();
        let chip = Chip::new(exec, 2 * bank.words())?;
        let sprites = Sprites {
            bank,
            chip,
            shown: [bank::BLANK; 8],
        };
        let background = Chip::new(exec, backdrop::BYTES)?;
        let (list, layout) = copper::build(geometry, sprites.pointers());
        let mut copper = Chip::new(exec, 2 * list.len())?;
        copper.words().copy_from_slice(&list);
        let level = difficulty.level(drawn.clone());
        Some(Self {
            pits: level.pits(),
            level,
            drawn,
            difficulty,
            geometry,
            planes,
            sprites,
            background,
            copper,
            layout,
            board_planes: Chip::new(exec, scoreboard::geometry().bytes()),
            fixed: 0,
            painted: 0,
            dirty: 0,
            wiped: 0,
        })
    }

    /// Cambia la difficoltà: il livello si ridipinge da capo.
    pub fn choose(&mut self, difficulty: Difficulty) {
        if self.difficulty == difficulty {
            return;
        }
        self.difficulty = difficulty;
        self.level = difficulty.level(self.drawn.clone());
        self.pits = self.level.pits();
        if self.painted > 0 {
            self.dirty = self.geometry.bytes();
            self.wiped = 0;
        }
        self.painted = 0;
    }

    /// Dipinge il prossimo pezzo; `false` se è già tutto pronto.
    pub fn work(&mut self) -> bool {
        let pieces = self.sprites.bank.parts();
        if self.fixed < pieces {
            let Sprites { bank, chip, .. } = &mut self.sprites;
            bank.fill_part(chip.words(), self.fixed);
            self.fixed += 1;
        } else if self.fixed < pieces + backdrop::PARTS {
            backdrop::paint_part(self.background.bytes(), self.fixed - pieces);
            self.fixed += 1;
        } else if self.wiped < self.dirty {
            let end = (self.wiped + WIPE_BYTES).min(self.dirty);
            self.planes.bytes()[self.wiped..end].fill(0);
            self.wiped = end;
        } else if self.painted < level_parts(&self.level, &self.pits) {
            paint_part(
                self.planes.bytes(),
                self.geometry,
                &self.level,
                &self.pits,
                self.painted,
            );
            self.painted += 1;
        } else {
            return false;
        }
        true
    }
}
