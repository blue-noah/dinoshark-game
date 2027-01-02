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
use dinoshark_core::{Difficulty, Event, Fixed, Intent, Level, Pit, Simulation, Tally};

use crate::art::{Backcloth, CRITTER_ROWS, CRITTER_WIDTH, MOMENTS, Moment, Pose, critter_frame};
use crate::backdrop;
use crate::bank::{self, Bank};
use crate::cast::{Cast, Kind, Reuses, SLOTS, SPRITES, Shown, cast};
use crate::copper;
use crate::data;
use crate::effects::{self, Effect, Effects, Night, Scene};
use crate::gait::Gait;
use crate::gallery::{DINOSHARK_WIDTH, ROWS};
use crate::glitter::{self, Glitter, Pace};
use crate::heaven::{self, Heaven, Sky};
use crate::joystick::{Keyboard, Launch, Stick};
use crate::light;
use crate::machine::Machine;
use crate::motion::Motion;
use crate::options::{Cost, Facts, Feature, Foods};
use crate::pantry::{Change, Table};
use crate::pilot::Pilot;
use crate::place::{self, Place};
use crate::planes::Geometry;
use crate::pool::Pool;
use crate::scoreboard::{self, Board, Evening, Item, Task};
use crate::sound::Cue;
use crate::sprite;
use crate::view::{self, FINE, Fetch, Pacer, camera, fine_point};
use crate::{TILE, planes};
use crate::{bed, pantry};

mod disk;
mod loader;
mod options;
mod paula;
mod records;
mod stage;
mod title;

use disk::Disk;
use loader::{Loader, Part};
use paula::Paula;
use records::Records;
use stage::{Larder, Spare, Stage, Work};
use title::Exit;

unsafe extern "C" {
    /// Chiama la funzione allo scostamento `offset` della libreria `base`, con quei registri.
    fn dinoshark_call(base: u32, offset: i32, d0: u32, d1: u32, a0: u32, a1: u32) -> u32;
    fn dinoshark_on_stack(exec: u32, stack: *mut u32, function: extern "C" fn() -> i32) -> i32;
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
const MEMF_PUBLIC: u32 = 1;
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
/// La prima riga dello schermo: lì il copper ha già scritto i colori in cima alla lista.
const TOP_LINE: u32 = 0x2C;
/// Le righe di un quadro PAL.
const FIELD_LINES: u32 = 313;
/// Dopo il letto il dinoshark dorme ancora un po' sullo schermo: tre secondi, poi c'è il riepilogo;
/// tre e mezzo se per il riepilogo manca la memoria.
const BOARD_NIGHT: u32 = 150;
const SLEEP_FRAMES: u32 = 175;
/// Quanto dura la schermata iniziale quando la si misura: venti secondi.
const WATCH_FRAMES: u32 = 50 * 20;
/// Se il letto non arriva, la partita finisce comunque dopo mezz'ora.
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

/// Il quadro in cui siamo, contato dalla riga sotto lo schermo.
fn lines() -> u32 {
    (beam_line() + FIELD_LINES - BELOW_SCREEN) % FIELD_LINES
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

/// Aspetta che il copper abbia passato i colori in cima alla lista: chi li cambia dopo li cambia per
/// il quadro seguente.
fn wait_line_past_colours() {
    while beam_line() >= BELOW_SCREEN || beam_line() < TOP_LINE {}
}

/// Un blocco di memoria, restituito al sistema quando non serve più.
struct Memory {
    exec: u32,
    address: u32,
    bytes: usize,
}

impl Memory {
    /// Memoria Chip, quella che vede anche il chipset.
    fn chip(exec: u32, bytes: usize) -> Option<Self> {
        Self::new(exec, bytes, MEMF_CHIP)
    }

    /// Memoria qualunque: Fast se c'è, se no Chip.
    fn any(exec: u32, bytes: usize) -> Option<Self> {
        Self::new(exec, bytes, MEMF_PUBLIC)
    }

    fn new(exec: u32, bytes: usize, kind: u32) -> Option<Self> {
        let size = u32::try_from(bytes).ok()?;
        // SAFETY: AllocMem(d0 = byte, d1 = requisiti) di exec.library.
        let address = unsafe { call(exec, ALLOC_MEM, size, kind | MEMF_CLEAR, 0, 0) };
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

impl Memory {
    fn longs(&self) -> &[u32] {
        // SAFETY: come in `bytes`; AllocMem allinea ogni blocco a 8 byte.
        unsafe { core::slice::from_raw_parts(self.address as *const u32, self.bytes / 4) }
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        let size = u32::try_from(self.bytes).unwrap_or(0);
        // SAFETY: FreeMem(a1 = blocco, d0 = byte) di un blocco dato da AllocMem.
        unsafe { call(self.exec, FREE_MEM, size, 0, 0, self.address) };
    }
}

/// Tutti i quadri degli sprite in Chip (vedi [`bank`]), e dove punta ogni sprite in questo quadro.
struct Sprites {
    bank: Bank,
    chip: Memory,
    shown: [usize; 8],
    /// Quello che hanno coperto gli sprite tagliati in alto.
    covered: [Option<bank::Covered>; 8],
}

impl Sprites {
    /// Gli indirizzi degli otto sprite in questo quadro.
    fn pointers(&self) -> [u32; 8] {
        self.shown
            .map(|at| self.chip.address + u32::try_from(2 * at).unwrap_or(0))
    }

    /// Mostra nella coppia che comincia dallo sprite `first` il quadro che comincia alla parola `at`
    /// della serie, alto `rows` righe, con l'angolo in alto a sinistra nel punto `place`, `x` in quarti.
    fn show(&mut self, first: usize, at: usize, rows: usize, place: (i32, i32)) {
        let length = sprite::words(rows);
        for piece in 0..2 {
            let at = at + piece * length;
            let (start, covered) = bank::crop(self.chip.words(), at, rows, place, piece == 1);
            self.shown[first + piece] = start;
            self.covered[first + piece] = covered;
        }
    }

    /// La coppia che riparte dallo sprite `first` con `pair`, nel posto `place` della lista.
    fn again(&self, (first, pair, place): (usize, Pair, usize)) -> copper::Again {
        let data = [0, 1].map(|piece| {
            let at = pair.at + piece * sprite::words(pair.rows) + sprite::CONTROL_WORDS;
            self.chip.address + u32::try_from(2 * at).unwrap_or(0)
        });
        copper::Again {
            place,
            first,
            data,
            controls: [false, true].map(|attach| sprite::controls(pair.rows, pair.place, attach)),
        }
    }

    /// Un effetto da mostrare, con lo schermo spostato di `scroll` quarti di punto e sceso di `lift`
    /// righe.
    fn scene(&self, scene: Scene, (scroll, lift): (i32, i32)) -> Pair {
        Pair {
            at: self.bank.effect(scene.effect, scene.frame),
            rows: scene.effect.rows(),
            place: (scene.place.0 - scroll, scene.place.1 + lift),
        }
    }

    /// Rimette i disegni interi, prima di mostrare un altro quadro.
    fn restore(&mut self) {
        for covered in &mut self.covered {
            if let Some(covered) = covered.take() {
                bank::uncover(self.chip.words(), covered);
            }
        }
    }

    /// Spegne la coppia che comincia dallo sprite `first`.
    fn hide(&mut self, first: usize) {
        self.shown[first] = bank::BLANK;
        self.shown[first + 1] = bank::BLANK;
    }
}

/// Che cosa mostra una coppia di sprite: vedi [`Sprites::show`].
#[derive(Clone, Copy)]
struct Pair {
    at: usize,
    rows: usize,
    place: (i32, i32),
}

/// Un quadro già calcolato, da mettere sullo schermo tutto insieme (ADR 0072).
struct Picture {
    aim: copper::Aim,
    sky: Sky,
    pairs: [Option<Pair>; 4],
    /// Chi riusa una coppia più in basso: il suo sprite pari, che cosa mostra e in quale posto della lista.
    again: [Option<(usize, Pair, usize)>; SLOTS],
}

/// Il processore e la memoria della macchina (ADR 0045).
fn machine(exec: u32) -> Machine {
    // SAFETY: `AttnFlags` è un campo pubblico di ExecBase; AvailMem(d1 = requisiti) di exec.library.
    let (processor, fast) = unsafe {
        (
            read_volatile((exec + ATTN_FLAGS) as *const u16),
            call(exec, AVAIL_MEM, 0, MEMF_FAST | MEMF_TOTAL, 0, 0),
        )
    };
    Machine::new(processor, fast)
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

/// Lo stack del programma, in byte. Quello che dà `AmigaDOS` dipende da come si lancia, spesso 4 KB, e
/// se non basta il programma scrive in silenzio sopra la memoria di altri (ADR 0073).
const STACK_BYTES: usize = 48 * 1024;

/// L'ingresso, chiamato da `AmigaDOS` come una funzione C: prende uno stack suo e ci lavora sopra.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> i32 {
    // SAFETY: l'indirizzo 4 contiene sempre la base di exec.library.
    let exec = unsafe { read_volatile(EXEC_BASE) };
    let Some(stack) = Memory::any(exec, STACK_BYTES) else {
        print(b"Dinoshark: not enough memory\n\0", 0, 0);
        return 20;
    };
    let end = stack.address + u32::try_from(STACK_BYTES).unwrap_or(0);
    // La `StackSwapStruct`: l'inizio e la fine dello stack, e la cima.
    let mut swap = [stack.address, end, end];
    // SAFETY: lo stack è nostro finché `stack` vive, e `run` torna prima.
    let code = unsafe { dinoshark_on_stack(exec, swap.as_mut_ptr(), run) };
    // La memoria arriva a zero: la prima parola diversa è il punto più basso toccato.
    let untouched = stack.longs().iter().take_while(|long| **long == 0).count();
    print(
        b"spiaggia: stack usato %ld byte su %ld\n\0",
        u32::try_from(STACK_BYTES - 4 * untouched).unwrap_or(0),
        u32::try_from(STACK_BYTES).unwrap_or(0),
    );
    code
}

/// Tutto il programma.
extern "C" fn run() -> i32 {
    // SAFETY: l'indirizzo 4 contiene sempre la base di exec.library.
    let exec = unsafe { read_volatile(EXEC_BASE) };
    // SAFETY: OpenLibrary(a1 = nome, d0 = versione) di exec.library.
    let graphics = unsafe { call(exec, OPEN_LIBRARY, 0, 0, 0, GRAPHICS_NAME.as_ptr() as u32) };
    if graphics == 0 {
        print(b"Dinoshark: graphics.library is missing\n\0", 0, 0);
        return 20;
    }
    let launch = Launch::read(&arguments(exec));
    // I conti si leggono prima di prendere lo schermo, quando il sistema è ancora tutto acceso.
    let records = Records::load(Disk::open(exec));
    let code = show(exec, graphics, launch, records);
    // SAFETY: CloseLibrary(a1 = libreria) di una libreria aperta qui.
    unsafe { call(exec, CLOSE_LIBRARY, 0, 0, 0, graphics) };
    code
}

/// Lo schermo preso al sistema, con i canali che servono accesi. Lasciandolo torna la lista del copper
/// del sistema.
struct Takeover {
    exec: u32,
    graphics: u32,
    dma: u16,
    alone: bool,
}

impl Takeover {
    fn new(exec: u32, graphics: u32) -> Self {
        Self {
            exec,
            graphics,
            dma: read_custom(DMACONR),
            alone: false,
        }
    }

    /// Ferma gli altri processi: da qui in poi il disco non risponde più.
    fn hold(&mut self) {
        // SAFETY: Forbid di exec.library, in coppia con il Permit di `drop`.
        unsafe { call(self.exec, FORBID, 0, 0, 0, 0) };
        self.alone = true;
    }
}

impl Drop for Takeover {
    fn drop(&mut self) {
        // SAFETY: la lista del sistema, se graphics.library la dà.
        let copinit = unsafe { read_volatile((self.graphics + COPINIT) as *const u32) };
        if copinit != 0 {
            start_copper(copinit);
        }
        write_custom(DMACON, DMA_NEEDED & !self.dma);
        if self.alone {
            // SAFETY: Permit di exec.library, in coppia con il Forbid di `hold`.
            unsafe { call(self.exec, PERMIT, 0, 0, 0, 0) };
        }
    }
}

/// Spegne lo schermo del sistema, mostra la schermata iniziale, gioca la giornata sul nostro e poi
/// riaccende il suo. Da una partita cominciata dalla schermata iniziale si torna lì, finché non si
/// chiede di uscire (ADR 0092).
///
/// Lo schermo del sistema si spegne prima di preparare il nostro: sull'A1200 di serie tutta la
/// memoria è Chip, e i suoi bitplane lascerebbero al processore pochi cicli per disegnare il livello.
fn show(exec: u32, graphics: u32, launch: Launch, mut records: Records) -> i32 {
    // SAFETY: le funzioni di graphics.library, con i loro argomenti.
    let old_view = unsafe { read_volatile((graphics + ACTI_VIEW) as *const u32) };
    unsafe {
        call(graphics, LOAD_VIEW, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
    }
    let mut difficulty = launch.difficulty();
    let outcome = loop {
        match perform(exec, graphics, (launch, difficulty), records) {
            Ok(Some(outcome)) if outcome.titled && !outcome.day.quit => {
                report(&outcome);
                // Il resto della partita restituisce qui la sua memoria: serve alla schermata.
                difficulty = outcome.day.difficulty;
                records = outcome.day.records;
            }
            outcome => break outcome,
        }
    };
    // SAFETY: come sopra.
    unsafe {
        call(graphics, LOAD_VIEW, 0, 0, 0, old_view);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
        call(graphics, WAIT_TOF, 0, 0, 0, 0);
    }
    match outcome {
        Ok(Some(outcome)) => {
            report(&outcome);
            if outcome.day.days > 0 { 0 } else { 5 }
        }
        Ok(None) => 0,
        Err(Trouble::Memory) => {
            print(b"Dinoshark: not enough Chip memory\n\0", 0, 0);
            20
        }
        Err(Trouble::Disk) => {
            print(b"Dinoshark: cannot read dinoshark.dat\n\0", 0, 0);
            20
        }
    }
}

/// Scrive com'è andata una partita, per le misure.
fn report(outcome: &Outcome) {
    let day = &outcome.day;
    print(
        b"spiaggia: %ld quadri, %ld passi\n\0",
        day.frames,
        day.ticks,
    );
    print(
        b"spiaggia: %ld quadri da 1/50 s sul CIA, riga piu' tarda %ld\n\0",
        outcome.elapsed.saturating_sub(day.saving + day.away),
        outcome.busiest,
    );
    print(
        b"spiaggia: attesa %ld quadri, ha giocato il giocatore %ld\n\0",
        outcome.prepared,
        u32::from(day.playing),
    );
    print(
        b"spiaggia: a letto %ld, cibi mangiati %ld\n\0",
        u32::from(day.over()),
        day.meals(),
    );
    print(
        b"spiaggia: heap %ld byte, Chip rimasta %ld\n\0",
        u32::try_from(arena_used()).unwrap_or(0),
        outcome.chip_left,
    );
    print(
        b"spiaggia: cibi animati %ld, giornate finite %ld\n\0",
        u32::from(day.lively()),
        day.days,
    );
    print(
        b"spiaggia: in tutto %ld cibi e %ld animaletti\n\0",
        day.records.total.all_foods(),
        day.records.total.all_critters(),
    );
    print(b"spiaggia: quadri persi %ld\n\0", day.lost, 0);
    print(
        b"spiaggia: riga piu' tarda del riepilogo %ld, salvataggio %ld quadri\n\0",
        day.evening_busiest,
        day.saving,
    );
    print(
        b"spiaggia: lavoro medio %ld centesimi di quadro, il piu' pesante %ld\n\0",
        day.cost.average(),
        day.cost.percent(),
    );
}

/// Com'è andata la partita, e quanto è costata.
struct Outcome {
    day: Day,
    /// I quadri aspettati, da quando si è premuto START o dall'avvio, quelli giocati e la riga più
    /// tarda del lavoro.
    prepared: u32,
    elapsed: u32,
    busiest: u32,
    /// I byte di Chip ancora liberi con tutto lo schermo pronto.
    chip_left: u32,
    /// Si è cominciato dalla schermata iniziale.
    titled: bool,
}

/// Perché non si può giocare.
enum Trouble {
    Memory,
    Disk,
}

/// La schermata iniziale, se serve, e le giornate. `None` se si esce senza giocare.
fn perform(
    exec: u32,
    graphics: u32,
    (launch, difficulty): (Launch, Difficulty),
    mut records: Records,
) -> Result<Option<Outcome>, Trouble> {
    let preparing = frames();
    let play = !matches!(launch, Launch::Pilot(..));
    let machine = machine(exec);
    let mut stage = Stage::new(exec, records.days, difficulty).ok_or(Trouble::Memory)?;
    let mut takeover = Takeover::new(exec, graphics);
    let mut screen = None;
    // Si dichiara dopo la memoria in cui legge: se si esce prima, finisce prima lui.
    let mut loader = Loader::open(exec).ok_or(Trouble::Disk)?;
    // Se per la schermata manca memoria si gioca lo stesso, facile.
    if matches!(launch, Launch::Title | Launch::Watch) {
        screen = title::Screen::new(exec, machine, preparing, &mut loader);
    }
    stage.ask(&mut loader);
    // Per ultimi, e solo se resta memoria: senza, il gioco è lo stesso.
    if records.choices.on(Feature::Foods, machine) {
        stage.animate(exec, &mut loader);
    }
    let mut paula = Paula::new(exec, records.settings.muted);
    let mut pressed = None;
    if let Some(screen) = &mut screen {
        let watch = matches!(launch, Launch::Watch).then_some(WATCH_FRAMES);
        match screen.show(&mut stage, &mut loader, paula.as_mut(), &mut records, watch) {
            Exit::Play { since } => pressed = Some(since),
            Exit::Quit => {
                // Prima il disco, il copper e il suono lasciano la memoria che stiamo per restituire.
                let failed = loader.failed();
                drop(loader);
                drop(paula);
                drop(takeover);
                records.finish();
                return if failed { Err(Trouble::Disk) } else { Ok(None) };
            }
        }
    }
    loop {
        match stage.work(&loader) {
            Work::Done => {}
            Work::Waiting if loader.failed() => {
                drop(loader);
                drop(paula);
                drop(takeover);
                return Err(Trouble::Disk);
            }
            Work::Waiting => loader.wait(),
            Work::Ready => break,
        }
    }
    takeover.hold();
    // SAFETY: AvailMem(d1 = requisiti) di exec.library.
    let chip_left = unsafe { call(exec, AVAIL_MEM, 0, MEMF_CHIP, 0, 0) };
    // La giornata prende il posto delle tabelle della schermata, non quello dopo.
    if let Some(screen) = &mut screen {
        screen.forget();
    }
    let mut day = Day::new(&mut stage, play, (exec, machine), records, (paula, loader));
    if let Launch::Pilot(_, days) = launch {
        day.tour = days;
    }
    let since = pressed.unwrap_or(preparing);
    let titled = screen.is_some();
    // La schermata iniziale restituisce la sua memoria quando si vede il livello.
    let outcome = play_days(day, stage, takeover, screen, since);
    Ok(Some(Outcome {
        chip_left,
        titled,
        ..outcome
    }))
}

/// Gioca le giornate sullo schermo già pronto, che prende il posto di `before`, e alla fine lo
/// restituisce. `since` è il quadro da cui si aspetta.
fn play_days(
    mut day: Day,
    stage: Stage,
    takeover: Takeover,
    before: Option<title::Screen>,
    since: u32,
) -> Outcome {
    let Stage {
        geometry,
        mut planes,
        mut sprites,
        background,
        mut copper,
        mut layout,
        board_planes,
        spare,
        ..
    } = stage;
    day.background = background.address;
    day.list = copper.address;
    day.board_planes = board_planes;
    day.spare = spare;
    day.next = day.plan(geometry, (&planes, layout.reuses()), &sprites, 0);
    day.show(&mut copper, &mut layout, geometry, &mut sprites);
    day.shine(&mut copper, &layout, true);

    // Si cambia lista sotto lo schermo, così l'ultimo quadro di quella di prima resta intero.
    while beam_line() < BELOW_SCREEN {}
    start_copper(copper.address);
    write_custom(DMACON, DMA_SET | DMA_NEEDED);
    drop(before);
    let started = frames();
    let busiest = day.play(
        &mut copper,
        &mut layout,
        geometry,
        &mut planes,
        &mut sprites,
    );
    let elapsed = frames().wrapping_sub(started) & 0x00FF_FFFF;
    // Prima il copper e il suono smettono di leggere la memoria, poi la si restituisce.
    day.paula = None;
    drop(takeover);
    day.spare = None;
    if day.play || day.playing {
        day.records.finish();
    }
    Outcome {
        day,
        prepared: started.wrapping_sub(since) & 0x00FF_FFFF,
        elapsed,
        busiest,
        chip_left: 0,
        titled: false,
    }
}

/// Fa eseguire al copper la lista all'indirizzo `list`, da subito.
fn start_copper(list: u32) {
    // SAFETY: COP1LC prende un indirizzo di Chip a 32 bit; COPJMP1 riparte da lì.
    unsafe { write_volatile((CUSTOM + COP1LC) as *mut u32, list) };
    write_custom(COPJMP1, 0);
}

/// Che cosa c'è nel cielo di `cloth`: all'alba lo dice il suo passo, se no la giornata `simulation` e i quadri della
/// notte. La luna aspetta che si vedano i suoi colori.
fn sky(
    cloth: &Backcloth,
    dawn: Option<(u32, usize)>,
    moment: Option<usize>,
    progress: Fixed,
    night: u32,
    frames: u32,
) -> Sky {
    if let Some((step, _)) = dawn {
        return Sky::of_dawn(cloth, step, frames);
    }
    let dark = moment.is_some_and(|moment| moment >= light::MOONRISE);
    Sky::of_day(cloth, progress, night, dark, frames)
}

/// Quanto è accesa la luna, da 0 a 256: cresce con gli ultimi momenti della notte e cala con l'alba.
fn moonlight(dawn: Option<(u32, usize)>, moment: Option<usize>) -> u32 {
    let steps = MOMENTS.len() - 1 - light::MOONRISE;
    let lit = match (dawn, moment) {
        (Some((step, _)), _) => light::SUNRISE.saturating_sub(step),
        (None, Some(moment)) => u32::try_from(moment.saturating_sub(light::MOONRISE)).unwrap_or(0),
        (None, None) => 0,
    };
    256 * lit / u32::try_from(steps).unwrap_or(1)
}

/// La luce dei cartelli del riepilogo, che non sono al buio come il livello.
const BRIGHT: Moment = Moment {
    light: 0x00FF_FFFF,
    ..MOMENTS[0]
};

/// Mette `sky` nello sfondo all'indirizzo `background`, dietro a nuvole e colline, con le fasce lette
/// come dice `back` e lo schermo salito di `lift` righe. Restituisce se ha disegnato.
fn show_heaven(
    heaven: &mut Heaven,
    background: u32,
    sky: (Sky, usize),
    back: &[Fetch],
    lift: i32,
) -> bool {
    heaven.show(backdrop_longs(background), sky, back, lift)
}

/// I bitplane dello sfondo all'indirizzo `background`.
fn backdrop_longs<'a>(background: u32) -> &'a mut [u32] {
    // SAFETY: `background` è uno dei due blocchi di Chip degli sfondi, lungo `backdrop::BYTES` e allineato a 8
    // byte; vive quanto la partita, e chi lo chiede lo usa subito, uno alla volta.
    unsafe { core::slice::from_raw_parts_mut(background as *mut u32, heaven::LONGS) }
}

/// Mette in `place` quello che fa `make`, dopo aver liberato quello che c'era: nell'arena, che è una pila, il nuovo
/// prende così il posto del vecchio.
fn remake<T>(place: &mut T, make: impl FnOnce() -> T) {
    // SAFETY: tra le due righe nessuno guarda `place`, che è preso in prestito qui; se `make` va in panico il
    // programma si ferma lì, e non lo libera un'altra volta.
    unsafe {
        core::ptr::drop_in_place(place);
        core::ptr::write(place, make());
    }
}

/// Quello che si rifà con ogni posto nuovo: il livello e ciò che ne dipende. L'ordine è quello in cui si crea.
struct World {
    /// Il livello com'è al mattino.
    level: Level,
    /// I cibi mangiati, che nei bitplane non ci sono più o stanno sparendo.
    erased: alloc::vec::Vec<bool>,
    effects: Effects,
    /// I colori dell'acqua delle buche.
    pool: Pool,
    /// Il sole, la luna e le stelle.
    heaven: Heaven,
    motion: Motion,
    /// C'è sempre, tranne per un attimo al risveglio (vedi [`Day::renew`]).
    simulation: Option<Simulation>,
}

impl World {
    /// Il mondo di `level`, già alla sua difficoltà, con lo sfondo `cloth` nei bitplane `background`.
    fn new(
        level: Level,
        difficulty: Difficulty,
        cloth: &'static Backcloth,
        background: &[u32],
    ) -> Self {
        let erased = vec![false; level.foods().len()];
        let effects = Effects::new(&level);
        let pool = Pool::new(&level);
        let heaven = Heaven::new(cloth, background);
        // Prima della giornata: l'arena è una pila, e la giornata si rifà ogni mattina.
        let mut motion = Motion::new(level.critters().len());
        let simulation = Simulation::new(level.clone(), difficulty.tuning());
        motion.remember(&simulation);
        Self {
            level,
            erased,
            effects,
            pool,
            heaven,
            motion,
            simulation: Some(simulation),
        }
    }
}

/// Il viaggio verso il posto di domani, di notte (ADR 0096).
struct Travel {
    /// La giornata di domani, contata dalla prima.
    days: u32,
    /// Il prossimo pezzo da preparare.
    part: usize,
    /// Il livello che si sta dipingendo, con le sue buche.
    painting: Option<(Level, alloc::vec::Vec<Pit>)>,
    /// È tutto pronto.
    ready: bool,
}

/// I byte dei bitplane del livello che si puliscono insieme.
const WIPE_BYTES: usize = 4096;
/// Dopo questa riga, contata da sotto lo schermo, non si prepara un altro pezzo del posto di domani.
const LAST_PIECE: u32 = 130;

/// La giornata in corso, ciò che si è già disegnato di lei, e i conti di tutte.
struct Day {
    world: World,
    difficulty: Difficulty,
    pilot: Pilot,
    /// Qualcuno ha toccato il joystick: da lì in poi gioca lui, non il pilota automatico.
    playing: bool,
    /// Si gioca e basta: il pilota automatico non parte mai.
    play: bool,
    machine: Machine,
    /// I disegni dei cibi, e se per animarli è mancata la memoria.
    larder: Larder,
    starved: bool,
    pacer: Pacer,
    table: Table,
    facing_right: bool,
    gait: Gait,
    frames: u32,
    /// I quadri in cui il vento ha mosso le nuvole.
    wind: u32,
    /// I bitplane dello sfondo, in Chip.
    background: u32,
    /// I quadri passati dalla fine della giornata, che fanno scendere la notte.
    night: u32,
    /// Il momento della giornata che mostrano i colori della lista, come indice in `MOMENTS`.
    moment: Option<usize>,
    /// Il momento verso cui stanno andando i colori, e la prossima parte da cambiare.
    lighting: Option<(usize, usize)>,
    /// Il cielo che si sta preparando.
    shades: copper::Shades,
    /// Il riflesso del sole e della luna sul mare.
    glitter: Glitter,
    ticks: u32,
    exec: u32,
    /// La lista del copper, in Chip.
    list: u32,
    /// Il disco, per leggere il posto di domani, la memoria dove va e a che punto è.
    loader: Loader,
    spare: Option<Spare>,
    travel: Option<Travel>,
    /// Se gli altri processi sono fermi: di notte no, perché si legge il disco.
    alone: bool,
    /// Le giornate che gioca il pilota automatico prima di smettere.
    tour: u32,
    /// Le giornate arrivate al letto, e il quadro in cui è cominciata quella in corso.
    days: u32,
    morning: u32,
    /// I conti di tutte le giornate finite, e la scelta del suono.
    records: Records,
    /// Senza memoria per il suono si gioca in silenzio.
    paula: Option<Paula>,
    /// I quadri in più passati a salvare, con lo schermo fermo, e se in questo quadro si è salvato.
    saving: u32,
    saved: bool,
    /// C'è da salvare, appena il disco è libero.
    unsaved: bool,
    /// I quadri persi perché il lavoro non è finito in tempo.
    lost: u32,
    /// Quanto è costato giocare da quando si sono chiuse le impostazioni, e i quadri passati lì dentro.
    cost: Cost,
    away: u32,
    /// Il riepilogo della sera: i suoi bitplane, se c'è memoria, che cosa ci va e a che punto è.
    board_planes: Option<Memory>,
    board: Option<Board>,
    /// I conti prima di oggi e quelli di oggi, per rifare il riepilogo.
    tallies: (Tally, Tally),
    painted: usize,
    evening: Option<Evening>,
    evening_busiest: u32,
    /// A che punto è l'alba: il passo e la parte dei colori.
    dawn: Option<(u32, usize)>,
    /// Il cielo si è ridisegnato in questo quadro, e il morso che per questo aspetta il prossimo.
    moved_sky: bool,
    /// Se la luce ha già aspettato il cielo un quadro.
    yielded: bool,
    /// A che punto è la giornata. Per saperlo si divide, che al 68020 costa: non si fa a ogni quadro.
    progress: Fixed,
    held: Option<Change>,
    /// Di quanto è sceso lo schermo mostrato, e se si vede l'acqua delle buche.
    view: (i32, bool),
    /// Il prossimo quadro, calcolato alla fine di quello prima.
    next: Option<Picture>,
    /// Si è chiesto di uscire dal programma, non solo dalla partita.
    quit: bool,
}

impl Day {
    fn new(
        stage: &mut Stage,
        play: bool,
        (exec, machine): (u32, Machine),
        records: Records,
        (mut paula, loader): (Option<Paula>, Loader),
    ) -> Self {
        if let Some(paula) = &mut paula {
            paula.band.start_day();
        }
        let difficulty = stage.difficulty;
        let (level, background) = (stage.level().clone(), stage.background.longs());
        Self {
            world: World::new(level, difficulty, stage.layout.cloth, background),
            difficulty,
            pilot: Pilot::default(),
            playing: false,
            play,
            machine,
            starved: stage.starved,
            larder: stage.larder.take(),
            pacer: Pacer::default(),
            table: Table::default(),
            facing_right: true,
            gait: Gait::default(),
            frames: 0,
            wind: 0,
            background: 0,
            night: 0,
            moment: None,
            lighting: None,
            shades: copper::Shades::default(),
            glitter: Glitter::default(),
            ticks: 0,
            exec,
            list: 0,
            loader,
            spare: None,
            travel: None,
            alone: true,
            tour: 1,
            days: 0,
            morning: 0,
            records,
            paula,
            saving: 0,
            saved: false,
            unsaved: false,
            lost: 0,
            cost: Cost::default(),
            away: 0,
            board_planes: None,
            board: None,
            tallies: (Tally::default(), Tally::default()),
            painted: 0,
            evening: None,
            evening_busiest: 0,
            dawn: None,
            moved_sky: false,
            yielded: false,
            progress: Fixed::ZERO,
            held: None,
            view: (0, false),
            next: None,
            quit: false,
        }
    }

    fn meals(&self) -> u32 {
        let meal = self
            .world
            .simulation
            .as_ref()
            .map_or(0, |day| day.meal().len());
        u32::try_from(meal).unwrap_or(0)
    }

    /// Il dinoshark è arrivato al letto.
    fn over(&self) -> bool {
        self.world
            .simulation
            .as_ref()
            .is_some_and(Simulation::day_over)
    }

    /// Gioca un quadro alla volta: da solo una giornata, con un giocatore una dopo l'altra finché non
    /// esce. Restituisce la riga più tarda in cui un quadro ha finito il lavoro, contata dalla prima
    /// riga sotto lo schermo.
    fn play(
        &mut self,
        copper: &mut Memory,
        layout: &mut copper::Layout,
        geometry: Geometry,
        planes: &mut Memory,
        sprites: &mut Sprites,
    ) -> u32 {
        let mut busiest = 0;
        let mut before = None;
        let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
        while self.frames - self.morning < MOST_FRAMES {
            wait_watching(&mut keyboard);
            // Si misura sempre nello stesso punto del quadro: senza salvataggio passa un quadro giusto.
            let now = frames();
            // Prima del resto, finché il pennello è sotto lo schermo.
            self.show(copper, layout, geometry, sprites);
            if let Some(paula) = &mut self.paula {
                paula.step();
            }
            if keyboard.sound() {
                self.records.toggle_sound(self.paula.as_mut());
            }
            if keyboard.settings() {
                self.settings();
                keyboard = Keyboard::new(read_cia(CIA_A_SDR));
                before = None;
                continue;
            }
            if keyboard.quit() {
                let asked = frames();
                self.quit = options::confirm_quit(self.exec, self.list, self.paula.as_mut());
                self.away += frames().wrapping_sub(asked) & 0x00FF_FFFF;
                if self.quit {
                    break;
                }
                keyboard = Keyboard::new(read_cia(CIA_A_SDR));
                before = None;
                continue;
            }
            let extra = before.map_or(0, |before| {
                (now.wrapping_sub(before) & 0x00FF_FFFF).saturating_sub(1)
            });
            if core::mem::take(&mut self.saved) {
                self.saving += extra;
            } else {
                self.lost += extra;
                self.cost.lost += extra;
            }
            before = Some(now);
            if !self.alone {
                self.loader.poll();
            }
            let ticks = self.pacer.ticks();
            if self.evening.is_some() {
                self.draw_board(copper, layout, sprites);
            } else {
                let bitten = self.dawn.is_none() && self.change_scenery(geometry, planes);
                self.shine(copper, layout, ticks < 2 && !bitten);
            }
            // Il joystick si legge una volta per quadro, la tastiera mentre si aspetta: dal primo
            // tocco gioca il giocatore. Prima il dinoshark aspetta, poi parte il pilota.
            let stick = read_stick().or(keyboard.stick());
            self.playing |= stick.touched();
            if keyboard.escape() {
                break;
            }
            let sleeping = if self.dawn.is_some() {
                self.rest();
                self.dawn(copper, layout, geometry, planes);
                true
            } else if self.evening.is_some() {
                self.rest();
                let watching = self.watch_board(stick.fire || stick.up);
                let prepared = self.prepare(geometry, planes);
                watching || !prepared
            } else {
                self.live(ticks, stick, sprites);
                self.fall_asleep(copper, layout)
            };
            self.frames += 1;
            self.wind += u32::from(self.on(Feature::Clouds));
            if !sleeping {
                // Il pilota automatico fa vedere una giornata sola.
                if !self.goes_on() {
                    break;
                }
                self.arrive(copper, layout, geometry, sprites);
                self.dawn = Some((1, 0));
            }
            if self.evening.is_none() {
                // Il prossimo quadro mostra questo punto tra gli ultimi due passi.
                let around = (&*planes, layout.reuses());
                self.next = self.plan(geometry, around, sprites, self.pacer.part());
            }
            let lines = lines();
            busiest = busiest.max(lines);
            self.cost.add(lines);
            if self.evening.is_some() {
                self.evening_busiest = self.evening_busiest.max(lines);
            }
        }
        // La memoria in cui legge il disco sta per tornare al sistema.
        self.loader.stop();
        self.hold();
        busiest
    }

    /// Se dopo questa giornata ce n'è un'altra.
    fn goes_on(&self) -> bool {
        self.play || self.playing || self.days < self.tour
    }

    /// Ferma gli altri processi.
    fn hold(&mut self) {
        if !self.alone {
            // SAFETY: Forbid di exec.library: qui non c'è niente in viaggio verso il disco.
            unsafe { call(self.exec, FORBID, 0, 0, 0, 0) };
            self.alone = true;
        }
    }

    /// Fa ripartire gli altri processi: serve al disco.
    fn release(&mut self) {
        if self.alone {
            // SAFETY: Permit di exec.library, in coppia con il Forbid di [`Takeover::hold`] o di [`Day::hold`].
            unsafe { call(self.exec, PERMIT, 0, 0, 0, 0) };
            self.alone = false;
        }
    }

    /// Comincia a leggere dal disco il posto di domani, se c'è la memoria e se domani si gioca (ADR 0096).
    /// Il livello si ridipinge dietro al riepilogo: senza riepilogo si resta dove si è.
    fn set_out(&mut self) {
        let Some(spare) = self
            .spare
            .as_ref()
            .filter(|_| self.goes_on() && self.board_planes.is_some() && !self.loader.failed())
        else {
            return;
        };
        let to = spare.background + u32::try_from(backdrop::SOURCE_AT).unwrap_or(0);
        let days = self.records.days;
        self.release();
        let section = data::background(Place::of_day(days));
        self.loader.ask(Part::Background, section, to);
        let foods = Place::of_day(days).menu();
        self.larder.ask(foods, &mut self.loader);
        self.travel = Some(Travel {
            days,
            part: 0,
            painting: None,
            ready: false,
        });
    }

    /// Nel tempo che avanza dietro al riepilogo prepara il posto di domani, e salva quando il disco è libero.
    /// Restituisce se si può andare avanti.
    fn prepare(&mut self, geometry: Geometry, planes: &mut Memory) -> bool {
        if self.unsaved && !self.loader.reading() {
            self.unsaved = false;
            self.save();
            return false;
        }
        let Some(travel) = &mut self.travel else {
            return !self.unsaved;
        };
        if self.loader.failed() {
            // Il dischetto non c'è più: domani si resta qui. Del livello non si è ancora toccato niente.
            self.travel = None;
            return !self.unsaved;
        }
        let Some(spare) = &self.spare else {
            return true;
        };
        if self.evening.as_ref().is_some_and(Evening::first) {
            // Far comparire il riepilogo prende già tutto il quadro.
            return false;
        }
        while lines() < LAST_PIECE && self.loader.work() {}
        if !(self.loader.has(Part::Background) && self.loader.has(Part::Moving)) {
            return false;
        }
        let wipes = geometry.bytes().div_ceil(WIPE_BYTES);
        while !travel.ready && lines() < LAST_PIECE {
            let part = travel.part;
            travel.part += 1;
            if part < backdrop::PARTS {
                let longs = backdrop_longs(spare.background);
                // SAFETY: gli stessi byte, visti uno per uno.
                let bytes = unsafe {
                    core::slice::from_raw_parts_mut(longs.as_mut_ptr().cast(), backdrop::BYTES)
                };
                backdrop::paint_part(bytes, part);
            } else if part < backdrop::PARTS + wipes {
                let start = (part - backdrop::PARTS) * WIPE_BYTES;
                let end = (start + WIPE_BYTES).min(geometry.bytes());
                planes.bytes()[start..end].fill(0);
            } else if let Some((level, pits)) = &travel.painting {
                let part = part - backdrop::PARTS - wipes - 1;
                let pantry = self.larder.pantry();
                let sea = Place::of_day(travel.days).backcloth().sea;
                planes::paint_part(planes.bytes(), geometry, (level, pits, sea), pantry, part);
                travel.ready = part + 1 == planes::level_parts(level, pits);
            } else if !self.evening.as_ref().is_some_and(Evening::complete) {
                // Leggere il livello prende più di un quadro: si aspetta che non si muova più niente.
                travel.part = part;
                break;
            } else if let Ok(level) = place::level_of_day(travel.days) {
                self.saved = true;
                let level = self.difficulty.level(level);
                let pits = level.pits();
                travel.painting = Some((level, pits));
            }
        }
        travel.ready && !self.unsaved
    }

    /// Porta nel posto preparato da [`Day::prepare`], con il riepilogo ancora sullo schermo e il cielo scuro: cambiano
    /// lo sfondo dietro ai cartelli, la lista del copper e il livello.
    fn arrive(
        &mut self,
        copper: &mut Memory,
        layout: &mut copper::Layout,
        geometry: Geometry,
        sprites: &mut Sprites,
    ) {
        let Some(travel) = self.travel.take_if(|travel| travel.ready) else {
            return;
        };
        let days = travel.days;
        drop(travel);
        self.hold();
        let Some(spare) = &mut self.spare else {
            return;
        };
        let cloth = Place::of_day(days).backcloth();
        let (list, fresh) = copper::build(geometry, sprites.pointers(), cloth);
        spare.copper.words()[..list.len()].copy_from_slice(&list);
        drop(list);
        core::mem::swap(copper, &mut spare.copper);
        core::mem::swap(&mut self.background, &mut spare.background);
        *layout = fresh;
        self.list = copper.address;
        let words = copper.words();
        copper::light(words, layout, &mut self.shades, light::dawn(0));
        copper::light_part(words, layout, &mut self.shades, BRIGHT, copper::FRONT_PART);
        // Il mondo nuovo prende nell'arena il posto del vecchio, e sopra di lui torna il riepilogo.
        self.board = None;
        let (difficulty, background) = (self.difficulty, self.background);
        remake(&mut self.world, || {
            let level = place::level_of_day(days).unwrap_or_else(|_| unreachable!());
            let background = backdrop_longs(background);
            World::new(difficulty.level(level), difficulty, cloth, background)
        });
        self.board = Some(Board::new(&self.tallies.0, &self.tallies.1));
        self.glitter = Glitter::default();
        self.table = Table::default();
        self.held = None;
        // L'acqua e la terra del mattino, tutte insieme: dietro al riepilogo non si vedono.
        let pool = &mut self.world.pool;
        pool.light(&MOMENTS, 0);
        for _ in 0..2 {
            pool.show_earth(words, layout, 0);
        }
        pool.show(words, layout, (0, true), None);
        self.view = (0, true);
        while beam_line() < BELOW_SCREEN {}
        self.draw_board(copper, layout, sprites);
        start_copper(self.list);
        // Lo schermo è rimasto fermo per qualche quadro, come quando si salva.
        self.saved = true;
    }

    /// Se l'abbellimento `feature` è acceso.
    fn on(&self, feature: Feature) -> bool {
        self.records.choices.on(feature, self.machine)
    }

    /// Se i cibi e il letto si muovono.
    fn lively(&self) -> bool {
        self.larder.moving() && self.on(Feature::Foods)
    }

    /// Ferma il gioco e apre le impostazioni (ADR 0074). Quando si chiudono il conto di quanto costa
    /// giocare ricomincia, così si confronta una scelta con l'altra.
    fn settings(&mut self) {
        let opened = frames();
        let foods = match (self.larder.moving(), self.starved) {
            (true, _) => Foods::Ready,
            (false, true) => Foods::NoMemory,
            (false, false) => Foods::NextStart,
        };
        let facts = Facts {
            machine: self.machine,
            foods,
            cost: Some(self.cost),
        };
        let paula = self.paula.as_mut();
        options::open(self.exec, self.list, paula, &mut self.records, facts);
        self.cost = Cost::default();
        self.away += frames().wrapping_sub(opened) & 0x00FF_FFFF;
    }

    /// Il gioco è fermo: chi si muoveva resta dov'è arrivato.
    fn rest(&mut self) {
        if let Some(simulation) = &self.world.simulation {
            self.world.motion.remember(simulation);
        }
    }

    /// I passi della giornata in un quadro, e quello che cambiano nel livello.
    fn live(&mut self, ticks: u32, stick: Stick, sprites: &mut Sprites) {
        let Some(simulation) = &mut self.world.simulation else {
            return;
        };
        for _ in 0..ticks {
            // Arrivato al letto il dinoshark si ferma.
            let intent = if simulation.day_over() {
                Intent::default()
            } else if self.playing {
                stick.intent()
            } else if self.play {
                Intent::default()
            } else {
                self.pilot.intent(simulation)
            };
            self.world.motion.remember(simulation);
            let events = simulation.step(intent);
            for event in events {
                match event {
                    Event::Ate(food) => {
                        self.world.effects.eat(self.facing_right, food.color());
                    }
                    Event::FellInPit => self.world.effects.rescue(),
                    Event::ReachedBed => {
                        // La sera è della ninna nanna; la musica torna la mattina.
                        if let Some(paula) = &mut self.paula {
                            paula.band.stop_tune();
                        }
                    }
                    _ => {}
                }
                if let (Some(paula), Some(cue)) = (&mut self.paula, Cue::of(event)) {
                    paula.band.play(cue);
                }
            }
            self.world.effects.watch(simulation.dinoshark());
            self.ticks += 1;
        }
        self.world.effects.step();
        if let Some((frame, colour)) = self.world.effects.dyeing() {
            let at = sprites.bank.effect(Effect::Burst, frame);
            let pair = &mut sprites.chip.words()[at..at + bank::effect_words(Effect::Burst)];
            effects::dye(pair, frame, colour);
        }
    }

    /// Quello che cambia nel livello: i cibi mangiati e, dove si può, le animazioni. Va fatto subito
    /// dopo [`Day::show`], prima che il pennello arrivi ai cibi. Restituisce se è sparito un morso.
    fn change_scenery(&mut self, geometry: Geometry, planes: &mut Memory) -> bool {
        let bitten = self.erase_eaten(geometry, planes);
        if self.lively() {
            self.animate_scenery(geometry, planes);
        }
        bitten
    }

    /// Un quadro della notte: il primo fa i conti, gli altri dipingono di nascosto un pezzo del
    /// riepilogo, che compare quando è pronto e il cielo è scuro. `false` se la notte è passata.
    fn fall_asleep(&mut self, copper: &mut Memory, layout: &copper::Layout) -> bool {
        let Some(simulation) = self.world.simulation.as_ref().filter(|day| day.day_over()) else {
            return true;
        };
        self.night += 1;
        if self.night == 1 {
            let today = Tally::of_day(simulation);
            self.board = Some(Board::new(&self.records.total, &today));
            self.painted = 0;
            self.tallies = (self.records.total, today);
            self.records.total = self.records.total.plus(&today);
            self.records.days = self.records.days.saturating_add(1);
            self.days += 1;
            return true;
        }
        if self.night == 2 {
            self.set_out();
        }
        let (Some(planes), Some(board)) = (&mut self.board_planes, &self.board) else {
            if self.night == SLEEP_FRAMES {
                self.save();
            }
            return self.night < SLEEP_FRAMES;
        };
        if self.painted < scoreboard::PIECES {
            // Un quadro sì e uno no: negli altri cambiano luce l'acqua e la terra.
            if !self.night.is_multiple_of(2) {
                return true;
            }
            board.paint(planes.bytes(), self.painted);
            self.painted += 1;
        } else if self.night >= BOARD_NIGHT
            && self.lighting.is_none()
            && self.moment == Some(MOMENTS.len() - 1)
        {
            self.evening = Some(Evening::default());
            // I cartelli non sono al buio come il livello. I colori si leggono in cima allo schermo:
            // valgono dal prossimo quadro, insieme ai bitplane.
            wait_line_past_colours();
            copper::light_part(
                copper.words(),
                layout,
                &mut self.shades,
                BRIGHT,
                copper::FRONT_PART,
            );
        }
        true
    }

    /// Un quadro del riepilogo; `false` quando si può andare avanti.
    fn watch_board(&mut self, fire: bool) -> bool {
        let (Some(planes), Some(board), Some(evening)) =
            (&mut self.board_planes, &self.board, &mut self.evening)
        else {
            return false;
        };
        let before = evening.complete();
        match evening.step(board, fire) {
            Task::Nothing => {}
            Task::Item(index) => board.show(planes.bytes(), self.larder.pantry(), index),
            Task::Total(which, value) => board.total(planes.bytes(), which, value),
        }
        let done = evening.done();
        // Si salva quando si vede tutto e non si muove più niente: il disco può metterci un po'.
        self.unsaved |= evening.complete() && !before;
        !done
    }

    /// Scrive i conti su disco, se ha giocato qualcuno. Il disco ha bisogno degli altri processi:
    /// per il tempo che serve si toglie `Forbid`, e poi si riprende lo schermo, se nel frattempo
    /// qualcuno lo ha cambiato.
    fn save(&mut self) {
        if !self.records.has_disk() || !(self.play || self.playing) {
            return;
        }
        let alone = self.alone;
        self.release();
        self.saved = true;
        if let Some(paula) = &self.paula {
            paula.hush();
        }
        let saved = self.records.save();
        if alone {
            self.hold();
        }
        // Si riparte da sotto lo schermo, dove il copper non sta disegnando niente.
        while beam_line() < BELOW_SCREEN {}
        start_copper(self.list);
        write_custom(DMACON, DMA_SET | DMA_NEEDED);
        if !saved {
            print(b"Dinoshark: scores not saved\n\0", 0, 0);
        }
    }

    /// Un quadro dell'alba: schiarisce una parte dei colori e rimette un cibo al suo posto, dietro al
    /// riepilogo che si vede ancora; alla fine comincia la giornata dopo.
    fn dawn(
        &mut self,
        copper: &mut Memory,
        layout: &copper::Layout,
        geometry: Geometry,
        planes: &mut Memory,
    ) {
        let Some((step, part)) = self.dawn else {
            return;
        };
        self.refill(geometry, planes);
        let last = step == light::DAWN_STEPS;
        // I cartelli restano chiari finché si vedono: lo scenario prende il mattino con il livello.
        let part = if part == copper::FRONT_PART && self.evening.is_some() {
            part + 1
        } else {
            part
        };
        if part < copper::LIGHT_PARTS {
            copper::light_part(
                copper.words(),
                layout,
                &mut self.shades,
                light::dawn(step),
                part,
            );
            self.dawn = Some((step, part + 1));
        } else if !last {
            self.dawn = Some((step + 1, 0));
        } else if self.world.erased.contains(&true) {
            // Mancano ancora dei cibi: si finisce di rimetterli.
        } else if self.board.is_some() {
            // La giornata nuova prende un quadro tutto suo; intanto lo schermo resta com'è.
            self.renew();
        } else {
            wait_line_past_colours();
            copper::light_part(
                copper.words(),
                layout,
                &mut self.shades,
                MOMENTS[0],
                copper::FRONT_PART,
            );
            self.wake();
        }
    }

    /// Rimette nel livello uno dei cibi mangiati ieri.
    fn refill(&mut self, geometry: Geometry, planes: &mut Memory) {
        if let Some(index) = self.world.erased.iter().position(|erased| *erased) {
            let (tile, food) = self.world.level.foods()[index];
            let place = (tile.x, tile.y);
            pantry::serve(
                planes.bytes(),
                geometry,
                self.larder.pantry(),
                place,
                (food, 0),
            );
            self.world.erased[index] = false;
        }
    }

    /// Prepara la giornata nuova nello stesso livello. Prima si libera tutta quella di ieri: nell'arena,
    /// che è una pila, la nuova ne prende il posto.
    fn renew(&mut self) {
        self.board = None;
        self.world.simulation = None;
        self.world.simulation = Some(Simulation::new(
            self.world.level.clone(),
            self.difficulty.tuning(),
        ));
    }

    /// Comincia la giornata preparata da [`Day::renew`]. Il pilota automatico non torna più: se siamo
    /// qui sta giocando qualcuno.
    fn wake(&mut self) {
        self.pacer = Pacer::default();
        self.rest();
        self.facing_right = true;
        self.gait = Gait::default();
        self.world.effects.reset();
        self.morning = self.frames;
        self.night = 0;
        if let Some(paula) = &mut self.paula {
            paula.band.start_day();
        }
        self.moment = Some(0);
        self.lighting = None;
        self.evening = None;
        self.dawn = None;
    }

    /// Mostra il riepilogo al posto del livello, con lo sfondo di prima dietro ai cartelli, e gli
    /// animaletti buoni che si muovono al loro posto; se non c'è niente da contare, il dinoshark.
    fn draw_board(
        &mut self,
        copper: &mut Memory,
        layout: &mut copper::Layout,
        sprites: &mut Sprites,
    ) {
        let (Some(planes), Some(board), Some(evening), Some(simulation)) = (
            &self.board_planes,
            &self.board,
            &self.evening,
            &self.world.simulation,
        ) else {
            return;
        };
        let (x, _) = fine_point(simulation.dinoshark().position);
        let scroll = camera(x, self.world.level.width());
        let back = backdrop::fetches(layout.cloth, scroll, self.wind);
        copper::aim(
            copper.words(),
            layout,
            scoreboard::geometry(),
            copper::Aim {
                planes: planes.address,
                front: Fetch::new(0),
                lift: 0,
                background: self.background,
                back,
                ground: false,
                water: false,
            },
        );
        // Gli sprite con i bitplane, prima che il chipset li legga: chi dormiva non resta sopra i cartelli.
        sprites.restore();
        for first in (0..8).step_by(2) {
            sprites.hide(first);
        }
        let (width, rows) = (i32::try_from(DINOSHARK_WIDTH).unwrap_or(0), SPRITE_ROWS);
        if let Some(place) = board.guest(width, rows) {
            let pose = if self.frames / 25 % 2 == 0 {
                Pose::Stand
            } else {
                Pose::Breathe
            };
            let place = (FINE * place.0, place.1);
            sprites.show(0, bank::dinoshark(pose, true), ROWS, place);
        }
        let mut slots = SPRITES.into_iter();
        for (index, entry) in board.entries.iter().enumerate() {
            let Item::Critter(species) = entry.item else {
                continue;
            };
            let (Some(slot), Some(hop)) = (slots.next(), evening.hop(index)) else {
                continue;
            };
            let kind = Kind {
                species,
                demonic: false,
            };
            let frame = usize::try_from(self.frames / 6).unwrap_or(0);
            let at = sprites.bank.critter(kind, frame, true);
            let place = (FINE * entry.x, entry.y + hop);
            sprites.show(slot, at, CRITTER_ROWS, place);
        }
        copper::point_sprites(copper.words(), layout, sprites.pointers());
        copper::reuse(copper.words(), layout, [None; SLOTS]);
        let sky = self.sky();
        let face = self.face(sky);
        show_heaven(
            &mut self.world.heaven,
            self.background,
            (sky, face),
            &back,
            0,
        );
        let power = glitter::power(sky, moonlight(self.dawn, self.moment));
        let pace = if self.on(Feature::Glitter) {
            Pace::All
        } else {
            Pace::Turns
        };
        self.glitter
            .show(copper.words(), layout, (sky, power), self.frames, pace);
        // Dietro al riepilogo l'acqua torna del colore del mattino.
        if self.dawn.is_some() {
            self.world.pool.light(&MOMENTS, 0);
        }
    }

    /// Mette sullo schermo il quadro già calcolato: scorrimento e sprite insieme, prima che il chipset
    /// li legga, poi il cielo.
    fn show(
        &mut self,
        copper: &mut Memory,
        layout: &mut copper::Layout,
        geometry: Geometry,
        sprites: &mut Sprites,
    ) {
        let Some(Picture {
            aim,
            sky,
            pairs,
            again,
        }) = self.next.take()
        else {
            return;
        };
        sprites.restore();
        for (first, pair) in (0..8).step_by(2).zip(pairs) {
            match pair {
                Some(Pair { at, rows, place }) => sprites.show(first, at, rows, place),
                None => sprites.hide(first),
            }
        }
        copper::point_sprites(copper.words(), layout, sprites.pointers());
        let again = again.map(|again| again.map(|again| sprites.again(again)));
        copper::reuse(copper.words(), layout, again);
        copper::aim(copper.words(), layout, geometry, aim);
        let face = self.face(sky);
        self.moved_sky = show_heaven(
            &mut self.world.heaven,
            self.background,
            (sky, face),
            &aim.back,
            aim.lift,
        );
        self.view = (aim.lift, aim.water);
    }

    /// I colori della giornata e dell'acqua. Senza tempo libero, `free`, la luce del giorno aspetta il
    /// prossimo quadro: insieme a due passi di gioco, o a un morso, sull'A1200 di serie non ci sta.
    fn shine(&mut self, copper: &mut Memory, layout: &copper::Layout, free: bool) {
        // Se si è appena ridisegnato il sole la luce aspetta, ma un quadro solo.
        self.yielded = self.moved_sky && !self.yielded && self.moment.is_some();
        let free = free && !self.yielded;
        let moment = light::moment(self.progress, self.night);
        if free || self.night > 0 && !self.yielded {
            // L'acqua e la terra cambiano luce dopo tutto il resto: una cosa per quadro. Di notte il
            // dinoshark dorme, e c'è tempo per farle insieme, ma non quando si dipinge il riepilogo:
            // `night` cresce dopo, e qui dispari vuol dire che tocca a lui.
            let settled = self.lighting.is_none() && self.moment == Some(moment);
            let painting = self.night % 2 == 1 && self.painted < scoreboard::PIECES;
            if settled || self.night > 0 && !painting || self.moment.is_none() {
                self.world.pool.light(&MOMENTS, moment);
            }
            self.light(copper, layout, moment);
            // Se il sole è fermo c'è posto per un'altra parte: così si recupera il quadro ceduto.
            if !self.moved_sky && self.night == 0 && self.lighting.is_some() {
                self.light(copper, layout, moment);
            }
        }
        if self.world.simulation.is_some() {
            let sky = self.sky();
            let power = glitter::power(sky, moonlight(self.dawn, self.moment));
            let pace = if self.on(Feature::Glitter) {
                Pace::All
            } else if self.night > 0 || free && self.lighting.is_none() {
                Pace::Turns
            } else {
                Pace::Wait
            };
            self.glitter
                .show(copper.words(), layout, (sky, power), self.frames, pace);
        }
        let waves = self.on(Feature::Water).then_some(self.frames);
        self.world
            .pool
            .show_earth(copper.words(), layout, self.view.0);
        self.world
            .pool
            .show(copper.words(), layout, self.view, waves);
    }

    /// Che cosa c'è in cielo in questo quadro.
    /// Il quadro del sole o della luna: dove il mare luccica tutto insieme i raggi girano più fitti.
    fn face(&self, sky: Sky) -> usize {
        let pace = if self.on(Feature::Glitter) { 8 } else { 24 };
        heaven::face(sky, self.frames, pace)
    }

    fn sky(&self) -> Sky {
        if self.on(Feature::Sky) {
            sky(
                self.world.heaven.cloth(),
                self.dawn,
                self.moment,
                self.progress,
                self.night,
                self.frames,
            )
        } else {
            Sky::Empty
        }
    }

    /// Calcola il prossimo quadro: lo schermo dove guarda la telecamera e gli sprite dove sono il
    /// dinoshark, gli animaletti e gli effetti, al punto `part` tra gli ultimi due passi.
    fn plan(
        &mut self,
        geometry: Geometry,
        (planes, reuses): (&Memory, &Reuses),
        sprites: &Sprites,
        part: i32,
    ) -> Option<Picture> {
        let simulation = self.world.simulation.as_ref()?;
        // In quattro quadri il sole fa al più un punto.
        if self.frames.is_multiple_of(4) || simulation.day_over() || self.dawn.is_some() {
            self.progress = simulation.day_progress();
        }
        let dinoshark = simulation.dinoshark();
        let speed = dinoshark.velocity.x.raw();
        if speed != 0 {
            self.facing_right = speed > 0;
        }
        let (x, feet) = fine_point(self.world.motion.dinoshark(simulation, part));
        let scroll = camera(x, self.world.level.width());
        // Lo schermo sale quando il dinoshark arriva in alto: tutto scende di `lift` righe.
        let lift = view::lift(feet - SPRITE_ROWS, geometry.room());
        let aim = copper::Aim {
            planes: planes.address,
            front: Fetch::new(scroll),
            lift,
            background: self.background,
            back: backdrop::fetches(self.world.heaven.cloth(), scroll, self.wind),
            ground: true,
            water: self.world.pool.in_view(scroll),
        };
        let sky = self.sky();
        // Il dinoshark, centrato su `x`, poggia l'ultima riga del disegno sulla riga sopra
        // `feet`: una coppia agganciata.
        let pose = self.gait.pose(dinoshark);
        let half = FINE * i32::try_from(DINOSHARK_WIDTH / 2).unwrap_or(0);
        let corner = (x - half, feet - SPRITE_ROWS);
        let night = bed::tile(&self.world.level)
            .filter(|_| self.night > 0)
            .map(|tile| effects::night(self.night, tile, corner));

        // Ogni animaletto, centrato su `x`, poggia l'ultima riga del suo disegno sulla riga sopra
        // `feet`.
        let time = self.frames;
        let (width, height) = (
            FINE * i32::try_from(CRITTER_WIDTH).unwrap_or(0),
            i32::try_from(CRITTER_ROWS).unwrap_or(0),
        );
        let critters = simulation.critters().iter().enumerate();
        // Chi è lontano si scarta prima di fare i conti precisi: in un passo non si fa più di mezza casella.
        let margin = width / 2 + FINE * TILE;
        let around = scroll - margin..scroll + FINE * crate::SCREEN_WIDTH + margin;
        let critters = critters.filter(|(_, it)| around.contains(&fine_point(it.position).0));
        let shown = critters.filter_map(|(index, critter)| {
            let (x, feet) = fine_point(self.world.motion.critter(index, critter.position, part));
            let facing_right = critter.direction >= 0;
            let frame = critter_frame(critter.species, x / FINE, facing_right, time);
            let (x, feet) = (x - scroll, feet + lift);
            let seen = (-width / 2..FINE * crate::SCREEN_WIDTH + width / 2).contains(&x)
                && (0..crate::SCREEN_HEIGHT + height).contains(&feet);
            seen.then_some(Shown {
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
        let cast = cast(shown, x - scroll - width / 2, reuses);
        let free = cast.free();
        let Cast { slots, again } = cast;
        let visible = self.world.effects.visible(simulation);
        let day: [Option<Scene>; 3] = self.world.effects.day((x, feet));
        let view = (scroll, lift);
        // Le coppie più basse stanno davanti: prima gli effetti, se gli animaletti gliene lasciano,
        // poi il dinoshark, poi gli animaletti.
        let play = |scene: Scene| sprites.scene(scene, view);
        let stand = |at, (x, y): (i32, i32)| Pair {
            at,
            rows: ROWS,
            place: (x - scroll, y + lift),
        };
        let mut pairs = [None; 4];
        let mut count = 0;
        let mut push = |pair: Option<Pair>| {
            if let Some(place) = pairs.get_mut(count) {
                *place = pair;
                count += 1;
            }
        };
        let hero = match night {
            Some(Night::Asleep(asleep, front)) => {
                for scene in front.into_iter().flatten().take(free) {
                    push(Some(play(scene)));
                }
                Some(play(asleep))
            }
            Some(Night::Hop(pose, place)) => Some(stand(bank::dinoshark(pose, true), place)),
            None => {
                for scene in day.into_iter().flatten().take(free) {
                    push(Some(play(scene)));
                }
                visible.then(|| stand(bank::dinoshark(pose, self.facing_right), corner))
            }
        };
        push(hero);
        let critter = |shown: Shown| Pair {
            at: sprites
                .bank
                .critter(shown.kind, shown.frame, shown.facing_right),
            rows: CRITTER_ROWS,
            place: (shown.x, shown.y),
        };
        for shown in slots.into_iter().flatten() {
            push(Some(critter(shown)));
        }
        // Gli animaletti hanno le ultime coppie prese, nello stesso ordine.
        let mut pair = count - (SLOTS - free);
        let again = again.map(|again| {
            let here = pair;
            pair += 1;
            again.map(|(shown, place)| (2 * here, critter(shown), place))
        });
        Some(Picture {
            aim,
            sky,
            pairs,
            again,
        })
    }

    /// Porta i colori della lista verso il momento `moment`: la prima volta tutti insieme, poi una
    /// parte per quadro, perché tutti insieme non entrano in un quadro dell'A1200 di serie.
    fn light(&mut self, copper: &mut Memory, layout: &copper::Layout, moment: usize) {
        match self.lighting {
            None if self.moment.is_none() => {
                copper::light(copper.words(), layout, &mut self.shades, MOMENTS[moment]);
                self.moment = Some(moment);
            }
            None if self.moment != Some(moment) => self.lighting = Some((moment, 0)),
            None => {}
            Some((target, part)) => {
                copper::light_part(
                    copper.words(),
                    layout,
                    &mut self.shades,
                    MOMENTS[target],
                    part,
                );
                if part + 1 < copper::LIGHT_PARTS {
                    self.lighting = Some((target, part + 1));
                } else {
                    self.lighting = None;
                    self.moment = Some(target);
                }
            }
        }
    }

    /// Toglie dai bitplane i cibi mangiati da poco, un morso alla volta (ADR 0065); se si è mosso il
    /// cielo aspetta un quadro. Restituisce se ha tolto qualcosa.
    fn erase_eaten(&mut self, geometry: Geometry, planes: &mut Memory) -> bool {
        let Some(simulation) = &self.world.simulation else {
            return false;
        };
        let foods = self.world.level.foods();
        let mut change = |change: Change| {
            let tile = |index: usize| (foods[index].0.x, foods[index].0.y);
            match change {
                Change::Bite {
                    index,
                    bite,
                    from_left,
                } => pantry::bite(planes.bytes(), geometry, tile(index), bite, from_left),
                Change::Gone(index) => pantry::clear(planes.bytes(), geometry, tile(index)),
            }
        };
        for (index, (tile, _)) in foods.iter().enumerate() {
            if simulation.is_eaten(index) && !self.world.erased[index] {
                self.world.erased[index] = true;
                let from_left = effects::from_left(simulation.dinoshark().position.x, tile.x);
                if let Some(gone) = self.table.start(index, from_left) {
                    change(gone);
                }
            }
        }
        let next = self.table.step();
        let now = if self.held.is_some() || self.moved_sky {
            core::mem::replace(&mut self.held, next)
        } else {
            next
        };
        let bitten = now.is_some();
        if let Some(now) = now {
            change(now);
        }
        bitten
    }

    /// Fa avanzare l'animazione dei cibi e del letto che si vedono, a turno.
    fn animate_scenery(&self, geometry: Geometry, planes: &mut Memory) {
        let Some(simulation) = &self.world.simulation else {
            return;
        };
        let level = &self.world.level;
        let larder = self.larder.pantry();
        let (x, _) = fine_point(simulation.dinoshark().position);
        let scroll = camera(x, level.width());
        if let (Some(tile), Some(frame)) = (bed::tile(level), bed::turn(self.frames)) {
            let left = TILE * tile.0 + bed::LEFT - scroll / FINE;
            if (-bed::WIDTH..crate::SCREEN_WIDTH).contains(&left) {
                bed::make(planes.bytes(), geometry, tile, frame);
            }
        }
        for (index, (tile, food)) in level.foods().iter().enumerate() {
            let Some(frame) = pantry::turn(index, self.frames) else {
                continue;
            };
            let left = TILE * tile.x - scroll / FINE;
            if !self.world.erased[index] && (-TILE..crate::SCREEN_WIDTH).contains(&left) {
                let place = (tile.x, tile.y);
                pantry::serve(planes.bytes(), geometry, larder, place, (*food, frame));
            }
        }
    }
}
