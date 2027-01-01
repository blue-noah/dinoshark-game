//! La memoria dinamica del core: una lista di blocchi contigui, in pochi KB della pagina 3.
//!
//! Ogni blocco comincia con due byte: la sua lunghezza, intestazione compresa, sempre pari; il bit 0 dice
//! se è occupato. Si prende il primo blocco libero che basta, e i blocchi liberi vicini si uniscono
//! mentre si cerca. Il core tiene pochi blocchi per tutta la giornata e a ogni passo ne chiede uno o due
//! che restituisce subito: la ricerca è corta.

/// I byte dell'intestazione di un blocco.
const HEADER: usize = 2;
/// Il bit di un blocco occupato.
const USED: u16 = 1;

/// Una zona di memoria da dividere in blocchi.
pub struct Heap<'a> {
    memory: &'a mut [u8],
}

impl<'a> Heap<'a> {
    /// La zona `memory`, tutta libera dopo [`Heap::clear`].
    pub const fn new(memory: &'a mut [u8]) -> Self {
        Self { memory }
    }

    /// Un solo blocco libero, lungo quanto la zona.
    pub fn clear(&mut self) {
        let whole = self.memory.len() & !1;
        self.write(0, whole, 0);
    }

    fn read(&self, at: usize) -> (usize, bool) {
        let word = u16::from_le_bytes([self.memory[at], self.memory[at + 1]]);
        (usize::from(word & !USED), word & USED != 0)
    }

    #[allow(
        clippy::cast_possible_truncation,
        reason = "la zona è più piccola di 64 KB"
    )]
    fn write(&mut self, at: usize, length: usize, used: u16) {
        [self.memory[at], self.memory[at + 1]] = (length as u16 | used).to_le_bytes();
    }

    /// Un blocco di almeno `size` byte: dove comincia nella zona, se c'è posto.
    pub fn take(&mut self, size: usize) -> Option<usize> {
        let end = self.memory.len() & !1;
        let wanted = (size + HEADER + 1) & !1;
        let mut at = 0;
        while at < end {
            let (mut length, used) = self.read(at);
            if !used {
                while at + length < end {
                    let (next, next_used) = self.read(at + length);
                    if next_used {
                        break;
                    }
                    length += next;
                }
                if length >= wanted {
                    // Un avanzo di sola intestazione resta nel blocco.
                    let taken = if length - wanted > HEADER {
                        wanted
                    } else {
                        length
                    };
                    if taken < length {
                        self.write(at + taken, length - taken, 0);
                    }
                    self.write(at, taken, USED);
                    return Some(at + HEADER);
                }
                self.write(at, length, 0);
            }
            at += length;
        }
        None
    }

    /// Restituisce il blocco che comincia a `at`.
    pub fn give(&mut self, at: usize) {
        let (length, _) = self.read(at - HEADER);
        self.write(at - HEADER, length, 0);
    }

    /// I byte che il blocco a `at` può contenere.
    #[must_use]
    pub fn room(&self, at: usize) -> usize {
        self.read(at - HEADER).0 - HEADER
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_an_empty_heap_when_taking_two_blocks_then_they_do_not_overlap() {
        let mut memory = [0xFF; 64];
        let mut heap = Heap::new(&mut memory);
        heap.clear();

        let first = heap.take(10).expect("c'è posto");
        let second = heap.take(7).expect("c'è posto");

        assert!(second >= first + 10 + HEADER);
        assert!(heap.room(first) >= 10 && heap.room(second) >= 7);
    }

    #[test]
    fn given_a_full_heap_when_taking_then_there_is_no_block() {
        let mut memory = [0; 32];
        let mut heap = Heap::new(&mut memory);
        heap.clear();

        assert_eq!(heap.take(31), None);
        assert_eq!(heap.take(30), Some(HEADER));
        assert_eq!(heap.take(1), None);
    }

    #[test]
    fn given_neighbours_given_back_when_taking_a_larger_block_then_they_are_joined() {
        let mut memory = [0; 64];
        let mut heap = Heap::new(&mut memory);
        heap.clear();
        let blocks: Vec<usize> = (0..4).map(|_| heap.take(14).expect("c'è posto")).collect();
        assert_eq!(heap.take(14), None);

        heap.give(blocks[1]);
        heap.give(blocks[2]);

        assert_eq!(heap.take(30), Some(blocks[1]));
    }

    #[test]
    fn given_many_steps_when_blocks_come_and_go_then_the_heap_does_not_wear_out() {
        let mut memory = [0; 256];
        let mut heap = Heap::new(&mut memory);
        heap.clear();
        let kept = heap.take(50).expect("c'è posto");

        for step in 0..1000 {
            let a = heap.take(1 + step % 90).expect("c'è posto");
            let b = heap.take(1 + step % 40).expect("c'è posto");
            heap.give(a);
            heap.give(b);
        }

        heap.give(kept);
        assert_eq!(heap.take(254), Some(HEADER));
    }
}
