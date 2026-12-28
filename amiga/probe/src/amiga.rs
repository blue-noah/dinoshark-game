//! La sonda sull'Amiga: l'ingresso chiamato da `AmigaDOS`. Memoria, console e orologio vengono da
//! `dinoshark_amiga_rt`.

use dinoshark_amiga_rt::{frames, print};

use crate::{EXPECTED, LEVEL, TICKS, play};

/// L'ingresso, chiamato da `AmigaDOS` come una funzione C.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> i32 {
    let before = frames();
    let Ok(outcome) = play(LEVEL, TICKS) else {
        print(b"dinoshark: livello illeggibile\n\0", 0, 0);
        return 20;
    };
    let elapsed = frames().wrapping_sub(before) & 0x00FF_FFFF;
    print(
        b"dinoshark: impronta %08lx, attesa %08lx\n\0",
        outcome.fingerprint,
        EXPECTED,
    );
    print(
        b"dinoshark: %ld passi in %ld quadri da 1/50 s\n\0",
        TICKS,
        elapsed,
    );
    print(b"dinoshark: %ld eventi\n\0", outcome.events, 0);
    if outcome.fingerprint == EXPECTED {
        0
    } else {
        10
    }
}
