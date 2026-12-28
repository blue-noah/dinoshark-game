//! La lista del copper: rifà lo schermo a ogni quadro.
//!
//! In cima imposta la finestra PAL in bassa risoluzione, i due playfield da quattro bitplane, il
//! livello davanti e lo sfondo dietro, gli otto sprite e i colori, a 24 bit come li ha l'AGA; poi,
//! riga dopo riga, cambia il colore di fondo, che fa il cielo, così fine che non si vedono le
//! strisce dei 12 bit dell'OCS, e all'inizio di ogni fascia dello sfondo il suo scorrimento. Le
//! sole parole che cambiano da un quadro all'altro sono gli scorrimenti e i puntatori dei bitplane:
//! [`aim`] le riscrive mentre il pennello è fuori dallo schermo.

use alloc::vec::Vec;

use crate::SCREEN_HEIGHT;
use crate::art::{BACKGROUND_COLORS, BANDS, DINOSHARK_COLORS, SCENERY_COLORS, halves, sky};
use crate::backdrop;
use crate::cast::{SLOTS, SPRITES};
use crate::planes::{Geometry, PLANES};
use crate::view::{FETCH_BYTES, Fetch};

/// I registri del chipset, come scostamento da `$DFF000`.
pub mod register {
    pub const DIWSTRT: u16 = 0x08E;
    pub const DIWSTOP: u16 = 0x090;
    pub const DDFSTRT: u16 = 0x092;
    pub const DDFSTOP: u16 = 0x094;
    pub const BPL1PTH: u16 = 0x0E0;
    pub const BPLCON0: u16 = 0x100;
    pub const BPLCON1: u16 = 0x102;
    pub const BPLCON2: u16 = 0x104;
    pub const BPLCON3: u16 = 0x106;
    pub const BPL1MOD: u16 = 0x108;
    pub const BPL2MOD: u16 = 0x10A;
    pub const BPLCON4: u16 = 0x10C;
    pub const SPR0PTH: u16 = 0x120;
    pub const COLOR00: u16 = 0x180;
    pub const FMODE: u16 = 0x1FC;
}

/// La fine della lista: aspetta una riga che non arriva mai.
pub const END: [u16; 2] = [0xFFFF, 0xFFFE];
/// Aspetta la fine della riga 255, dopo la quale il contatore delle righe ricomincia da 0.
const WRAP: [u16; 2] = [0xFFDF, 0xFFFE];
/// La prima riga della finestra PAL standard.
const TOP: i32 = 0x2C;
/// `BPLCON3` sull'AGA: il valore di base con il bordo nero (`BRDRBLNK`) e i colori del secondo
/// playfield dal 16 in poi (`PF2OF` = 4), e il bit che fa scrivere nei registri dei colori i 4 bit
/// bassi di ogni canale invece dei 4 alti. Il bordo è nero perché fuori dalla finestra Copperline
/// mostra il colore di fondo a 12 bit: il cielo lì sarebbe a strisce.
const BPLCON3: u16 = 0x1020;
const LOCT: u16 = 0x0200;
/// `BPLCON0`: otto bitplane (`BPU3`), due playfield (`DBLPF`), il colore, e `ECSENA`, senza il
/// quale `BRDRBLNK` non conta.
const BPLCON0: u16 = 0x0611;
/// Il primo colore dello sfondo: il secondo playfield usa i colori da 16 a 31, e il 16 è il suo
/// trasparente.
const BACKGROUND_COLOUR: usize = 17;

/// Dove stanno, nella lista, le parole che cambiano a ogni quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Il valore di `BPLCON1`.
    scroll: usize,
    /// Il valore di `BPL1PTH`; gli altri puntatori seguono, due parole di valore ogni quattro. I
    /// dispari, da `BPL1PT`, sono il livello, i pari lo sfondo.
    planes: usize,
    /// Per ogni fascia dello sfondo dopo la prima: il `BPL2MOD` della riga prima, che porta i
    /// puntatori dello sfondo dove legge la fascia, e il `BPLCON1` della sua prima riga.
    bands: [(usize, usize); BANDS.len()],
    /// La metà alta del primo colore degli animaletti; ogni colore occupa [`COLOUR_WORDS`] parole.
    critters: usize,
}

/// I banchi dei colori degli sprite, sopra i 64 dei bitplane: con `BPLCON4` = `$0054` i dispari, e
/// le coppie agganciate, usano i colori da 64 a 79, i pari quelli da 80 a 95.
const ODD_SPRITE_COLOURS: usize = 64;
const EVEN_SPRITE_COLOURS: usize = 80;
const BPLCON4: u16 = 0x0054;
/// `FMODE`: sprite larghi 32 punti, letti a parole lunghe; bitplane letti a 64 bit, che lasciano
/// liberi molti più cicli della memoria Chip al processore e al copper.
const FMODE: u16 = 0x0007;
/// L'inizio e la fine della lettura dei bitplane: sei blocchi da 64 punti, il primo prima del bordo.
const DDFSTRT: u16 = 0x0018;
const DDFSTOP: u16 = 0x00B8;

/// Il primo dei tre colori dello sprite `sprite`, da solo: ogni coppia ha quattro colori nel banco
/// del pari e quattro in quello del dispari, e il primo è il trasparente.
const fn critter_colour(sprite: usize) -> usize {
    let bank = if sprite % 2 == 0 {
        EVEN_SPRITE_COLOURS
    } else {
        ODD_SPRITE_COLOURS
    };
    bank + 4 * (sprite / 2) + 1
}
/// Le parole di un colore sopra il 31 nella lista: cinque `MOVE`, vedi [`List::colour`].
const COLOUR_WORDS: usize = 10;

/// La lista per i bitplane di `geometry`, con gli otto sprite agli indirizzi di Chip `sprites`. Lo
/// scorrimento e i bitplane si puntano poi con [`aim`].
#[must_use]
pub fn build(geometry: Geometry, sprites: [u32; 8]) -> (Vec<u16>, Layout) {
    let mut list = List(Vec::new());
    list.mov(register::DIWSTRT, 0x2C81);
    list.mov(register::DIWSTOP, 0x2CC1);
    // Sei blocchi da 64 punti, uno prima del bordo sinistro per lo scorrimento fine: vedi `Fetch`.
    list.mov(register::DDFSTRT, DDFSTRT);
    list.mov(register::DDFSTOP, DDFSTOP);
    // Due playfield da quattro bitplane, il livello davanti; gli sprite davanti a tutti e due; i
    // valori AGA di base, con lo sfondo nei colori da 16 e gli sprite larghi 32 punti nei colori
    // da 64 a 95.
    list.mov(register::BPLCON0, BPLCON0);
    let scroll = list.mov(register::BPLCON1, 0);
    list.mov(register::BPLCON2, 0x0224);
    list.mov(register::BPLCON3, BPLCON3);
    list.mov(register::BPLCON4, BPLCON4);
    list.mov(register::FMODE, FMODE);
    let modulo = u16::try_from(geometry.row_bytes - FETCH_BYTES).unwrap_or(0);
    list.mov(register::BPL1MOD, modulo);
    list.mov(register::BPL2MOD, BACK_MODULO);
    let planes = list.pointers(register::BPL1PTH, &[0; PLANES + backdrop::PLANES]);
    list.pointers(register::SPR0PTH, &sprites);
    for (index, colour) in SCENERY_COLORS.into_iter().enumerate() {
        list.colour(1 + index, colour);
    }
    for (index, colour) in BACKGROUND_COLORS.into_iter().enumerate() {
        list.colour(BACKGROUND_COLOUR + index, colour);
    }
    // Il dinoshark, nella coppia agganciata 0 e 1, usa i colori da 65 a 71: gli altri del banco
    // restano agli sprite dispari degli animaletti.
    for (index, colour) in DINOSHARK_COLORS.into_iter().enumerate() {
        list.colour(ODD_SPRITE_COLOURS + 1 + index, colour);
    }
    let mut critters = None;
    for sprite in SPRITES {
        let first = critter_colour(sprite);
        for index in first..first + 3 {
            let at = list.colour(index, 0);
            critters.get_or_insert(at);
        }
    }
    let critters = critters.unwrap_or(0);
    let bands = list.lines();
    list.0.extend(END);
    (
        list.0,
        Layout {
            scroll,
            planes,
            bands,
            critters,
        },
    )
}

/// Dà agli sprite degli animaletti, nell'ordine di [`SPRITES`], i loro tre colori.
pub fn paint_critters(words: &mut [u16], layout: Layout, colours: [[u32; 3]; SLOTS]) {
    for (index, colour) in colours.into_iter().flatten().enumerate() {
        let (high, low) = halves(colour);
        let at = layout.critters + COLOUR_WORDS * index;
        words[at] = high;
        words[at + 4] = low;
    }
}

/// Il modulo dei bitplane dello sfondo, fuori dai cambi di fascia.
#[allow(clippy::cast_possible_truncation)]
const BACK_MODULO: u16 = (backdrop::ROW_BYTES - FETCH_BYTES) as u16;

/// Dove guardano i due playfield in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aim {
    /// I bitplane del livello, in Chip, e come leggerli.
    pub planes: u32,
    pub front: Fetch,
    /// I bitplane dello sfondo, in Chip, e come leggere ogni sua fascia.
    pub background: u32,
    pub back: [Fetch; BANDS.len()],
}

/// Punta la lista `words` sui bitplane del livello e dello sfondo, come dice `aim`.
pub fn aim(words: &mut [u16], layout: Layout, geometry: Geometry, aim: Aim) {
    words[layout.scroll] = aim.front.front() | aim.back[0].back();
    let mut point = |plane: usize, address: u32| {
        let at = layout.planes + 4 * plane;
        words[at] = high(address);
        words[at + 2] = low(address);
    };
    let plane_bytes = u32::try_from(geometry.plane_bytes()).unwrap_or(0);
    let front = u32::try_from(aim.front.offset).unwrap_or(0);
    let back = u32::try_from(aim.back[0].offset).unwrap_or(0);
    let back_bytes = u32::try_from(backdrop::PLANE_BYTES).unwrap_or(0);
    for plane in 0..PLANES {
        let index = u32::try_from(plane).unwrap_or(0);
        point(2 * plane, aim.planes + index * plane_bytes + front);
        point(2 * plane + 1, aim.background + index * back_bytes + back);
    }
    for band in 1..BANDS.len() {
        let (modulo, scroll) = layout.bands[band];
        let jump = aim.back[band].offset.cast_signed() - aim.back[band - 1].offset.cast_signed();
        let value = i32::from(BACK_MODULO) + i32::try_from(jump).unwrap_or(0);
        words[modulo] = u16::try_from(value.rem_euclid(0x1_0000)).unwrap_or(0);
        words[scroll] = aim.front.front() | aim.back[band].back();
    }
}

fn high(address: u32) -> u16 {
    u16::try_from(address >> 16).unwrap_or(0)
}

fn low(address: u32) -> u16 {
    u16::try_from(address & 0xFFFF).unwrap_or(0)
}

/// Una lista in costruzione.
struct List(Vec<u16>);

impl List {
    /// Aggiunge `MOVE value, register`; restituisce dove sta il valore.
    fn mov(&mut self, register: u16, value: u16) -> usize {
        self.0.extend([register, value]);
        self.0.len() - 1
    }

    /// Aggiunge i puntatori a 32 bit da `first` in poi, metà alta e metà bassa; restituisce dove
    /// sta la metà alta del primo.
    fn pointers(&mut self, first: u16, addresses: &[u32]) -> usize {
        let start = self.0.len() + 1;
        for (register, address) in (first..).step_by(4).zip(addresses) {
            self.mov(register, high(*address));
            self.mov(register + 2, low(*address));
        }
        start
    }

    /// Il colore `index` a 24 bit: i 4 bit alti di ogni canale, poi, con `LOCT`, i 4 bassi.
    ///
    /// I registri dei colori sono 32: i 256 colori dell'AGA stanno in otto banchi, scelti dai tre bit
    /// alti di `BPLCON3`. Sopra il 31 si sceglie prima il banco. Restituisce dove sta la metà alta;
    /// quella bassa è quattro parole dopo.
    fn colour(&mut self, index: usize, colour: u32) -> usize {
        let offset = u16::try_from(2 * (index % 32)).unwrap_or(0);
        let bank = u16::try_from(index / 32).unwrap_or(0) << 13;
        let (high, low) = halves(colour);
        if bank != 0 {
            self.mov(register::BPLCON3, BPLCON3 | bank);
        }
        let at = self.mov(register::COLOR00 + offset, high);
        self.mov(register::BPLCON3, BPLCON3 | bank | LOCT);
        self.mov(register::COLOR00 + offset, low);
        self.mov(register::BPLCON3, BPLCON3);
        at
    }

    /// Le righe dello schermo: il colore di fondo di ognuna, che fa il cielo, cambiato solo quando
    /// cambia, e gli scorrimenti delle fasce dello sfondo. Restituisce, per ogni fascia, dove stanno
    /// il suo `BPL2MOD` e il suo `BPLCON1`.
    fn lines(&mut self) -> [(usize, usize); BANDS.len()] {
        let mut bands = [(0, 0); BANDS.len()];
        let mut current = sky(0);
        self.colour(0, current);
        let mut wrapped = false;
        for line in 1..SCREEN_HEIGHT {
            let colour = sky(line);
            let at = usize::try_from(line).unwrap_or(0);
            let starts = (1..BANDS.len()).find(|&band| BANDS[band].line == at);
            let next = (1..BANDS.len()).find(|&band| BANDS[band].line == at + 1);
            if colour == current && starts.is_none() && next.is_none() {
                continue;
            }
            let beam = TOP + line;
            if beam > 255 && !wrapped {
                self.0.extend(WRAP);
                wrapped = true;
            }
            let row = u16::try_from(beam & 0xFF).unwrap_or(0);
            self.0.extend([row << 8 | 0x07, 0xFFFE]);
            // Prima lo scorrimento, che deve arrivare prima dei punti della riga.
            if let Some(band) = starts {
                bands[band].1 = self.mov(register::BPLCON1, 0);
                self.mov(register::BPL2MOD, BACK_MODULO);
            }
            if let Some(band) = next {
                bands[band].0 = self.mov(register::BPL2MOD, BACK_MODULO);
            }
            if colour != current {
                current = colour;
                self.colour(0, colour);
            }
        }
        bands
    }
}

#[cfg(test)]
mod tests;
