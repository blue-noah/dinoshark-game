//! La lista del copper: rifà lo schermo a ogni quadro.
//!
//! In cima imposta la finestra PAL in bassa risoluzione, i due playfield da quattro bitplane, il
//! livello davanti e lo sfondo dietro, gli otto sprite e i colori, a 24 bit come li ha l'AGA; poi,
//! riga dopo riga, cambia il colore di fondo, che fa il cielo, così fine che non si vedono le
//! strisce dei 12 bit dell'OCS, e all'inizio di ogni fascia dello sfondo il suo scorrimento. Le
//! sole parole che cambiano da un quadro all'altro sono gli scorrimenti, i puntatori dei bitplane e
//! la riga in cui comincia ogni fascia: [`aim`] le riscrive mentre il pennello è fuori dallo schermo.
//!
//! Quando lo schermo sale le fasce scendono (ADR 0054), quindi una fascia può cominciare in una
//! riga qualsiasi di una finestra. Ogni riga della finestra ha due posti: valgono per il cambio di
//! fascia nella riga giusta, e nelle altre scrivono in un registro che non fa niente.

use alloc::vec::Vec;

use crate::art::{
    BANDS, BEACH, Backcloth, MOST_LIFT, Moment, SCENERY_COLORS, SPRITE_COLORS, halves,
};
use crate::backdrop;
use crate::cast::{REUSES, Reuses, SLOTS};
use crate::heaven::{self, DISC, RIM, STAR};
use crate::light::{hazy, sky_lines, tint};
use crate::planes::{Geometry, PLANES};
use crate::pool;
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
    pub const SPR0POS: u16 = 0x140;
    pub const COLOR00: u16 = 0x180;
    pub const FMODE: u16 = 0x1FC;
    /// Non fa niente.
    pub const NO_OP: u16 = 0x1FE;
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
const BPLCON3: u16 = SLOT_BASES[0];
const LOCT: u16 = 0x0200;
/// `BPLCON0`: otto bitplane (`BPU3`), due playfield (`DBLPF`), il colore, e `ECSENA`, senza il
/// quale `BRDRBLNK` non conta.
const BPLCON0: u16 = 0x0611;
/// Le due tavolozze dello sfondo: il secondo playfield usa i colori da 16 a 31 (`PF2OF` = 4) o da
/// 32 a 47 (`PF2OF` = 5), e il primo di ognuna è il suo trasparente. Le fasce le usano a turno:
/// mentre si vede una, il copper carica nell'altra i colori della fascia dopo (ADR 0034).
const SLOT_BASES: [u16; 2] = [0x1020, 0x1420];
const SLOT_COLOURS: [usize; 2] = [17, 33];
/// I colori di una fascia dello sfondo.
const BAND_COLOURS: usize = 15;

/// Dove stanno, nella lista, le parole che cambiano a ogni quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Lo sfondo per cui è fatta la lista.
    pub cloth: &'static Backcloth,
    /// Il valore di `BPLCON1`.
    scroll: usize,
    /// Il valore di `SPR0PTH`; gli altri puntatori degli sprite seguono, come quelli dei bitplane.
    sprites_at: usize,
    /// Il valore di `BPL1PTH`; gli altri puntatori seguono, due parole di valore ogni quattro. I
    /// dispari, da `BPL1PT`, sono il livello, i pari lo sfondo.
    planes: usize,
    /// Il valore di `BPL1MOD`, il modulo dei bitplane davanti.
    modulo: usize,
    /// Per ogni fascia dello sfondo dopo la prima, il primo posto della sua finestra, nella riga
    /// prima di quella in cui comincia quando è più in alto; le altre righe seguono ogni
    /// [`window_step`] parole.
    windows: [usize; BANDS],
    /// Di quante righe è scesa adesso ogni fascia.
    drops: [usize; BANDS],
    /// Le metà alte dei colori che cambiano con la luce: il cielo di ogni riga, lo scenario, ogni
    /// fascia dello sfondo e gli sprite. La metà bassa è sempre quattro parole dopo.
    sky: [u16; SKY_LINES],
    scenery: [u16; SCENERY_COLORS.len()],
    background: [[u16; BAND_COLOURS]; BANDS],
    sprites: [u16; SPRITE_COLORS.len()],
    /// Dove comincia ogni striscia del riflesso sul mare: la sua prima attesa.
    glints: [u16; GLINTS],
    /// Dove comincia la parte dell'acqua delle buche: la sua prima attesa.
    pool: usize,
    /// I posti per far ripartire una coppia di sprite: le righe, dove stanno e quali sono in uso.
    reuses: Reuses,
    reuses_at: [u16; REUSES],
    reused: [Option<usize>; SLOTS],
}

impl Layout {
    /// Il posto del primo colore dell'acqua nella riga `row` di [`pool::LINES`].
    #[must_use]
    pub fn pool_line(&self, row: usize) -> usize {
        let wrap = if row < POOL_WRAP { 0 } else { WRAP.len() };
        self.pool + POOL_STEP * row + wrap + 3
    }

    /// Le righe dell'acqua da `first` in poi, una ogni `step`, nei due tratti prima e dopo l'attesa della riga 255:
    /// per ognuno le righe e il posto della prima, come in [`Self::pool_line`]. Le altre stanno
    /// ogni `step` volte [`POOL_STEP`] parole.
    #[must_use]
    pub fn pool_runs(&self, first: usize, step: usize) -> [(core::ops::Range<usize>, usize); 2] {
        let after = if first < POOL_WRAP {
            first + (POOL_WRAP - first).div_ceil(step) * step
        } else {
            first
        };
        [
            (first..POOL_WRAP.max(first), self.pool_line(first)),
            (after..pool::LINES, self.pool_line(after)),
        ]
    }

    /// Le righe in cui una coppia di sprite può ripartire.
    #[must_use]
    pub fn reuses(&self) -> &Reuses {
        &self.reuses
    }

    /// Di quante righe è sceso il mare.
    #[must_use]
    pub const fn sea_drop(&self) -> usize {
        self.drops[SEA]
    }

    /// Il colore `pen` della fascia `band`, contato da 1, com'è adesso nella lista `words`.
    #[must_use]
    pub fn colour(&self, words: &[u16], band: usize, pen: usize) -> u32 {
        let at = usize::from(self.background[band][pen - 1]);
        whole(words[at], words[at + 4])
    }

    /// Fa cominciare nei punti `clocks` le parti della striscia `index` del riflesso.
    pub fn aim_glint(&self, words: &mut [u16], index: usize, clocks: [u16; 4]) {
        let at = usize::from(self.glints[index]);
        let row = beam(glint_line(index), 0) & 0xFF00;
        let Some(part) = words.get_mut(at..at + GLINT_WORDS) else {
            return;
        };
        for (step, clock) in clocks.into_iter().enumerate() {
            part[4 * step] = row | clock;
        }
    }

    /// Dà alla striscia `index` i suoi colori; con `None` la spegne.
    pub fn paint_glint(&self, words: &mut [u16], index: usize, ink: Option<&Ink>) {
        let at = usize::from(self.glints[index]);
        let Some(part) = words.get_mut(at..at + GLINT_WORDS) else {
            return;
        };
        let Some(ink) = ink else {
            for register in GLINT_MOVES {
                part[register] = register::NO_OP;
            }
            return;
        };
        for (register, value) in GLINT_MOVES.into_iter().zip(ink.values) {
            part[register] = ink.register;
            part[register + 1] = value;
        }
    }
}

#[cfg(test)]
impl Layout {
    /// Dove comincia la striscia `index` del riflesso.
    pub(crate) fn glint(&self, index: usize) -> usize {
        usize::from(self.glints[index])
    }
}

/// I colori di una striscia del riflesso, già nelle parole del copper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink {
    /// Il registro del colore che cambia.
    register: u16,
    /// L'alone, il centro, ancora l'alone e l'acqua. Accesi bastano i 12 bit alti, che il chipset copia nei
    /// bassi; l'acqua li ha tutti.
    values: [u16; 5],
}

impl Ink {
    /// La striscia che cambia il colore `pen` del mare, che è `water`.
    #[must_use]
    pub fn new(pen: usize, rim: u32, core: u32, water: u32) -> Self {
        let offset = u16::try_from(2 * (SLOT_COLOURS[SEA % 2] + pen - 1)).unwrap_or(0);
        let (rim, (high, low)) = (halves(rim).0, halves(water));
        Self {
            register: register::COLOR00 + offset,
            values: [rim, halves(core).0, rim, high, low],
        }
    }
}

/// Il punto `x` dello schermo come lo conta il copper.
#[must_use]
pub fn clock(x: i32) -> u16 {
    beam(0, x) & 0xFF
}

/// La fascia del mare, e le strisce del riflesso del sole: nelle righe della finestra del mare e in
/// quelle libere sotto. In mezzo il copper carica la tavolozza delle dune e non fa in tempo; più giù
/// ci sono le dune.
const SEA: usize = 2;
const GLINT_WINDOW: usize = window_rows(&BEACH, SEA);
const GLINT_FIRST: usize = BEACH.bands[SEA].line - 1;
const GLINT_BELOW: core::ops::Range<usize> =
    GLINT_FIRST + GLINT_WINDOW + 2..BEACH.bands[SEA + 1].line - 1;
pub const GLINTS: usize = GLINT_WINDOW + GLINT_BELOW.end - GLINT_BELOW.start;
/// Le parole di una striscia: quattro attese, ognuna con la sua `MOVE`, e le altre tre `MOVE` dell'acqua.
const GLINT_WORDS: usize = 4 * 4 + 3 * 2;
/// Dove stanno, in una striscia, i registri dei suoi colori.
const GLINT_MOVES: [usize; 5] = [2, 6, 10, 14, 18];

/// La riga dello schermo della striscia `index` di [`GLINTS`].
#[must_use]
pub const fn glint_line(index: usize) -> usize {
    if index < GLINT_WINDOW {
        GLINT_FIRST + index
    } else {
        GLINT_BELOW.start + index - GLINT_WINDOW
    }
}

/// La striscia della riga `line`, se ce n'è una.
#[must_use]
pub const fn glint_at(line: usize) -> Option<usize> {
    if line >= GLINT_FIRST && line < GLINT_FIRST + GLINT_WINDOW {
        Some(line - GLINT_FIRST)
    } else if line >= GLINT_BELOW.start && line < GLINT_BELOW.end {
        Some(GLINT_WINDOW + line - GLINT_BELOW.start)
    } else {
        None
    }
}

/// Quante righe ha la finestra della fascia `band` di `cloth`: vedi [`window`].
const fn window_rows(cloth: &Backcloth, band: usize) -> usize {
    backdrop::drop(cloth.bands[band], MOST_LIFT) + 2
}

/// La prima parola di un'attesa del punto `x` nella riga `line`, che sta prima della 255 del pennello. Il
/// copper conta 2 punti alla volta e cambia il colore qualche punto dopo.
fn beam(line: usize, x: i32) -> u16 {
    let row = u16::try_from(TOP + i32::try_from(line).unwrap_or(0)).unwrap_or(0) & 0xFF;
    let clock = u16::try_from((x + LEFT - COPPER_DELAY) / 2).unwrap_or(0);
    row << 8 | clock & 0xFE | 1
}
/// Il punto del pennello del bordo sinistro dello schermo, e quanti punti passano tra la fine
/// dell'attesa e il colore nuovo.
const LEFT: i32 = 0x81;
const COPPER_DELAY: i32 = 16;

/// Il colore a 24 bit dalle sue due metà.
fn whole(high: u16, low: u16) -> u32 {
    [8, 4, 0].into_iter().fold(0, |out, shift| {
        let nibble = |half: u16| u32::from(half >> shift & 0xF);
        out << 8 | nibble(high) << 4 | nibble(low)
    })
}

/// Le parole di una riga dell'acqua e della terra: l'attesa e dodici `MOVE`; e la riga dell'acqua prima della quale il
/// contatore delle righe ricomincia da 0.
pub const POOL_STEP: usize = 2 + 12 * 2;
#[allow(clippy::cast_sign_loss)]
const POOL_WRAP: usize = (256 - TOP) as usize - pool::FIRST;
/// Le righe in cui si può vedere il cielo: più giù lo coprono le dune.
const SKY_LINES: usize = pool::FIRST;
/// L'attesa della prima riga dell'acqua.
#[allow(clippy::cast_possible_truncation)]
const POOL_WAIT: u16 = ((TOP as u16 + pool::FIRST as u16) & 0xFF) << 8 | 0x07;

/// I colori delle coppie di sprite agganciati, sopra i 64 dei bitplane: con `BPLCON4` = `$0054`
/// sono quelli da 64 a 79, il primo trasparente.
const SPRITE_COLOURS: usize = 64;
const BPLCON4: u16 = 0x0054;
/// `FMODE`: sprite larghi 64 punti e bitplane letti a 64 bit, che lasciano liberi molti più cicli
/// della memoria Chip al processore e al copper.
const FMODE: u16 = 0x000F;
/// L'inizio e la fine della lettura dei bitplane: sei blocchi da 64 punti, il primo prima del bordo.
const DDFSTRT: u16 = 0x0018;
const DDFSTOP: u16 = 0x00B8;

/// La riga del pennello da cui il copper legge la lista. Riparte dalla 0, ma aspetta: così il processore
/// ha qualche riga in più, sotto lo schermo, per mettere scorrimento e sprite insieme. Deve finire con gli
/// indirizzi degli sprite prima della 25, dove il chipset li usa.
const START: u16 = 18;
const _: () = assert!(START < 25);

/// Le parole della lista più lunga, quella del mare: una lista nuova sta nella memoria di quella di prima.
pub const MOST_WORDS: usize = 6300;

/// La lista per i bitplane di `geometry` davanti allo sfondo `cloth`, con gli otto sprite agli indirizzi di Chip `sprites`. Lo
/// scorrimento e i bitplane si puntano poi con [`aim`], i colori con [`light`].
#[must_use]
pub fn build(
    geometry: Geometry,
    sprites: [u32; 8],
    cloth: &'static Backcloth,
) -> (Vec<u16>, Layout) {
    let mut list = List(Vec::with_capacity(MOST_WORDS), BPLCON3);
    let mut layout = Layout {
        cloth,
        scroll: 0,
        sprites_at: 0,
        planes: 0,
        modulo: 0,
        windows: [0; BANDS],
        drops: [0; BANDS],
        sky: [0; SKY_LINES],
        scenery: [0; SCENERY_COLORS.len()],
        background: [[0; BAND_COLOURS]; BANDS],
        sprites: [0; SPRITE_COLORS.len()],
        glints: [0; GLINTS],
        pool: 0,
        reuses: reuses(cloth),
        reuses_at: [0; REUSES],
        reused: [None; SLOTS],
    };
    list.0.extend([START << 8 | 0x07, 0xFFFE]);
    list.mov(register::DIWSTRT, 0x2C81);
    list.mov(register::DIWSTOP, 0x2CC1);
    // Sei blocchi da 64 punti, uno prima del bordo sinistro per lo scorrimento fine: vedi `Fetch`.
    list.mov(register::DDFSTRT, DDFSTRT);
    list.mov(register::DDFSTOP, DDFSTOP);
    // Due playfield da quattro bitplane, il livello davanti; gli sprite davanti a tutti e due; i
    // valori AGA di base, con lo sfondo nei colori da 16 e gli sprite larghi 64 punti nei colori
    // da 64 a 95.
    list.mov(register::BPLCON0, BPLCON0);
    layout.scroll = list.mov(register::BPLCON1, 0);
    list.mov(register::BPLCON2, 0x0224);
    list.mov(register::BPLCON3, BPLCON3);
    list.mov(register::BPLCON4, BPLCON4);
    list.mov(register::FMODE, FMODE);
    layout.modulo = list.mov(register::BPL1MOD, front_modulo(geometry));
    list.mov(register::BPL2MOD, BACK_MODULO);
    layout.planes = list.pointers(register::BPL1PTH, &[0; PLANES + backdrop::PLANES]);
    layout.sprites_at = list.pointers(register::SPR0PTH, &sprites);
    for (index, at) in layout.scenery.iter_mut().enumerate() {
        *at = place(list.colour(1 + index, 0));
    }
    // Le prime due fasce nelle due tavolozze; le altre le carica il copper strada facendo.
    for (band, places) in layout.background.iter_mut().enumerate().take(2) {
        *places = list.palette(band);
    }
    // Tutte le coppie agganciate, dinoshark e animaletti, usano i colori da 65 a 79.
    for (index, at) in layout.sprites.iter_mut().enumerate() {
        *at = place(list.colour(SPRITE_COLOURS + 1 + index, 0));
    }
    list.lines(&mut layout);
    list.pool(&mut layout);
    list.0.extend(END);
    (list.0, layout)
}

/// Il modulo dei bitplane davanti, quando sono quelli di `geometry`.
fn front_modulo(geometry: Geometry) -> u16 {
    u16::try_from(geometry.row_bytes - FETCH_BYTES).unwrap_or(0)
}

/// Un posto nella lista, che è sempre più corta di 65 536 parole.
fn place(at: usize) -> u16 {
    u16::try_from(at).unwrap_or(0)
}

/// Scrive il colore `colour` al posto `at`: la metà alta lì, la bassa quattro parole dopo.
fn put(words: &mut [u16], at: usize, colour: u32) {
    let (high, low) = halves(colour);
    words[at] = high;
    words[at + 4] = low;
}

/// Le parti in cui si dà la luce a una lista, una per quadro: quattro quarti di cielo preparati da parte, il cielo
/// tutto insieme, lo scenario con gli sprite, poi una fascia dello sfondo alla volta.
pub const LIGHT_PARTS: usize = FRONT_PART + 1 + BANDS;
const SKY_PARTS: usize = 4;
/// La parte dello scenario e degli sprite.
pub const FRONT_PART: usize = SKY_PARTS + 1;

/// Il cielo del prossimo momento, riga per riga, già nelle due metà dei registri. Calcolarlo è lungo e copiarlo
/// no: si prepara a pezzi e si mostra tutto insieme, senza uno scalino tra la luce nuova e la vecchia.
#[derive(Debug)]
pub struct Shades([(u16, u16); SKY_LINES]);

impl Default for Shades {
    fn default() -> Self {
        Self([(0, 0); SKY_LINES])
    }
}

/// Dà ai colori della lista la luce del momento `moment`, tutta insieme.
pub fn light(words: &mut [u16], layout: &Layout, shades: &mut Shades, moment: Moment) {
    for part in 0..LIGHT_PARTS {
        light_part(words, layout, shades, moment, part);
    }
}

/// Dà ai colori della lista la luce del momento `moment`, solo nella parte `part` di
/// [`LIGHT_PARTS`]. Tutto insieme è troppo per un quadro dell'A1200 di serie.
pub fn light_part(
    words: &mut [u16],
    layout: &Layout,
    shades: &mut Shades,
    moment: Moment,
    part: usize,
) {
    if part < SKY_PARTS {
        let quarter = SKY_LINES / SKY_PARTS;
        let first = part * quarter;
        let lines = i32::try_from(first).unwrap_or(0)..i32::try_from(first + quarter).unwrap_or(0);
        let mut places = shades.0[first..first + quarter].iter_mut();
        sky_lines(layout.cloth, moment, lines, |high, low| {
            if let Some(place) = places.next() {
                *place = (high, low);
            }
        });
    } else if part == SKY_PARTS {
        for (&(high, low), at) in shades.0.iter().zip(&layout.sky) {
            if let Some(place) = words.get_mut(usize::from(*at)..=usize::from(*at) + 4) {
                place[0] = high;
                place[4] = low;
            }
        }
    } else if part == FRONT_PART {
        for (colour, at) in SCENERY_COLORS.into_iter().zip(layout.scenery) {
            put(words, usize::from(at), tint(colour, moment.light));
        }
        for (colour, at) in SPRITE_COLORS.into_iter().zip(layout.sprites) {
            put(words, usize::from(at), tint(colour, moment.light));
        }
    } else if let Some(band) = layout.cloth.bands.get(part - FRONT_PART - 1) {
        let index = part - FRONT_PART - 1;
        let light = hazy(moment, band.haze);
        for (colour, at) in layout.cloth.colors[index]
            .into_iter()
            .zip(layout.background[index])
        {
            put(words, usize::from(at), tint(colour, light));
        }
        // Tre colori della prima fascia e due della seconda sono del cielo, che la luce non tinge.
        if index < heaven::BANDS {
            let heaven = [(STAR, moment.star), (RIM, moment.rim), (DISC, moment.disc)];
            for (pen, colour) in heaven.into_iter().skip(index) {
                put(
                    words,
                    usize::from(layout.background[index][pen - 1]),
                    colour,
                );
            }
        }
    }
}

/// Punta gli otto sprite della lista `words` sugli indirizzi di Chip `sprites`.
pub fn point_sprites(words: &mut [u16], layout: &Layout, sprites: [u32; 8]) {
    for (index, address) in sprites.into_iter().enumerate() {
        let at = layout.sprites_at + 4 * index;
        words[at] = high(address);
        words[at + 2] = low(address);
    }
}

/// Le `MOVE` che fanno ripartire una coppia di sprite: per ognuno dei due il puntatore ai dati, la posizione e
/// l'altezza.
const REUSE_MOVES: usize = 2 * 4;
/// Ogni quante righe c'è un posto per farla ripartire.
const REUSE_PACE: usize = 6;

/// Le righe per lo sfondo `cloth`: una ogni [`REUSE_PACE`], e due prima e due dopo quelle in cui non si può. Dove
/// può cominciare una fascia le parole di ogni riga sono contate: lì c'è un posto solo nell'ultima, in ogni riga.
#[must_use]
pub fn reuses(cloth: &Backcloth) -> Reuses {
    let busy = |line: usize| {
        let middle = |line| window(cloth, line).is_some_and(|(band, _)| band + 1 < BANDS);
        // La tavolozza della fascia dopo si carica fino alla riga dopo la finestra.
        cloth.sea && glint_at(line).is_some() || middle(line) || middle(line - 1)
    };
    let last_band = |line| window(cloth, line).is_some_and(|(band, _)| band + 1 == BANDS);
    let mut out = Reuses::default();
    let mut last = 0;
    for line in 2..SKY_LINES {
        let edge = (line.saturating_sub(2).max(1)..line + 3).any(busy);
        let wanted = last_band(line) || !busy(line) && (edge || line >= last + REUSE_PACE);
        if wanted {
            out.push(u8::try_from(line).unwrap_or(0));
            last = line;
        }
    }
    out
}

/// Una coppia di sprite che riparte più in basso, quando il primo disegno è finito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Again {
    /// In quale dei posti di [`Reuses`].
    pub place: usize,
    /// Lo sprite pari della coppia.
    pub first: usize,
    /// Gli indirizzi di Chip dei dati dei due sprite, dopo le parole di controllo, e quelle parole.
    pub data: [u32; 2],
    pub controls: [[u16; 2]; 2],
}

/// Scrive nella lista `words` le coppie che ripartono in questo quadro, e toglie quelle del quadro prima.
pub fn reuse(words: &mut [u16], layout: &mut Layout, again: [Option<Again>; SLOTS]) {
    for place in layout.reused.iter_mut().filter_map(Option::take) {
        let at = usize::from(layout.reuses_at[place]);
        for register in words[at..at + 2 * REUSE_MOVES].iter_mut().step_by(2) {
            *register = register::NO_OP;
        }
    }
    for (used, again) in layout.reused.iter_mut().zip(again) {
        let Some(again) = again else {
            continue;
        };
        let mut at = usize::from(layout.reuses_at[again.place]);
        for (piece, (data, [position, control])) in
            again.data.into_iter().zip(again.controls).enumerate()
        {
            let sprite = u16::try_from(again.first + piece).unwrap_or(0);
            let (pointer, place) = (
                register::SPR0PTH + 4 * sprite,
                register::SPR0POS + 8 * sprite,
            );
            // Per ultima l'altezza: da lì in poi lo sprite aspetta la sua riga.
            let moves = [
                (pointer, high(data)),
                (pointer + 2, low(data)),
                (place, position),
                (place + 2, control),
            ];
            for (register, value) in moves {
                words[at] = register;
                words[at + 1] = value;
                at += 2;
            }
        }
        *used = Some(again.place);
    }
}

/// Il modulo dei bitplane dello sfondo, fuori dai cambi di fascia.
#[allow(clippy::cast_possible_truncation)]
const BACK_MODULO: u16 = (backdrop::ROW_BYTES - FETCH_BYTES) as u16;

/// Le parole di una riga di una finestra: l'attesa, i due posti e le quattro `MOVE` del cielo.
const WINDOW_STEP: usize = 2 + 2 * 2 + 4 * 2;

/// Le parole di una riga della finestra della fascia `band` di `cloth`: in quella del mare c'è anche il riflesso,
/// e nell'ultima un posto per far ripartire gli sprite.
const fn window_step(cloth: &Backcloth, band: usize) -> usize {
    if cloth.sea && band == SEA {
        WINDOW_STEP + GLINT_WORDS
    } else if band == BANDS - 1 {
        WINDOW_STEP + 2 * REUSE_MOVES
    } else {
        WINDOW_STEP
    }
}
/// Dal primo posto di una riga ai suoi due valori di `BPLCON3`, dentro le `MOVE` del cielo.
const WINDOW_CONTROLS: [usize; 2] = [4 + 3, 4 + 7];
/// E a quelli della striscia del riflesso, che viene dopo.
const GLINT_CONTROLS: [usize; 2] = [4 + 8 + 17, 4 + 8 + 21];

/// La fascia di `cloth` la cui finestra comprende la riga `line`, e se la riga ne è l'ultima.
fn window(cloth: &Backcloth, line: usize) -> Option<(usize, bool)> {
    (1..BANDS).find_map(|band| {
        let first = cloth.bands[band].line - 1;
        let last = first + window_rows(cloth, band) - 1;
        (first..=last)
            .contains(&line)
            .then_some((band, line == last))
    })
}

/// Fa cominciare la fascia `band` di `cloth` `drop` righe sotto la sua prima riga, invece che `old` righe sotto:
/// riscrive i registri dei posti e la tavolozza delle righe in mezzo.
fn slide(
    words: &mut [u16],
    cloth: &Backcloth,
    (start, band): (usize, usize),
    old: usize,
    drop: usize,
) {
    let at = |row: usize| start + window_step(cloth, band) * row;
    words[at(old)] = register::NO_OP;
    words[at(old + 1)] = register::NO_OP;
    words[at(old + 1) + 2] = register::NO_OP;
    words[at(drop)] = register::BPL2MOD;
    words[at(drop + 1)] = register::BPLCON1;
    words[at(drop + 1) + 2] = register::BPL2MOD;
    // Dalla prima riga della fascia in giù vale la sua tavolozza, sopra quella della fascia prima.
    let (rows, slot) = if drop < old {
        (drop + 1..old + 1, band % 2)
    } else {
        (old + 1..drop + 1, (band - 1) % 2)
    };
    for row in rows {
        let [first, second] = WINDOW_CONTROLS.map(|control| at(row) + control);
        words[first] = SLOT_BASES[slot] | LOCT;
        words[second] = SLOT_BASES[slot];
        if cloth.sea && band == SEA {
            let [first, second] = GLINT_CONTROLS.map(|control| at(row) + control);
            words[first] = SLOT_BASES[slot] | LOCT;
            words[second] = SLOT_BASES[slot];
        }
    }
}

/// Dove guardano i due playfield in un quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aim {
    /// I bitplane del livello, in Chip, e come leggerli: `lift` è di quante righe lo schermo sale
    /// sopra il fondo del livello.
    pub planes: u32,
    pub front: Fetch,
    pub lift: i32,
    /// I bitplane dello sfondo, in Chip, e come leggere ogni sua fascia.
    pub background: u32,
    pub back: [Fetch; BANDS],
    /// Se davanti c'è il livello, con l'acqua e la terra: se no i suoi colori non si toccano.
    pub ground: bool,
    /// Se si vede una buca: l'acqua fuori dallo schermo non si anima.
    pub water: bool,
}

/// Punta la lista `words` sui bitplane davanti, che hanno le misure `geometry` e di solito sono il
/// livello, e su quelli dello sfondo, come dice `aim`, e fa scendere le
/// fasce di quanto lo schermo è salito.
pub fn aim(words: &mut [u16], layout: &mut Layout, geometry: Geometry, aim: Aim) {
    words[layout.scroll] = aim.front.front() | aim.back[0].back();
    words[layout.modulo] = front_modulo(geometry);
    // Senza il livello la lista finisce prima.
    words[layout.pool] = if aim.ground { POOL_WAIT } else { END[0] };
    let mut point = |plane: usize, address: u32| {
        let at = layout.planes + 4 * plane;
        words[at] = high(address);
        words[at + 2] = low(address);
    };
    let plane_bytes = u32::try_from(geometry.plane_bytes()).unwrap_or(0);
    // Lo schermo mostra le righe da `room - lift` in poi.
    let first_line = (geometry.room() - aim.lift).clamp(0, geometry.room());
    let first_line = usize::try_from(first_line).unwrap_or(0);
    let front = u32::try_from(first_line * geometry.row_bytes + aim.front.offset).unwrap_or(0);
    let bands = &layout.cloth.bands;
    let drops = bands.map(|band| backdrop::drop(band, aim.lift));
    // La prima fascia scende mostrando le righe che ha sopra.
    let top = (bands[0].row - drops[0]) * backdrop::ROW_BYTES;
    let back = u32::try_from(top + aim.back[0].offset).unwrap_or(0);
    let back_bytes = u32::try_from(backdrop::PLANE_BYTES).unwrap_or(0);
    for plane in 0..PLANES {
        let index = u32::try_from(plane).unwrap_or(0);
        point(2 * plane, aim.planes + index * plane_bytes + front);
        point(2 * plane + 1, aim.background + index * back_bytes + back);
    }
    for band in 1..BANDS {
        let (start, drop) = (layout.windows[band], drops[band]);
        if drop != layout.drops[band] {
            slide(words, layout.cloth, (start, band), layout.drops[band], drop);
        }
        // La fascia prima è scesa di meno: ha mostrato qualche riga in più, e poi si salta a questa.
        let above = &bands[band - 1];
        let shown = above.row + bands[band].line + drop - above.line - drops[band - 1];
        let rows = bands[band].row.cast_signed() - shown.cast_signed();
        let jump = rows * backdrop::ROW_BYTES.cast_signed() + aim.back[band].offset.cast_signed()
            - aim.back[band - 1].offset.cast_signed();
        let value = i32::from(BACK_MODULO) + i32::try_from(jump).unwrap_or(0);
        let step = window_step(layout.cloth, band);
        let at = start + step * drop;
        words[at + 1] = u16::try_from(value.rem_euclid(0x1_0000)).unwrap_or(0);
        words[at + step + 1] = aim.front.front() | aim.back[band].back();
        words[at + step + 3] = BACK_MODULO;
    }
    layout.drops = drops;
}

fn high(address: u32) -> u16 {
    u16::try_from(address >> 16).unwrap_or(0)
}

fn low(address: u32) -> u16 {
    u16::try_from(address & 0xFFFF).unwrap_or(0)
}

/// Una lista in costruzione, con il valore di base di `BPLCON3` in quel punto: cambia con la
/// tavolozza della fascia.
struct List(Vec<u16>, u16);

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
            self.mov(register::BPLCON3, self.1 | bank);
        }
        let at = self.mov(register::COLOR00 + offset, high);
        self.mov(register::BPLCON3, self.1 | bank | LOCT);
        self.mov(register::COLOR00 + offset, low);
        self.mov(register::BPLCON3, self.1);
        at
    }

    /// I colori dal numero `first` in poi, uno per posto di `places`, che dice dove stanno.
    fn colours(&mut self, first: usize, places: &mut [u16]) {
        for (index, at) in places.iter_mut().enumerate() {
            *at = place(self.colour(first + index, 0));
        }
    }

    /// I colori della fascia `band` nella sua tavolozza; restituisce dove stanno.
    fn palette(&mut self, band: usize) -> [u16; BAND_COLOURS] {
        let first = SLOT_COLOURS[band % 2];
        core::array::from_fn(|index| place(self.colour(first + index, 0)))
    }

    /// Le righe dello schermo: il colore di fondo di ognuna, che fa il cielo, e nella finestra di
    /// ogni fascia dello sfondo i posti per il suo cambio, con la fascia più in alto che può. Scrive in `layout` dove stanno.
    fn lines(&mut self, layout: &mut Layout) {
        let cloth = layout.cloth;
        layout.sky[0] = place(self.colour(0, 0));
        for at in 1..SKY_LINES {
            self.wait(at);
            // Prima i due posti, che devono arrivare prima dei punti della riga; la tavolozza cambia
            // con il `BPLCON3` del cielo.
            let window = window(cloth, at);
            if let Some((band, _)) = window {
                let row = at + 1 - cloth.bands[band].line;
                let (first, second) = match row {
                    0 => (register::BPL2MOD, register::NO_OP),
                    1 => (register::BPLCON1, register::BPL2MOD),
                    _ => (register::NO_OP, register::NO_OP),
                };
                let slot = self.mov(first, BACK_MODULO) - 1;
                self.mov(second, BACK_MODULO);
                if row == 0 {
                    layout.windows[band] = slot;
                } else {
                    self.1 = SLOT_BASES[band % 2];
                }
            }
            layout.sky[at] = place(self.colour(0, 0));
            if let Some(index) = glint_at(at).filter(|_| cloth.sea) {
                layout.glints[index] = place(self.glint(at));
            }
            if let Some(place) = layout
                .reuses
                .lines()
                .iter()
                .position(|line| usize::from(*line) == at)
            {
                layout.reuses_at[place] = self::place(self.0.len());
                for _ in 0..REUSE_MOVES {
                    self.mov(register::NO_OP, 0);
                }
            }
            // Finita la finestra, la fascia di prima non si vede più: la sua tavolozza prende i
            // colori della fascia dopo. In una riga ce ne sta metà: tutti insieme farebbero cambiare il
            // cielo della riga dopo a metà schermo.
            for (half, line) in [at, at - 1].into_iter().enumerate() {
                if let Some((band, true)) = self::window(cloth, line)
                    && let Some(colours) = layout.background.get_mut(band + 1)
                {
                    let (first, size) = (SLOT_COLOURS[(band + 1) % 2], BAND_COLOURS.div_ceil(2));
                    if let Some(part) = colours.chunks_mut(size).nth(half) {
                        self.colours(first + half * size, part);
                    }
                }
            }
        }
    }

    /// Aspetta l'inizio della riga `line` dello schermo.
    fn wait(&mut self, line: usize) {
        let beam = TOP + i32::try_from(line).unwrap_or(0);
        let row = u16::try_from(beam & 0xFF).unwrap_or(0);
        self.0.extend([row << 8 | 0x07, 0xFFFE]);
    }

    /// La striscia del riflesso nella riga `line`, spenta; restituisce dove sta la sua prima attesa.
    fn glint(&mut self, line: usize) -> usize {
        let at = self.0.len();
        for _ in 0..4 {
            self.0.extend([beam(line, 0), 0xFFFE]);
            self.mov(register::NO_OP, 0);
        }
        self.mov(register::BPLCON3, self.1 | LOCT);
        self.mov(register::NO_OP, 0);
        self.mov(register::BPLCON3, self.1);
        at
    }

    /// Le righe dell'acqua delle buche: in ognuna il blu, i raggi, uno dei tre riflessi, a turno, e la terra,
    /// prima le metà alte e poi le basse. I colori li scrive [`pool::Pool`].
    fn pool(&mut self, layout: &mut Layout) {
        layout.pool = self.0.len();
        for row in 0..pool::LINES {
            if row == POOL_WRAP {
                self.0.extend(WRAP);
            }
            self.wait(pool::FIRST + row);
            let glint = pool::GLINTS[row % 3];
            let pens = [pool::WATER, pool::RAY, glint, pool::EARTH, pool::BOW];
            for control in [self.1 | LOCT, self.1] {
                for pen in pens {
                    let offset = u16::try_from(2 * pen).unwrap_or(0);
                    self.mov(register::COLOR00 + offset, 0);
                }
                self.mov(register::BPLCON3, control);
            }
        }
    }
}

#[cfg(test)]
mod tests;
