//! La spiaggia sull'Amiga: l'ingresso chiamato da `AmigaDOS`, la memoria Chip, lo schermo e il giro
//! dei quadri.
//!
//! Lo schermo si prende dal sistema come fanno i programmi educati: graphics.library smette di
//! mostrare il suo (`LoadView(NULL)`), il copper esegue la nostra lista e alla fine riprende quella
//! del sistema (`gb_copinit`) e lo schermo di prima. Nel frattempo `Forbid` ferma gli altri
//! processi, mentre le interruzioni restano del sistema.

use alloc::vec;
use core::ptr::{read_volatile, write_volatile};

use dinoshark_amiga_rt::{frames, print};
use dinoshark_core::{Critter, Level, Simulation, Tuning};

use crate::LEVEL;
use crate::art::{CRITTER, DINOSHARK, Look};
use crate::copper;
use crate::pilot::Pilot;
use crate::planes::{Geometry, paint_level, paint_tile};
use crate::sprite;
use crate::view::{Fetch, Pacer, camera, screen_point};

unsafe extern "C" {
    /// Chiama la funzione allo scostamento `offset` della libreria `base`, con quei registri.
    fn dinoshark_call(base: u32, offset: i32, d0: u32, d1: u32, a0: u32, a1: u32) -> u32;
}

/// L'indirizzo 4 contiene la base di exec.library.
const EXEC_BASE: *const u32 = 4 as *const u32;
const GRAPHICS_NAME: &[u8] = b"graphics.library\0";

/// Gli scostamenti delle funzioni di exec.library e di graphics.library.
const FORBID: i32 = -132;
const PERMIT: i32 = -138;
const ALLOC_MEM: i32 = -198;
const FREE_MEM: i32 = -210;
const CLOSE_LIBRARY: i32 = -414;
const OPEN_LIBRARY: i32 = -552;
const LOAD_VIEW: i32 = -222;
const WAIT_TOF: i32 = -270;
/// Nella base di graphics.library: lo schermo mostrato e la lista del copper del sistema.
const ACTI_VIEW: u32 = 34;
const COPINIT: u32 = 38;
const MEMF_CHIP: u32 = 1 << 1;
const MEMF_CLEAR: u32 = 1 << 16;

/// I registri del chipset che si scrivono dal processore.
const CUSTOM: u32 = 0x00DF_F000;
const DMACONR: u32 = 0x002;
const VPOSR: u32 = 0x004;
const VHPOSR: u32 = 0x006;
const COP1LC: u32 = 0x080;
const COPJMP1: u32 = 0x088;
const DMACON: u32 = 0x096;
/// `DMACON`: il bit che accende invece di spegnere, e i canali che servono: tutto, bitplane,
/// copper e sprite.
const DMA_SET: u16 = 0x8000;
const DMA_NEEDED: u16 = 0x0200 | 0x0100 | 0x0080 | 0x0020;

/// La prima riga sotto lo schermo: da qui alla fine del quadro si prepara il quadro dopo.
const BELOW_SCREEN: u32 = 0x2C + 256;
/// Le righe di un quadro PAL.
const FIELD_LINES: u32 = 313;
/// Dopo il letto il dinoshark dorme ancora un po' sullo schermo: tre secondi.
const SLEEP_FRAMES: u32 = 150;
/// Se il letto non arriva, il programma finisce comunque dopo due minuti.
const MOST_FRAMES: u32 = 50 * 120;
/// Gli sprite degli animaletti: due per quelli demoniaci (sprite 2 e 3), due per quelli normali
/// (sprite 4 e 5), perché ogni coppia ha i suoi colori.
const CRITTER_SPRITES: usize = 4;

/// Chiama una funzione di sistema.
///
/// # Safety
///
/// `base` è una libreria aperta, `offset` una sua funzione e i registri i suoi argomenti.
unsafe fn call(base: u32, offset: i32, d0: u32, d1: u32, a0: u32, a1: u32) -> u32 {
    // SAFETY: garantito da chi chiama.
    unsafe { dinoshark_call(base, offset, d0, d1, a0, a1) }
}

fn read_custom(register: u32) -> u16 {
    // SAFETY: un registro del chipset, leggibile su ogni Amiga.
    unsafe { read_volatile((CUSTOM + register) as *const u16) }
}

fn write_custom(register: u32, value: u16) {
    // SAFETY: un registro del chipset; chi chiama sceglie registro e valore.
    unsafe { write_volatile((CUSTOM + register) as *mut u16, value) }
}

/// La riga in cui è il pennello elettronico.
fn beam_line() -> u32 {
    let high = u32::from(read_custom(VPOSR) & 1);
    let low = u32::from(read_custom(VHPOSR) >> 8);
    high << 8 | low
}

/// Aspetta che il pennello arrivi sotto lo schermo, una volta per quadro.
fn wait_below_screen() {
    while beam_line() >= BELOW_SCREEN {}
    while beam_line() < BELOW_SCREEN {}
}

/// Un blocco di memoria Chip, restituito al sistema quando non serve più.
struct Chip {
    exec: u32,
    address: u32,
    bytes: usize,
}

impl Chip {
    fn new(exec: u32, bytes: usize) -> Option<Self> {
        let size = u32::try_from(bytes).ok()?;
        // SAFETY: AllocMem(d0 = byte, d1 = requisiti) di exec.library.
        let address = unsafe { call(exec, ALLOC_MEM, size, MEMF_CHIP | MEMF_CLEAR, 0, 0) };
        (address != 0).then_some(Self {
            exec,
            address,
            bytes,
        })
    }

    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: il blocco è nostro, lungo `bytes` e vivo finché vive `self`.
        unsafe { core::slice::from_raw_parts_mut(self.address as *mut u8, self.bytes) }
    }

    fn words(&mut self) -> &mut [u16] {
        // SAFETY: come in `bytes`; AllocMem allinea ogni blocco a 8 byte.
        unsafe { core::slice::from_raw_parts_mut(self.address as *mut u16, self.bytes / 2) }
    }
}

impl Drop for Chip {
    fn drop(&mut self) {
        let size = u32::try_from(self.bytes).unwrap_or(0);
        // SAFETY: FreeMem(a1 = blocco, d0 = byte) di un blocco dato da AllocMem.
        unsafe { call(self.exec, FREE_MEM, size, 0, 0, self.address) };
    }
}

/// Le parole degli sprite in Chip: il dinoshark, i quattro animaletti e quello vuoto.
struct Sprites {
    chip: Chip,
}

impl Sprites {
    const DINOSHARK: usize = sprite::words(DINOSHARK.len());
    const CRITTER: usize = sprite::words(CRITTER.len());
    const EMPTY: usize = sprite::words(0);
    const WORDS: usize = Self::DINOSHARK + CRITTER_SPRITES * Self::CRITTER + Self::EMPTY;

    fn critter_start(slot: usize) -> usize {
        Self::DINOSHARK + slot * Self::CRITTER
    }

    /// Gli indirizzi degli otto sprite: 0 il dinoshark, da 2 a 5 gli animaletti, gli altri vuoti.
    fn pointers(&self) -> [u32; 8] {
        let at = |word: usize| self.chip.address + u32::try_from(2 * word).unwrap_or(0);
        let empty = at(Self::WORDS - Self::EMPTY);
        let critter = |slot| at(Self::critter_start(slot));
        [
            at(0),
            empty,
            critter(0),
            critter(1),
            critter(2),
            critter(3),
            empty,
            empty,
        ]
    }

    fn dinoshark(&mut self) -> &mut [u16] {
        &mut self.chip.words()[..Self::DINOSHARK]
    }

    fn critter(&mut self, slot: usize) -> &mut [u16] {
        let start = Self::critter_start(slot);
        &mut self.chip.words()[start..start + Self::CRITTER]
    }
}

/// L'ingresso, chiamato da `AmigaDOS` come una funzione C.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> i32 {
    let Ok(level) = Level::from_ascii(LEVEL) else {
        print(b"spiaggia: livello illeggibile\n\0", 0, 0);
        return 20;
    };
    // SAFETY: l'indirizzo 4 contiene sempre la base di exec.library.
    let exec = unsafe { read_volatile(EXEC_BASE) };
    // SAFETY: OpenLibrary(a1 = nome, d0 = versione) di exec.library.
    let graphics = unsafe { call(exec, OPEN_LIBRARY, 0, 0, 0, GRAPHICS_NAME.as_ptr() as u32) };
    if graphics == 0 {
        print(b"spiaggia: manca graphics.library\n\0", 0, 0);
        return 20;
    }
    let code = show(exec, graphics, level);
    // SAFETY: CloseLibrary(a1 = libreria) di una libreria aperta qui.
    unsafe { call(exec, CLOSE_LIBRARY, 0, 0, 0, graphics) };
    code
}

/// Prepara lo schermo in Chip, lo mostra per tutta la giornata e lo restituisce.
fn show(exec: u32, graphics: u32, level: Level) -> i32 {
    let geometry = Geometry::new(level.width());
    let (Some(mut planes), Some(chip)) = (
        Chip::new(exec, geometry.bytes()),
        Chip::new(exec, 2 * Sprites::WORDS),
    ) else {
        print(b"spiaggia: manca memoria Chip\n\0", 0, 0);
        return 20;
    };
    let mut sprites = Sprites { chip };
    paint_level(planes.bytes(), geometry, &level);
    let (list, layout) = copper::build(geometry, sprites.pointers());
    let Some(mut copper_chip) = Chip::new(exec, 2 * list.len()) else {
        print(b"spiaggia: manca memoria Chip\n\0", 0, 0);
        return 20;
    };
    copper_chip.words().copy_from_slice(&list);

    let mut day = Day::new(level);
    day.draw(&mut copper_chip, layout, geometry, &planes, &mut sprites);

    // SAFETY: le funzioni di graphics.library ed exec.library, con i loro argomenti.
    let old_view = unsafe { read_volatile((graphics + ACTI_VIEW) as *const u32) };
    unsafe {
        call(graphics, LOAD_VIEW, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(exec, FORBID, 0, 0, 0, 0);
    }
    let old_dma = read_custom(DMACONR);
    start_copper(copper_chip.address);
    write_custom(DMACON, DMA_SET | DMA_NEEDED);

    let started = frames();
    let busiest = day.play(
        &mut copper_chip,
        layout,
        geometry,
        &mut planes,
        &mut sprites,
    );
    let elapsed = frames().wrapping_sub(started) & 0x00FF_FFFF;

    // SAFETY: la lista del sistema, se graphics.library la dà, e le sue funzioni.
    let copinit = unsafe { read_volatile((graphics + COPINIT) as *const u32) };
    if copinit != 0 {
        start_copper(copinit);
    }
    write_custom(DMACON, DMA_NEEDED & !old_dma);
    unsafe {
        call(exec, PERMIT, 0, 0, 0, 0);
        call(graphics, LOAD_VIEW, 0, 0, 0, old_view);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
    }

    print(
        b"spiaggia: %ld quadri, %ld passi\n\0",
        day.frames,
        day.ticks,
    );
    print(
        b"spiaggia: %ld quadri da 1/50 s sul CIA, riga piu' tarda %ld\n\0",
        elapsed,
        busiest,
    );
    print(
        b"spiaggia: a letto %ld, cibi mangiati %ld\n\0",
        u32::from(day.simulation.day_over()),
        day.meals(),
    );
    if day.simulation.day_over() { 0 } else { 5 }
}

/// Fa eseguire al copper la lista all'indirizzo `list`, da subito.
fn start_copper(list: u32) {
    // SAFETY: COP1LC prende un indirizzo di Chip a 32 bit; COPJMP1 riparte da lì.
    unsafe { write_volatile((CUSTOM + COP1LC) as *mut u32, list) };
    write_custom(COPJMP1, 0);
}

/// La giornata in corso e ciò che si è già disegnato di lei.
struct Day {
    simulation: Simulation,
    pilot: Pilot,
    pacer: Pacer,
    /// I cibi già cancellati dai bitplane.
    erased: alloc::vec::Vec<bool>,
    facing_right: bool,
    frames: u32,
    ticks: u32,
}

impl Day {
    fn new(level: Level) -> Self {
        let erased = vec![false; level.foods().len()];
        Self {
            simulation: Simulation::new(level, Tuning::default()),
            pilot: Pilot::default(),
            pacer: Pacer::default(),
            erased,
            facing_right: true,
            frames: 0,
            ticks: 0,
        }
    }

    fn meals(&self) -> u32 {
        u32::try_from(self.simulation.meal().len()).unwrap_or(0)
    }

    /// Gioca fino al letto, e un po' dopo, un quadro alla volta; restituisce la riga più tarda in
    /// cui un quadro ha finito il lavoro, contata dalla prima riga sotto lo schermo.
    fn play(
        &mut self,
        copper: &mut Chip,
        layout: copper::Layout,
        geometry: Geometry,
        planes: &mut Chip,
        sprites: &mut Sprites,
    ) -> u32 {
        let mut busiest = 0;
        let mut asleep = 0;
        while asleep < SLEEP_FRAMES && self.frames < MOST_FRAMES {
            wait_below_screen();
            self.draw(copper, layout, geometry, planes, sprites);
            for _ in 0..self.pacer.ticks() {
                let intent = self.pilot.intent(&self.simulation);
                self.simulation.step(intent);
                self.ticks += 1;
            }
            self.erase_eaten(geometry, planes);
            let lines = (beam_line() + FIELD_LINES - BELOW_SCREEN) % FIELD_LINES;
            busiest = busiest.max(lines);
            self.frames += 1;
            if self.simulation.day_over() {
                asleep += 1;
            }
        }
        busiest
    }

    /// Mette lo schermo dove guarda la telecamera e gli sprite dove sono il dinoshark e gli
    /// animaletti.
    fn draw(
        &mut self,
        copper: &mut Chip,
        layout: copper::Layout,
        geometry: Geometry,
        planes: &Chip,
        sprites: &mut Sprites,
    ) {
        let dinoshark = self.simulation.dinoshark();
        let speed = dinoshark.velocity.x.raw();
        if speed != 0 {
            self.facing_right = speed > 0;
        }
        let (x, feet) = screen_point(dinoshark.position);
        let scroll = camera(x, self.simulation.level().width());
        copper::aim(
            copper.words(),
            layout,
            geometry,
            planes.address,
            Fetch::new(scroll),
        );
        // Il dinoshark poggia i piedi, la riga 14 del disegno, sulla riga sopra `feet`.
        sprite::draw(
            sprites.dinoshark(),
            &DINOSHARK,
            self.facing_right,
            x - scroll - 8,
            feet - 15,
        );

        let mut free = [0, 2];
        for critter in self.simulation.critters() {
            let pair = usize::from(!critter.demonic);
            if free[pair] >= 2 * pair + 2 || !Self::on_screen(critter, scroll) {
                continue;
            }
            let (x, feet) = screen_point(critter.position);
            let slot = free[pair];
            free[pair] += 1;
            // L'animaletto poggia i piedi, la riga 10 del disegno, sulla riga sopra `feet`.
            sprite::draw(
                sprites.critter(slot),
                &CRITTER,
                critter.direction > 0,
                x - scroll - 8,
                feet - 11,
            );
        }
        for (pair, first_unused) in free.into_iter().enumerate() {
            for slot in first_unused..2 * pair + 2 {
                sprite::hide(sprites.critter(slot));
            }
        }
    }

    fn on_screen(critter: &Critter, scroll: i32) -> bool {
        let x = screen_point(critter.position).0 - scroll;
        (-8..crate::SCREEN_WIDTH + 8).contains(&x)
    }

    /// Cancella dai bitplane i cibi mangiati da poco.
    fn erase_eaten(&mut self, geometry: Geometry, planes: &mut Chip) {
        for (index, (tile, _)) in self.simulation.level().foods().iter().enumerate() {
            if self.simulation.is_eaten(index) && !self.erased[index] {
                paint_tile(planes.bytes(), geometry, tile.x, tile.y, Look::Empty);
                self.erased[index] = true;
            }
        }
    }
}
