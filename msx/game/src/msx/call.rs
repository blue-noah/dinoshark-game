//! Le routine in assembly (`start.s`, `game.s`, `cast.s`, `sound.s`), chiamate con l'assembly in linea.
//!
//! Con `extern "C"` il compilatore deve supporre che una routine richiami Rust: allora ogni funzione che ci
//! arriva, e con il gestore dei panici quasi tutto il core, tiene le sue variabili sulla pila, e allo Z80
//! costano il doppio. Così invece sa che nessuna richiama nessuno, e le variabili hanno un indirizzo fisso.
//! Gli argomenti e i risultati stanno nei registri dello `__sdcccall(1)` di SDCC; IX e IY restano com'erano.

use core::arch::asm;

/// Chiama la routine con gli argomenti nei registri dati e, se c'è, restituisce A.
macro_rules! routine {
    ($(#[$comment:meta])* $name:ident = $symbol:literal ($($argument:ident: $kind:ty => $register:tt),*)) => {
        $(#[$comment])*
        #[inline(always)]
        pub unsafe fn $name($($argument: $kind),*) -> u8 {
            let result;
            // SAFETY: chi chiama rispetta le condizioni della routine, che cambia solo questi registri.
            unsafe {
                routine!(@call $symbol, result, $($register $argument),*);
            }
            result
        }
    };
    (@call $symbol:literal, $result:ident,) => {
        asm!(concat!("call ", $symbol), out("a") $result, out("bc") _, out("de") _, out("hl") _)
    };
    (@call $symbol:literal, $result:ident, a $a:ident) => {
        asm!(concat!("call ", $symbol), inlateout("a") $a => $result, out("bc") _, out("de") _, out("hl") _)
    };
    (@call $symbol:literal, $result:ident, a $a:ident, l $l:ident) => {
        asm!(concat!("call ", $symbol), inlateout("a") $a => $result, inlateout("hl") u16::from($l) => _,
            out("bc") _, out("de") _)
    };
    (@call $symbol:literal, $result:ident, a $a:ident, de $de:ident) => {
        asm!(concat!("call ", $symbol), inlateout("a") $a => $result, inlateout("de") $de => _,
            out("bc") _, out("hl") _)
    };
    (@call $symbol:literal, $result:ident, hl $hl:ident) => {
        asm!(concat!("call ", $symbol), inlateout("hl") $hl => _, out("a") $result, out("bc") _, out("de") _)
    };
    (@call $symbol:literal, $result:ident, hl $hl:ident, de $de:ident) => {
        asm!(concat!("call ", $symbol), inlateout("hl") $hl => _, inlateout("de") $de => _,
            out("a") $result, out("bc") _)
    };
}

routine! {
    /// `OUT (port), value`.
    port_out = "_port_out" (port: u8 => a, value: u8 => l)
}
routine! {
    /// `IN (port)`.
    port_in = "_port_in" (port: u8 => a)
}
routine! {
    /// Non fa nulla: gli script di openMSX si fermano qui per leggere l'ora e `what`.
    mark = "_mark" (what: u8 => a)
}
routine! {
    /// SCREEN 0 con il BIOS; al ritorno le interruzioni sono spente.
    text_screen = "_text_screen" ()
}
routine! {
    /// Scrive un carattere con il BIOS.
    text_put = "_text_put" (character: u8 => a)
}

#[cfg(not(feature = "core-check"))]
pub use game::*;

#[cfg(not(feature = "core-check"))]
mod game {
    use core::arch::asm;

    routine! {
        /// Spegne le interruzioni.
        irq_off = "_irq_off" ()
    }
    routine! {
        /// Le riaccende.
        irq_on = "_irq_on" ()
    }
    routine! {
        /// Accende le interruzioni e ne aspetta una.
        halt = "_halt" ()
    }
    routine! {
        /// Mette la nostra routine nell'aggancio `hook` del BIOS.
        serve_frames = "_serve_frames" (hook: u16 => hl)
    }
    routine! {
        /// I dati della ROM partono dal banco `bank` e vanno a `port`. Le interruzioni restano spente fino a
        /// [`rom_out`] o [`rom_read`].
        rom_source = "_rom_source" (bank: u8 => a, port: u8 => l)
    }
    routine! {
        /// Manda `length` byte alla porta, da `address` in pagina 2, multiplo di 256.
        rom_out = "_rom_out" (address: u16 => hl, length: u16 => de)
    }
    routine! {
        /// Copia 32 byte.
        rom_read = "_rom_read" (address: u16 => hl, to: *mut u8 => de)
    }
    routine! {
        /// 1 se il motore dei comandi è fermo.
        command_ready = "_command_ready" ()
    }
    routine! {
        /// Gli dà i 15 byte di R#32–R#46.
        command = "_command" (registers: *const u8 => hl)
    }
    routine! {
        /// Scrive nella tabella nascosta degli sprite.
        sprites_out = "_sprites_out" (attributes: *const u8 => hl, length: u16 => de)
    }
    routine! {
        /// Aggiunge alla lista degli sprite i pezzi che si vedono, con i dati di `cast.rs`.
        cast_put = "_cast_put" (pieces: *const crate::msx::cast::Piece => hl, count: u16 => de)
    }
    routine! {
        /// Una riga della tastiera: un bit a 0 per ogni tasto premuto.
        key_row = "_key_row" (row: u8 => a)
    }
    routine! {
        /// Dal bit 0: su, giù, sinistra, destra e i due pulsanti, a 0 se premuti.
        joystick = "_joystick" ()
    }
    routine! {
        /// Restituisce `held`: gli script di openMSX si fermano lì e danno al gioco tasti loro.
        pressed = "_pressed" (held: u8 => a)
    }
    routine! {
        /// Prepara il PSG.
        sound_start = "_sound_start" ()
    }
    routine! {
        /// Le note di un canale, dal prossimo quadro; senza note tace.
        sound_play = "_sound_play" (channel: u8 => a, notes: *const crate::sound::Note => de)
    }
    routine! {
        /// 1 se c'è l'MSX-MUSIC; se è una cartuccia la accende. Con il BIOS in pagina 0.
        fm_find = "_fm_find" ()
    }
    routine! {
        /// La musica del giorno, dal banco e dall'indirizzo della sua lista; con il banco 0 smette.
        tune_play = "_tune_play" (bank: u8 => a, list: u16 => de)
    }
}
