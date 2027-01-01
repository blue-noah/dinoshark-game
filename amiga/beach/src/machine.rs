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

/// La macchina trovata all'avvio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Machine {
    /// `AttnFlags` di exec.library.
    processor: u16,
    /// Tutta la Fast montata, in byte.
    fast: u32,
}

impl Machine {
    #[must_use]
    pub const fn new(processor: u16, fast: u32) -> Self {
        Self { processor, fast }
    }

    /// Se è almeno quella di riferimento (vedi [`is_reference`]).
    #[must_use]
    pub const fn is_reference(self) -> bool {
        is_reference(self.processor, self.fast)
    }

    /// Il nome del processore: 68020, 68030, 68040 o 68060.
    #[must_use]
    pub const fn model(self) -> u32 {
        match self.processor {
            bits if bits & 1 << 7 != 0 => 68060,
            bits if bits & 1 << 3 != 0 => 68040,
            bits if bits & 1 << 2 != 0 => 68030,
            _ => 68020,
        }
    }

    /// I MB di Fast, arrotondati: il sistema ne tiene un po' per sé.
    #[must_use]
    pub const fn fast_megabytes(self) -> u32 {
        (self.fast + (1 << 19)) >> 20
    }
}

#[cfg(test)]
mod tests;
