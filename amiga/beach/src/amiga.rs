//! La spiaggia sull'Amiga: l'ingresso chiamato da `AmigaDOS`, la memoria Chip, lo schermo e il giro
//! dei quadri.
//!
//! Lo schermo si prende dal sistema come fanno i programmi educati: graphics.library smette di
//! mostrare il suo (`LoadView(NULL)`), il copper esegue la nostra lista e alla fine riprende quella
//! del sistema (`gb_copinit`) e lo schermo di prima. Nel frattempo `Forbid` ferma gli altri
//! processi, mentre le interruzioni restano del sistema.

use alloc::vec;
use core::ptr::{read_volatile, write_volatile};

use dinoshark_amiga_rt::{arena_used, frames, print};
use dinoshark_core::{Intent, Level, Simulation, Tuning};

use crate::art::{CRITTER_ROWS, CRITTER_WIDTH, MOMENTS, critter_frame};
use crate::backdrop;
use crate::bank::{self, Bank};
use crate::cast::{Kind, SPRITES, Shown, cast};
use crate::copper;
use crate::gait::Gait;
use crate::gallery::{DINOSHARK_WIDTH, ROWS};
use crate::joystick::{Keyboard, Stick, wants_play};
use crate::light;
use crate::machine;
use crate::pilot::Pilot;
use crate::planes::{Geometry, paint_level};
use crate::sprite;
use crate::view::{self, Fetch, Pacer, camera, screen_point};
use crate::{LEVEL, TILE};
use crate::{bed, pantry};

unsafe extern "C" {
    /// Chiama la funzione allo scostamento `offset` della libreria `base`, con quei registri.
    fn dinoshark_call(base: u32, offset: i32, d0: u32, d1: u32, a0: u32, a1: u32) -> u32;
}

/// L'indirizzo 4 contiene la base di exec.library.
/// Le righe degli sprite, come coordinata.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const SPRITE_ROWS: i32 = ROWS as i32;

const EXEC_BASE: *const u32 = 4 as *const u32;
const GRAPHICS_NAME: &[u8] = b"graphics.library\0";
const DOS_NAME: &[u8] = b"dos.library\0";
/// `GetArgStr()` di dos.library: la riga di comando del programma.
const GET_ARG_STR: i32 = -534;
/// Fin dove si legge la riga di comando.
const MOST_ARGS: usize = 256;

/// Gli scostamenti delle funzioni di exec.library e di graphics.library.
const FORBID: i32 = -132;
const PERMIT: i32 = -138;
const ALLOC_MEM: i32 = -198;
const AVAIL_MEM: i32 = -216;
const FREE_MEM: i32 = -210;
const CLOSE_LIBRARY: i32 = -414;
const OPEN_LIBRARY: i32 = -552;
const LOAD_VIEW: i32 = -222;
const WAIT_TOF: i32 = -270;
/// Nella base di graphics.library: lo schermo mostrato e la lista del copper del sistema.
const ACTI_VIEW: u32 = 34;
const COPINIT: u32 = 38;
const MEMF_CHIP: u32 = 1 << 1;
const MEMF_FAST: u32 = 1 << 2;
/// Con questo `AvailMem` dà tutta la memoria montata, non solo quella libera.
const MEMF_TOTAL: u32 = 1 << 19;
/// Dove sta `AttnFlags`, i bit del processore, nella base di exec.library.
const ATTN_FLAGS: u32 = 296;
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
/// Se il letto non arriva, il programma finisce comunque dopo mezz'ora.
const MOST_FRAMES: u32 = 50 * 60 * 30;
/// La porta A del CIA-A, con il fuoco del joystick, e il suo registro seriale, con l'ultimo tasto.
const CIA_A_PRA: u32 = 0x00BF_E001;
const CIA_A_SDR: u32 = 0x00BF_EC01;
/// Le direzioni del joystick nella porta 2.
const JOY1DAT: u32 = 0x00C;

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
///
/// Il nono bit e gli altri otto stanno in due registri, letti uno dopo l'altro: se in mezzo il
/// pennello passa dalla riga 255 alla 256, o dalla 312 alla 0, i due pezzi sono di righe diverse.
/// Si rilegge finché il nono bit non è lo stesso prima e dopo.
fn beam_line() -> u32 {
    loop {
        let high = read_custom(VPOSR) & 1;
        let low = read_custom(VHPOSR) >> 8;
        if read_custom(VPOSR) & 1 == high {
            return u32::from(high) << 8 | u32::from(low);
        }
    }
}

/// Un registro del CIA-A, leggibile su ogni Amiga.
fn read_cia(address: u32) -> u8 {
    // SAFETY: un registro del CIA-A, leggibile su ogni Amiga; leggerlo non cambia niente.
    unsafe { read_volatile(address as *const u8) }
}

/// Il joystick nella porta 2.
fn read_stick() -> Stick {
    Stick::read(read_custom(JOY1DAT), read_cia(CIA_A_PRA))
}

/// Aspetta che il pennello arrivi sotto lo schermo, una volta per quadro.
/// Intanto guarda la tastiera, per non perdere tasti.
fn wait_watching(keyboard: &mut Keyboard) {
    while beam_line() >= BELOW_SCREEN {
        keyboard.watch(read_cia(CIA_A_SDR));
    }
    while beam_line() < BELOW_SCREEN {
        keyboard.watch(read_cia(CIA_A_SDR));
    }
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

/// Tutti i quadri degli sprite in Chip (vedi [`bank`]), e dove punta ogni sprite in questo quadro.
struct Sprites {
    bank: Bank,
    chip: Chip,
    shown: [usize; 8],
}

impl Sprites {
    /// Gli indirizzi degli otto sprite in questo quadro.
    fn pointers(&self) -> [u32; 8] {
        self.shown
            .map(|at| self.chip.address + u32::try_from(2 * at).unwrap_or(0))
    }

    /// Mostra nella coppia che comincia dallo sprite `first` il quadro che comincia alla parola `at`
    /// della serie, alto `rows` righe, con l'angolo in alto a sinistra nel punto `place`.
    fn show(&mut self, first: usize, at: usize, rows: usize, place: (i32, i32)) {
        let length = sprite::words(rows);
        for piece in 0..2 {
            let start = at + piece * length;
            bank::move_to(self.chip.words(), start, rows, place, piece == 1);
            self.shown[first + piece] = start;
        }
    }

    /// Spegne la coppia che comincia dallo sprite `first`.
    fn hide(&mut self, first: usize) {
        self.shown[first] = bank::BLANK;
        self.shown[first + 1] = bank::BLANK;
    }
}

/// Se la macchina è almeno quella di riferimento (ADR 0045).
fn on_reference_machine(exec: u32) -> bool {
    // SAFETY: `AttnFlags` è un campo pubblico di ExecBase; AvailMem(d1 = requisiti) di exec.library.
    let (processor, fast) = unsafe {
        (
            read_volatile((exec + ATTN_FLAGS) as *const u16),
            call(exec, AVAIL_MEM, 0, MEMF_FAST | MEMF_TOTAL, 0, 0),
        )
    };
    machine::is_reference(processor, fast)
}

/// La riga di comando del programma, da dos.library; vuota se non si legge.
fn arguments(exec: u32) -> alloc::vec::Vec<u8> {
    let mut line = alloc::vec::Vec::new();
    // SAFETY: OpenLibrary(a1 = nome, d0 = versione) di exec.library.
    let dos = unsafe { call(exec, OPEN_LIBRARY, 36, 0, 0, DOS_NAME.as_ptr() as u32) };
    if dos == 0 {
        return line;
    }
    // SAFETY: GetArgStr() di dos.library; la riga finisce con uno zero.
    let start = unsafe { call(dos, GET_ARG_STR, 0, 0, 0, 0) };
    if start != 0 {
        for offset in 0..MOST_ARGS {
            // SAFETY: dentro la riga di comando, che finisce con uno zero.
            let byte = unsafe { read_volatile((start as usize + offset) as *const u8) };
            if byte == 0 {
                break;
            }
            line.push(byte);
        }
    }
    // SAFETY: CloseLibrary(a1 = libreria) di una libreria aperta qui.
    unsafe { call(exec, CLOSE_LIBRARY, 0, 0, 0, dos) };
    line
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
    let play = wants_play(&arguments(exec));
    let code = show(exec, graphics, level, play);
    // SAFETY: CloseLibrary(a1 = libreria) di una libreria aperta qui.
    unsafe { call(exec, CLOSE_LIBRARY, 0, 0, 0, graphics) };
    code
}

/// Spegne lo schermo del sistema, gioca la giornata sul nostro e poi lo riaccende.
///
/// Lo schermo del sistema si spegne prima di preparare il nostro: sull'A1200 di serie tutta la
/// memoria è Chip, e i suoi bitplane lascerebbero al processore pochi cicli per disegnare il livello.
fn show(exec: u32, graphics: u32, level: Level, play: bool) -> i32 {
    // SAFETY: le funzioni di graphics.library, con i loro argomenti.
    let old_view = unsafe { read_volatile((graphics + ACTI_VIEW) as *const u32) };
    unsafe {
        call(graphics, LOAD_VIEW, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
    }
    let outcome = play_day(exec, graphics, level, play);
    // SAFETY: come sopra.
    unsafe {
        call(graphics, LOAD_VIEW, 0, 0, 0, old_view);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
    }
    let Some(outcome) = outcome else {
        print(b"spiaggia: manca memoria Chip\n\0", 0, 0);
        return 20;
    };
    let day = &outcome.day;
    print(
        b"spiaggia: %ld quadri, %ld passi\n\0",
        day.frames,
        day.ticks,
    );
    print(
        b"spiaggia: %ld quadri da 1/50 s sul CIA, riga piu' tarda %ld\n\0",
        outcome.elapsed,
        outcome.busiest,
    );
    print(
        b"spiaggia: pronta in %ld quadri, ha giocato il giocatore %ld\n\0",
        outcome.prepared,
        u32::from(day.playing),
    );
    print(
        b"spiaggia: a letto %ld, cibi mangiati %ld\n\0",
        u32::from(day.simulation.day_over()),
        day.meals(),
    );
    print(
        b"spiaggia: heap %ld byte, Chip rimasta %ld\n\0",
        u32::try_from(arena_used()).unwrap_or(0),
        outcome.chip_left,
    );
    print(b"spiaggia: cibi animati %ld\n\0", u32::from(day.lively), 0);
    if day.simulation.day_over() { 0 } else { 5 }
}

/// Com'è andata la giornata, e quanto è costata.
struct Outcome {
    day: Day,
    /// I quadri per preparare lo schermo, per giocare e la riga più tarda del lavoro.
    prepared: u32,
    elapsed: u32,
    busiest: u32,
    /// I byte di Chip ancora liberi con tutto lo schermo pronto.
    chip_left: u32,
}

/// Prepara lo schermo in Chip e gioca la giornata, con il copper nostro; `None` se manca memoria.
fn play_day(exec: u32, graphics: u32, level: Level, play: bool) -> Option<Outcome> {
    let preparing = frames();
    let geometry = Geometry::new(level.width(), level.height());
    let mut planes = Chip::new(exec, geometry.bytes())?;
    let bank = Bank::new(level.critters().iter().map(|(_, species)| *species));
    let mut chip = Chip::new(exec, 2 * bank.words())?;
    bank.fill(chip.words());
    let mut sprites = Sprites {
        bank,
        chip,
        shown: [bank::BLANK; 8],
    };
    paint_level(planes.bytes(), geometry, &level);
    let mut background = Chip::new(exec, backdrop::BYTES)?;
    backdrop::paint(background.bytes());
    let (list, mut layout) = copper::build(geometry, sprites.pointers());
    let mut copper_chip = Chip::new(exec, 2 * list.len())?;
    copper_chip.words().copy_from_slice(&list);

    // SAFETY: AvailMem(d1 = requisiti) di exec.library.
    let chip_left = unsafe { call(exec, AVAIL_MEM, 0, MEMF_CHIP, 0, 0) };

    let mut day = Day::new(level, play, on_reference_machine(exec));
    day.background = background.address;
    day.draw(
        &mut copper_chip,
        &mut layout,
        geometry,
        &planes,
        &mut sprites,
    );

    // SAFETY: Forbid di exec.library.
    unsafe { call(exec, FORBID, 0, 0, 0, 0) };
    let old_dma = read_custom(DMACONR);
    start_copper(copper_chip.address);
    write_custom(DMACON, DMA_SET | DMA_NEEDED);

    let started = frames();
    let prepared = started.wrapping_sub(preparing) & 0x00FF_FFFF;
    let busiest = day.play(
        &mut copper_chip,
        &mut layout,
        geometry,
        &mut planes,
        &mut sprites,
    );
    let elapsed = frames().wrapping_sub(started) & 0x00FF_FFFF;

    // SAFETY: la lista del sistema, se graphics.library la dà, e Permit di exec.library.
    let copinit = unsafe { read_volatile((graphics + COPINIT) as *const u32) };
    if copinit != 0 {
        start_copper(copinit);
    }
    write_custom(DMACON, DMA_NEEDED & !old_dma);
    unsafe { call(exec, PERMIT, 0, 0, 0, 0) };
    Some(Outcome {
        day,
        prepared,
        elapsed,
        busiest,
        chip_left,
    })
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
    /// Qualcuno ha toccato il joystick: da lì in poi gioca lui, non il pilota automatico.
    playing: bool,
    /// Si gioca e basta: il pilota automatico non parte mai.
    play: bool,
    /// I cibi e il letto si muovono: solo sulla macchina di riferimento (ADR 0045).
    lively: bool,
    pacer: Pacer,
    /// I cibi già cancellati dai bitplane.
    erased: alloc::vec::Vec<bool>,
    facing_right: bool,
    gait: Gait,
    frames: u32,
    /// I bitplane dello sfondo, in Chip.
    background: u32,
    /// I quadri passati dalla fine della giornata, che fanno scendere la notte.
    night: u32,
    /// Il momento della giornata che mostrano i colori della lista, come indice in `MOMENTS`.
    moment: Option<usize>,
    /// Il momento verso cui stanno andando i colori, e la prossima parte da cambiare.
    lighting: Option<(usize, usize)>,
    ticks: u32,
}

impl Day {
    fn new(level: Level, play: bool, lively: bool) -> Self {
        let erased = vec![false; level.foods().len()];
        Self {
            simulation: Simulation::new(level, Tuning::default()),
            pilot: Pilot::default(),
            playing: false,
            play,
            lively,
            pacer: Pacer::default(),
            erased,
            facing_right: true,
            gait: Gait::default(),
            frames: 0,
            background: 0,
            night: 0,
            moment: None,
            lighting: None,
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
        layout: &mut copper::Layout,
        geometry: Geometry,
        planes: &mut Chip,
        sprites: &mut Sprites,
    ) -> u32 {
        let mut busiest = 0;
        let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
        while self.night < SLEEP_FRAMES && self.frames < MOST_FRAMES {
            wait_watching(&mut keyboard);
            self.draw(copper, layout, geometry, planes, sprites);
            // Il joystick si legge una volta per quadro, la tastiera mentre si aspetta: dal primo
            // tocco gioca il giocatore. Prima il dinoshark aspetta, poi parte il pilota.
            let stick = read_stick().or(keyboard.stick());
            self.playing |= stick.touched();
            if keyboard.escape() {
                break;
            }
            for _ in 0..self.pacer.ticks() {
                // Arrivato al letto il dinoshark si ferma.
                let intent = if self.simulation.day_over() {
                    Intent::default()
                } else if self.playing {
                    stick.intent()
                } else if self.play {
                    Intent::default()
                } else {
                    self.pilot.intent(&self.simulation)
                };
                self.simulation.step(intent);
                self.ticks += 1;
            }
            self.erase_eaten(geometry, planes);
            if self.lively {
                self.animate_scenery(geometry, planes);
            }
            let lines = (beam_line() + FIELD_LINES - BELOW_SCREEN) % FIELD_LINES;
            busiest = busiest.max(lines);
            self.frames += 1;
            if self.simulation.day_over() {
                self.night += 1;
            }
        }
        busiest
    }

    /// Mette lo schermo dove guarda la telecamera e gli sprite dove sono il dinoshark e gli
    /// animaletti.
    fn draw(
        &mut self,
        copper: &mut Chip,
        layout: &mut copper::Layout,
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
        // Lo schermo sale quando il dinoshark arriva in alto: tutto scende di `lift` righe.
        let lift = view::lift(feet - SPRITE_ROWS, geometry.room());
        let feet = feet + lift;
        copper::aim(
            copper.words(),
            layout,
            geometry,
            copper::Aim {
                planes: planes.address,
                front: Fetch::new(scroll),
                lift,
                background: self.background,
                back: backdrop::fetches(scroll, self.frames),
            },
        );
        // Il dinoshark, centrato su `x`, poggia l'ultima riga del disegno sulla riga sopra
        // `feet`: una coppia agganciata, gli sprite 0 e 1.
        let pose = self.gait.pose(dinoshark);
        let half = i32::try_from(DINOSHARK_WIDTH / 2).unwrap_or(0);
        let place = (x - scroll - half, feet - SPRITE_ROWS);
        sprites.show(0, bank::dinoshark(pose, self.facing_right), ROWS, place);

        // Ogni animaletto, centrato su `x`, poggia l'ultima riga del suo disegno sulla riga sopra
        // `feet`.
        let time = self.frames;
        let shown = self.simulation.critters().iter().filter_map(|critter| {
            let (x, feet) = screen_point(critter.position);
            let (width, height) = (
                i32::try_from(CRITTER_WIDTH).unwrap_or(0),
                i32::try_from(CRITTER_ROWS).unwrap_or(0),
            );
            let facing_right = critter.direction >= 0;
            let frame = critter_frame(critter.species, x, facing_right, time);
            let (x, feet) = (x - scroll, feet + lift);
            (-width / 2..crate::SCREEN_WIDTH + width / 2)
                .contains(&x)
                .then_some(Shown {
                    kind: Kind {
                        species: critter.species,
                        demonic: critter.demonic,
                    },
                    frame,
                    x: x - width / 2,
                    y: feet - height,
                    facing_right,
                })
        });
        let slots = cast(shown);
        let moment = light::moment(self.simulation.day_progress(), self.night);
        self.light(copper, layout, moment);
        for (sprite, slot) in SPRITES.into_iter().zip(slots) {
            match slot {
                Some(shown) => {
                    let at = sprites
                        .bank
                        .critter(shown.kind, shown.frame, shown.facing_right);
                    sprites.show(sprite, at, CRITTER_ROWS, (shown.x, shown.y));
                }
                None => sprites.hide(sprite),
            }
        }
        copper::point_sprites(copper.words(), layout, sprites.pointers());
    }

    /// Porta i colori della lista verso il momento `moment`: la prima volta tutti insieme, poi una
    /// parte per quadro, perché tutti insieme non entrano in un quadro dell'A1200 di serie.
    fn light(&mut self, copper: &mut Chip, layout: &copper::Layout, moment: usize) {
        match self.lighting {
            None if self.moment.is_none() => {
                copper::light(copper.words(), layout, MOMENTS[moment]);
                self.moment = Some(moment);
            }
            None if self.moment != Some(moment) => self.lighting = Some((moment, 0)),
            None => {}
            Some((target, part)) => {
                copper::light_part(copper.words(), layout, MOMENTS[target], part);
                if part + 1 < copper::LIGHT_PARTS {
                    self.lighting = Some((target, part + 1));
                } else {
                    self.lighting = None;
                    self.moment = Some(target);
                }
            }
        }
    }

    /// Cancella dai bitplane i cibi mangiati da poco.
    fn erase_eaten(&mut self, geometry: Geometry, planes: &mut Chip) {
        for (index, (tile, _)) in self.simulation.level().foods().iter().enumerate() {
            if self.simulation.is_eaten(index) && !self.erased[index] {
                pantry::clear(planes.bytes(), geometry, (tile.x, tile.y));
                self.erased[index] = true;
            }
        }
    }

    /// Fa avanzare l'animazione dei cibi e del letto che si vedono, a turno.
    fn animate_scenery(&self, geometry: Geometry, planes: &mut Chip) {
        let level = self.simulation.level();
        let (x, _) = screen_point(self.simulation.dinoshark().position);
        let scroll = camera(x, level.width());
        if let (Some(tile), Some(frame)) = (bed::tile(level), bed::turn(self.frames)) {
            let left = TILE * tile.0 + bed::LEFT - scroll;
            if (-bed::WIDTH..crate::SCREEN_WIDTH).contains(&left) {
                bed::make(planes.bytes(), geometry, tile, frame);
            }
        }
        for (index, (tile, food)) in level.foods().iter().enumerate() {
            let Some(frame) = pantry::turn(index, self.frames) else {
                continue;
            };
            let left = TILE * tile.x - scroll;
            if !self.erased[index] && (-TILE..crate::SCREEN_WIDTH).contains(&left) {
                pantry::serve(planes.bytes(), geometry, (tile.x, tile.y), *food, frame);
            }
        }
    }
}
