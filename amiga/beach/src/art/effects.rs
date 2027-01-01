//! Gli effetti della spiaggia, scritti da `art/effects/effects.py`: non si cambiano a mano.

/// Le stelline di quando mangia: `m` è il colore del cibo.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const BURST_ROWS: usize = 48;
pub const BURST: [usize; 6] = [0, 248, 620, 836, 956, 1028];

/// Gli spruzzi di quando cade in acqua, con la superficie in fondo.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const SPLASH_ROWS: usize = 40;
pub const SPLASH: [usize; 7] = [1028, 1410, 1952, 2462, 2796, 3050, 3122];

/// La bolla che lo salva: due quadri che tremano, e lo scoppio.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const BUBBLE_ROWS: usize = 48;
pub const BUBBLE: [usize; 4] = [3122, 3610, 4120, 4248];

/// Il dinoshark che dorme, allineato al letto: manca quello che sta sotto la coperta.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const ASLEEP_ROWS: usize = 32;
pub const ASLEEP: [usize; 3] = [4248, 4370, 4484];

/// La cuffia da notte.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const NIGHTCAP_ROWS: usize = 16;
pub const NIGHTCAP: [usize; 2] = [4484, 4556];

/// Le zeta di chi dorme.
/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo.
pub const DREAM_ROWS: usize = 28;
pub const DREAM: [usize; 5] = [4556, 4624, 4708, 4798, 4922];
