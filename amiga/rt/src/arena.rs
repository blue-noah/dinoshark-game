//! L'arena: una pila di blocchi di memoria.
//!
//! Si va avanti a ogni richiesta. Un blocco liberato in cima si toglie subito; uno liberato in mezzo
//! resta lì, segnato, finché non si liberano quelli sopra: allora se ne vanno insieme. Così ogni
//! giornata restituisce tutta la sua memoria, in qualunque ordine la liberi (ADR 0057).

use core::alloc::Layout;

/// Prima di ogni blocco: dov'era la cima senza di lui, e dove comincia il blocco sotto. Il bit più
/// alto della prima parola dice che è stato liberato.
const HEADER: usize = 8;
const FREED: u32 = 1 << 31;
/// Nessun blocco: prima del primo c'è la sua intestazione. È zero perché così l'arena vuota è tutta
/// zeri e resta nella sezione BSS, fuori dal file del programma.
const NONE: u32 = 0;

/// Fin dove è piena un'arena; la memoria la dà chi chiama, sempre la stessa.
#[derive(Debug)]
pub struct Stack {
    used: u32,
    /// Dove comincia il blocco in cima.
    top: u32,
}

impl Stack {
    pub const fn new() -> Self {
        Self { used: 0, top: NONE }
    }

    /// I byte in uso, con le intestazioni e i blocchi liberati in mezzo.
    pub fn used(&self) -> usize {
        self.used as usize
    }

    /// Il posto di un blocco nuovo in `memory`; `None` se non ci sta.
    pub fn take(&mut self, memory: &mut [u8], layout: Layout) -> Option<usize> {
        let base = memory.as_ptr() as usize;
        // L'allineamento è una potenza di due: niente divisioni, che il 68020 fa piano.
        let align = layout.align() - 1;
        let start = ((base + self.used() + HEADER + align) & !align) - base;
        let end = start.checked_add(layout.size())?;
        if end > memory.len() {
            return None;
        }
        write(memory, start - 8, self.used);
        write(memory, start - 4, self.top);
        self.top = u32::try_from(start).ok()?;
        self.used = u32::try_from(end).ok()?;
        Some(start)
    }

    /// Libera il blocco che comincia a `start`, dato da [`Stack::take`].
    pub fn give_back(&mut self, memory: &mut [u8], start: usize) {
        let before = read(memory, start - 8);
        write(memory, start - 8, before | FREED);
        while self.top != NONE {
            let top = self.top as usize;
            let before = read(memory, top - 8);
            if before & FREED == 0 {
                break;
            }
            self.used = before & !FREED;
            self.top = read(memory, top - 4);
        }
    }
}

fn read(memory: &[u8], at: usize) -> u32 {
    let mut bytes = [0; 4];
    bytes.copy_from_slice(&memory[at..at + 4]);
    u32::from_ne_bytes(bytes)
}

fn write(memory: &mut [u8], at: usize, value: u32) {
    memory[at..at + 4].copy_from_slice(&value.to_ne_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(size: usize, align: usize) -> Layout {
        Layout::from_size_align(size, align).unwrap()
    }

    #[test]
    fn given_blocks_when_freeing_them_in_any_order_then_all_the_memory_comes_back() {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let mut memory = [0; 256];
            let mut stack = Stack::new();
            let kept = stack.take(&mut memory, layout(5, 1)).unwrap();
            let used = stack.used();
            let blocks = [10, 3, 40].map(|size| stack.take(&mut memory, layout(size, 4)).unwrap());

            for index in order {
                stack.give_back(&mut memory, blocks[index]);
            }

            assert_eq!(stack.used(), used, "{order:?}");
            stack.give_back(&mut memory, kept);
            assert_eq!(stack.used(), 0);
        }
    }

    #[test]
    fn given_a_block_freed_below_another_when_taking_more_then_the_living_ones_are_not_touched() {
        let mut memory = [0; 256];
        let mut stack = Stack::new();
        let first = stack.take(&mut memory, layout(16, 8)).unwrap();
        let second = stack.take(&mut memory, layout(16, 8)).unwrap();
        memory[second..second + 16].fill(7);

        stack.give_back(&mut memory, first);
        let third = stack.take(&mut memory, layout(16, 8)).unwrap();
        memory[third..third + 16].fill(9);

        assert!(third >= second + 16);
        assert!(memory[second..second + 16].iter().all(|byte| *byte == 7));
        for start in [first, second, third] {
            assert_eq!((memory.as_ptr() as usize + start) % 8, 0);
        }
    }

    #[test]
    fn given_a_full_arena_when_taking_a_block_then_there_is_none_and_nothing_changes() {
        let mut memory = [0; 64];
        let mut stack = Stack::new();
        stack.take(&mut memory, layout(30, 1)).unwrap();
        let used = stack.used();

        assert_eq!(stack.take(&mut memory, layout(30, 1)), None);
        assert_eq!(stack.used(), used);
    }
}
