//! Gli effetti della spiaggia, scritti da `art/effects/effects.py`: non si cambiano a mano.

/// Le stelline di quando mangia: `m` è il colore del cibo.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const BURST_ROWS: usize = 48;
pub const BURST: [usize; 6] = [0, 140, 380, 548, 668, 740];

/// Gli spruzzi di quando cade in acqua, con la superficie in fondo.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const SPLASH_ROWS: usize = 32;
pub const SPLASH: [usize; 6] = [740, 822, 1010, 1190, 1318, 1402];

/// La bolla che lo salva: due quadri che tremano, e lo scoppio.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const BUBBLE_ROWS: usize = 48;
pub const BUBBLE: [usize; 4] = [1402, 1838, 2292, 2392];

/// Il dinoshark che dorme, allineato al letto: manca quello che sta sotto la coperta.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const ASLEEP_ROWS: usize = 32;
pub const ASLEEP: [usize; 3] = [2392, 2514, 2628];

/// La cuffia da notte.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const NIGHTCAP_ROWS: usize = 16;
pub const NIGHTCAP: [usize; 2] = [2628, 2692];

/// Le zeta di chi dorme.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const DREAM_ROWS: usize = 28;
pub const DREAM: [usize; 5] = [2692, 2728, 2770, 2830, 2890];
