//! La memoria dinamica del core ([`crate::heap`]), in una zona fissa della pagina 3.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::{addr_of_mut, null_mut};

use crate::heap::Heap;

/// I byte per il core: il livello, gli animaletti, i cibi e gli eventi di un passo.
const SIZE: usize = 2560;
static mut MEMORY: [u8; SIZE] = [0; SIZE];

struct Arena;

#[global_allocator]
static ARENA: Arena = Arena;

fn heap() -> Heap<'static> {
    // SAFETY: un solo filo di esecuzione, e le interruzioni non chiedono memoria.
    Heap::new(unsafe { &mut *addr_of_mut!(MEMORY) })
}

fn base() -> *mut u8 {
    addr_of_mut!(MEMORY).cast()
}

/// Prima di ogni richiesta, una volta.
pub fn start() {
    heap().clear();
}

// SAFETY: i blocchi non si sovrappongono e restano fermi; sullo Z80 nessun tipo chiede un allineamento.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        heap()
            .take(layout.size())
            .map_or(null_mut(), |at| base().wrapping_add(at))
    }

    unsafe fn dealloc(&self, block: *mut u8, _: Layout) {
        heap().give(block as usize - base() as usize);
    }
}
