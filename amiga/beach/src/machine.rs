//! Su che macchina gira il gioco: decide all'avvio quali abbellimenti si vedono (ADR 0045).

/// I bit di `AttnFlags` di exec.library per il 68030, il 68040 e il 68060. Un processore accende anche
/// i bit di quelli prima di lui, ma non tutte le ROM lo fanno: basta uno dei tre.
const FAST_PROCESSORS: u16 = 1 << 2 | 1 << 3 | 1 << 7;

/// La Fast che serve, in byte: 4 MB, meno quello che il sistema tiene per sé di una scheda da 4.
const ENOUGH_FAST: u32 = 7 << 19;

/// Se la macchina è almeno quella di riferimento: un 68030 e 4 MB di Fast. `processor` è
/// `AttnFlags`, `fast` tutta la Fast montata, anche se già in uso.
#[must_use]
pub const fn is_reference(processor: u16, fast: u32) -> bool {
    processor & FAST_PROCESSORS != 0 && fast >= ENOUGH_FAST
}

#[cfg(test)]
mod tests;
