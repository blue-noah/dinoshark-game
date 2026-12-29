//! La memoria, il panico, la console e l'orologio sull'Amiga.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::panic::PanicInfo;

/// La trappola uaelib: esiste solo negli emulatori, dove a `$F0FF60` c'è un `JSR` o la A-line.
const UAELIB: *const u16 = 0x00F0_FF60 as *const u16;
/// La porta di debug di `WinUAE` e Copperline: argomenti a `$BFFF00`, formato a `$BFFF04`. Su un Amiga
/// vero sono registri del CIA-B, quindi si scrivono solo se c'è la trappola.
const DEBUG_ARGUMENT: *mut u32 = 0x00BF_FF00 as *mut u32;
const DEBUG_FORMAT: *mut u32 = 0x00BF_FF04 as *mut u32;
/// Il contatore TOD del CIA-A: tre byte, dal più alto al più basso. Leggere il più alto lo ferma
/// finché non si legge il più basso, così i tre byte sono dello stesso istante.
const TOD_HIGH: *const u8 = 0x00BF_EA01 as *const u8;
const TOD_MIDDLE: *const u8 = 0x00BF_E901 as *const u8;
const TOD_LOW: *const u8 = 0x00BF_E801 as *const u8;

fn in_emulator() -> bool {
    // SAFETY: $F0FF60 sta nello spazio della ROM estesa, leggibile su ogni Amiga.
    let word = unsafe { core::ptr::read_volatile(UAELIB) };
    word == 0x4EB9 || word == 0xA00E
}

/// Scrive una riga sulla console dell'emulatore; il formato è quello di `printf` e finisce con zero.
pub fn print(format: &'static [u8], first: u32, second: u32) {
    if in_emulator() {
        // SAFETY: la porta di debug dell'emulatore, che c'è perché c'è la trappola.
        unsafe {
            core::ptr::write_volatile(DEBUG_ARGUMENT, first);
            core::ptr::write_volatile(DEBUG_ARGUMENT, second);
            core::ptr::write_volatile(DEBUG_FORMAT, format.as_ptr() as u32);
        }
    }
}

/// I quadri video contati dal CIA-A da quando la macchina è accesa, modulo 2^24.
#[must_use]
pub fn frames() -> u32 {
    // SAFETY: registri del CIA-A, leggibili su ogni Amiga; l'ordine alto, medio, basso è richiesto.
    unsafe {
        let high = u32::from(core::ptr::read_volatile(TOD_HIGH));
        let middle = u32::from(core::ptr::read_volatile(TOD_MIDDLE));
        let low = u32::from(core::ptr::read_volatile(TOD_LOW));
        (high << 16) | (middle << 8) | low
    }
}

/// Un'arena di memoria a pila: si va avanti a ogni richiesta e si torna indietro quando si libera
/// l'ultimo blocco dato. Basta ai nostri programmi, dove quasi tutto ciò che si libera è l'ultimo
/// arrivato: gli eventi di ogni passo della simulazione.
struct Arena {
    memory: UnsafeCell<[u8; ARENA_BYTES]>,
    used: UnsafeCell<usize>,
}

/// Sei volte quello che usa la spiaggia, 21 KB: sull'A1200 di serie l'arena sta in Chip, e ogni KB in
/// più manca alla grafica (ADR 0045).
const ARENA_BYTES: usize = 128 * 1024;

// SAFETY: i programmi hanno un solo filo di esecuzione e nessuna interruzione tocca l'arena.
unsafe impl Sync for Arena {}

// SAFETY: ogni blocco è allineato come chiesto e non si sovrappone a nessun blocco ancora in uso.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: un solo filo di esecuzione, quindi nessun altro accesso a `used` nel frattempo.
        let used = unsafe { &mut *self.used.get() };
        let base = self.memory.get().cast::<u8>();
        let start = (base as usize + *used).next_multiple_of(layout.align()) - base as usize;
        let end = start + layout.size();
        if end > ARENA_BYTES {
            return core::ptr::null_mut();
        }
        *used = end;
        // SAFETY: `start` è dentro l'arena, perché `end` non la supera.
        unsafe { base.add(start) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: come in `alloc`.
        let used = unsafe { &mut *self.used.get() };
        let start = pointer as usize - self.memory.get() as usize;
        if start + layout.size() == *used {
            *used = start;
        }
    }
}

/// I byte dell'arena in uso adesso.
#[must_use]
pub fn arena_used() -> usize {
    // SAFETY: un solo filo di esecuzione, e si legge soltanto.
    unsafe { *ARENA.used.get() }
}

#[global_allocator]
static ARENA: Arena = Arena {
    memory: UnsafeCell::new([0; ARENA_BYTES]),
    used: UnsafeCell::new(0),
};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    print(b"dinoshark: panico\n\0", 0, 0);
    loop {
        core::hint::spin_loop();
    }
}
