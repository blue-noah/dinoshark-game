//! Lo schermo del gioco: le caselle del livello, che entrano mentre si cammina, e la luce della giornata.

use super::assets::{CELLS_PAGE, SHEET_PAGE, WORLDS, World};
use super::cast;
use super::vdp::{self, Copy};
use crate::ring::Ring;

/// Nessuna casella, nelle mappe (`msx/artgen/src/cells.rs`).
const NONE: u8 = 0xFF;

pub struct Scene {
    /// Il posto che sta nella VRAM.
    world: Option<&'static World>,
    /// Il livello, tra quelli del posto.
    level: u8,
    ring: Ring,
    /// La coppia di colonne della mappa che sta in `cells`: 16 byte a colonna.
    pair: u8,
    cells: [u8; 32],
    /// La casella che manca ancora sopra quella appena copiata: quale e dove.
    front: Option<(u8, (u8, u8, u8))>,
    moment: u8,
}

impl Scene {
    pub const fn new() -> Self {
        Self {
            world: None,
            level: 0,
            ring: Ring::new(0),
            pair: NONE,
            cells: [0; 32],
            front: None,
            moment: NONE,
        }
    }

    /// Porta nella VRAM i disegni di `world`, se non ci sono già: un secondo scarso, a schermo spento.
    pub fn travel(&mut self, world: &'static World) {
        if self.world.is_none_or(|old| !core::ptr::eq(old, world)) {
            world.sheet.load(SHEET_PAGE);
            world.cells.load(CELLS_PAGE);
            cast::open(world.frames);
            self.world = Some(world);
        }
    }

    /// Il livello numero `level` di questo posto, largo `width` colonne: non c'è ancora niente.
    pub fn open(&mut self, level: u8, width: u8) {
        self.level = level;
        self.ring = Ring::new(width);
        self.pair = NONE;
        self.front = None;
        self.moment = NONE;
    }

    fn world(&self) -> &'static World {
        self.world.unwrap_or(&WORLDS[0])
    }

    /// Se il motore dei comandi è fermo gli dà la prossima copia che serve, con la prima colonna visibile
    /// `first`. Costa poco: il gioco la chiama spesso mentre pensa. Restituisce se c'è ancora da fare.
    #[inline(never)]
    pub fn pump(&mut self, first: u8) -> bool {
        if !vdp::idle() {
            return true;
        }
        if let Some((cell, to)) = self.front.take() {
            vdp::copy(place(cell), to, (32, 32), Copy::Stamp);
            return true;
        }
        let Some((column, row)) = self.ring.next(first) else {
            return false;
        };
        if self.pair != column >> 1 {
            self.pair = column >> 1;
            self.world()
                .map(self.level)
                .read(u16::from(self.pair) * 32, &mut self.cells);
        }
        let at = usize::from((column & 1) << 4 | row << 1);
        let &[back, front] = self.cells.get(at..at + 2).unwrap_or(&[0; 2]) else {
            return false;
        };
        let to = ((column & 7) << 5, column >> 3 & 1, row << 5);
        if back == NONE {
            vdp::copy(place(front), to, (32, 32), Copy::Whole);
        } else {
            vdp::copy(place(back), to, (32, 32), Copy::Whole);
            if front != NONE {
                self.front = Some((front, to));
            }
        }
        true
    }

    /// Aspetta che le colonne attorno a `first` ci siano tutte.
    pub fn fill(&mut self, first: u8) {
        while self.pump(first) {}
        while !vdp::idle() {}
    }

    /// Se quelle che si vedono ci sono.
    pub fn covers(&self, first: u8) -> bool {
        self.front.is_none() && self.ring.covers(first)
    }

    /// La luce del momento `moment` della giornata.
    pub fn light(&mut self, moment: u8) {
        if self.moment != moment {
            self.moment = moment;
            self.world()
                .palettes
                .blocks(moment * 3, 768)
                .load_palette(0);
        }
    }
}

/// Dove sta la casella `cell` nella VRAM: dopo le prime 64, che riempiono la loro pagina, c'è una fila sotto
/// gli sprite.
fn place(cell: u8) -> (u8, u8, u8) {
    let left = (cell & 7) << 5;
    if cell < 64 {
        (left, CELLS_PAGE, (cell >> 3) << 5)
    } else {
        (left, SHEET_PAGE, 216)
    }
}
