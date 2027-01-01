//! Ciò che tocca l'hardware: l'avvio, la memoria, il V9968, i comandi e il suono.

mod call;
mod memory;
mod start;
mod vdp;

#[cfg(not(feature = "core-check"))]
mod assets;
#[cfg(not(feature = "core-check"))]
mod cast;
#[cfg(not(feature = "core-check"))]
mod controls;
#[cfg(not(feature = "core-check"))]
mod play;
#[cfg(not(feature = "core-check"))]
mod scene;
#[cfg(not(feature = "core-check"))]
mod title;

#[cfg(feature = "core-check")]
mod check;
/// La partita di riferimento, la stessa della sonda dell'Amiga.
#[cfg(feature = "core-check")]
#[path = "../../../amiga/probe/src/reference.rs"]
#[allow(dead_code, reason = "qui serve solo la partita")]
mod reference;

use call::{mark, text_put, text_screen};

/// I segnali per gli script di openMSX.
#[allow(dead_code, reason = "ogni ROM ne usa alcuni")]
mod marks {
    /// La partita comincia.
    pub const GAME: u8 = 1;
    /// La verifica è finita e il risultato è scritto.
    pub const END: u8 = 2;
    /// Un passo della simulazione comincia.
    pub const TICK: u8 = 3;
    /// Il passo è finito.
    pub const TICKED: u8 = 4;
    /// Il titolo è sullo schermo.
    pub const TITLE: u8 = 5;
    /// Un quadro del gioco è pronto.
    pub const DRAWN: u8 = 6;
    /// La giornata è finita e si vede il conto.
    pub const EVENING: u8 = 7;
    /// Un panico.
    pub const PANIC: u8 = 0xEE;
}

fn note(what: u8) {
    // SAFETY: una routine che ritorna soltanto.
    unsafe { mark(what) };
}

/// Chiama `routine`, che sta nel banco lontano della ROM, e torna: solo dagli altri moduli, e
/// `tools/place.py` lo controlla.
fn far<T>(routine: extern "C" fn(&mut T), argument: &mut T) {
    unsafe extern "C" {
        fn far_call(routine: *const (), argument: *mut ());
    }
    // SAFETY: la routine riceve il riferimento che vuole; `far_call` sta in pagina 1 e rimette il banco
    // dell'altro codice.
    unsafe { far_call(routine as *const (), core::ptr::from_mut(argument).cast()) };
}

fn write(text: &[u8]) {
    for &character in text {
        // SAFETY: una chiamata del BIOS, dopo `text_screen`.
        unsafe { text_put(character) };
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    note(marks::PANIC);
    loop {}
}

/// L'avvio, chiamato da `start.s` con le interruzioni spente e le variabili a zero.
#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
    memory::start();
    let v9968 = vdp::find();
    // SAFETY: una chiamata del BIOS, che sta in pagina 0.
    unsafe { text_screen() };
    write(b"Dinoshark\r\n\r\n");
    if !v9968 {
        write(b"This game needs the V9968,\r\nthe VDP of the MSX2++.");
    }
    #[cfg(feature = "core-check")]
    if v9968 {
        check::run();
    }
    #[cfg(not(feature = "core-check"))]
    if v9968 {
        play::run();
    }
    loop {}
}
