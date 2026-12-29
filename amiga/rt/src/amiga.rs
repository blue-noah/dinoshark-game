//! La memoria, il panico, la console e l'orologio sull'Amiga.

use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::panic::PanicInfo;

use crate::arena::Stack;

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

/// La memoria di tutto il programma, data e ripresa da [`Stack`].
struct Arena {
    memory: UnsafeCell<[u8; ARENA_BYTES]>,
    stack: UnsafeCell<Stack>,
}

/// Sei volte quello che usa la spiaggia, 21 KB: sull'A1200 di serie l'arena sta in Chip, e ogni KB in
/// più manca alla grafica (ADR 0045).
const ARENA_BYTES: usize = 128 * 1024;

// SAFETY: i programmi hanno un solo filo di esecuzione e nessuna interruzione tocca l'arena.
unsafe impl Sync for Arena {}

// SAFETY: ogni blocco è allineato come chiesto e non si sovrappone a nessun blocco ancora in uso.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base = self.memory.get().cast::<u8>();
        // SAFETY: un solo filo di esecuzione. Della memoria, `take` tocca solo l'intestazione del
        // blocco nuovo, che non è di nessuno.
        let (stack, memory) = unsafe {
            (
                &mut *self.stack.get(),
                core::slice::from_raw_parts_mut(base, ARENA_BYTES),
            )
        };
        match stack.take(memory, layout) {
            // SAFETY: `start` è dentro l'arena.
            Some(start) => unsafe { base.add(start) },
            None => core::ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, _: Layout) {
        let base = self.memory.get().cast::<u8>();
        // SAFETY: come in `alloc`: si toccano solo le intestazioni.
        let (stack, memory) = unsafe {
            (
                &mut *self.stack.get(),
                core::slice::from_raw_parts_mut(base, ARENA_BYTES),
            )
        };
        stack.give_back(memory, pointer as usize - base as usize);
    }
}

/// I byte dell'arena in uso adesso.
#[must_use]
pub fn arena_used() -> usize {
    // SAFETY: un solo filo di esecuzione, e si legge soltanto.
    unsafe { (*ARENA.stack.get()).used() }
}

#[global_allocator]
static ARENA: Arena = Arena {
    memory: UnsafeCell::new([0; ARENA_BYTES]),
    stack: UnsafeCell::new(Stack::new()),
};

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    print(b"dinoshark: panico\n\0", 0, 0);
    loop {
        core::hint::spin_loop();
    }
}
