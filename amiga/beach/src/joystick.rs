//! Il joystick nella porta 2 e la tastiera.
//!
//! Le direzioni stanno in `JOY1DAT`: destra e sinistra sono i bit 1 e 9, giù e su il loro OR
//! esclusivo con i bit 0 e 8. Il fuoco è il bit 7 della porta A del CIA-A, basso quando è premuto.
//!
//! L'ultimo tasto della tastiera resta nel registro seriale del CIA-A, negato e ruotato di un bit:
//! lo legge il sistema, e si può rileggere. Guardandolo spesso si seguono le pressioni e i rilasci
//! delle frecce, della barra e di Esc, e la tastiera fa da joystick.

use dinoshark_core::{Horizontal, Intent};

/// Il bit del fuoco della porta 2 nella porta A del CIA-A.
const FIRE: u8 = 0x80;
/// I codici dei tasti premuti: rilasciati hanno anche il bit 7.
const RELEASED: u8 = 0x80;
const SPACE: u8 = 0x40;
const ESCAPE: u8 = 0x45;
const CURSOR_UP: u8 = 0x4C;
const CURSOR_DOWN: u8 = 0x4D;
const CURSOR_RIGHT: u8 = 0x4E;
const CURSOR_LEFT: u8 = 0x4F;

/// Che cosa tiene premuto il giocatore.
// Le quattro direzioni e il fuoco sono cinque interruttori indipendenti, come nel joystick.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stick {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fire: bool,
}

impl Stick {
    /// Il joystick dal valore di `JOY1DAT` e da quello della porta A del CIA-A.
    #[must_use]
    pub fn read(joy: u16, cia: u8) -> Self {
        let bit = |index: u32| joy >> index & 1 == 1;
        Self {
            left: bit(9),
            right: bit(1),
            up: bit(9) != bit(8),
            down: bit(1) != bit(0),
            fire: cia & FIRE == 0,
        }
    }

    /// Tutto ciò che è premuto nell'uno o nell'altro.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        Self {
            left: self.left || other.left,
            right: self.right || other.right,
            up: self.up || other.up,
            down: self.down || other.down,
            fire: self.fire || other.fire,
        }
    }

    /// Qualcuno lo sta toccando.
    #[must_use]
    pub fn touched(self) -> bool {
        self.left || self.right || self.up || self.down || self.fire
    }

    /// Che cosa vuole fare il dinoshark: si salta con il fuoco o tirando su.
    #[must_use]
    pub fn intent(self) -> Intent {
        let horizontal = match (self.left, self.right) {
            (true, false) => Horizontal::Left,
            (false, true) => Horizontal::Right,
            _ => Horizontal::Still,
        };
        Intent::new(horizontal, self.fire || self.up)
    }
}

/// Il codice dell'ultimo tasto dal registro seriale del CIA-A: negato e ruotato a destra di un bit.
#[must_use]
pub fn key_code(serial: u8) -> u8 {
    !serial.rotate_right(1)
}

/// La tastiera usata come joystick: le frecce, la barra per saltare, Esc per uscire.
///
/// Vede solo l'ultimo tasto, quindi va guardata spesso: due tasti cambiati tra un'occhiata e
/// l'altra contano come il solo secondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// L'ultimo codice visto, per accorgersi di quando cambia.
    last: u8,
    held: Stick,
    escape: bool,
}

impl Keyboard {
    /// Comincia da quello che c'è nel registro seriale: un tasto di prima non conta.
    #[must_use]
    pub fn new(serial: u8) -> Self {
        Self {
            last: key_code(serial),
            ..Self::default()
        }
    }

    /// Guarda il registro seriale del CIA-A e segue il tasto, se è cambiato.
    pub fn watch(&mut self, serial: u8) {
        let code = key_code(serial);
        if code == self.last {
            return;
        }
        self.last = code;
        let pressed = code & RELEASED == 0;
        match code & !RELEASED {
            CURSOR_LEFT => self.held.left = pressed,
            CURSOR_RIGHT => self.held.right = pressed,
            CURSOR_UP => self.held.up = pressed,
            CURSOR_DOWN => self.held.down = pressed,
            SPACE => self.held.fire = pressed,
            ESCAPE => self.escape = pressed,
            _ => {}
        }
    }

    /// Le frecce e la barra tenute premute, come un joystick.
    #[must_use]
    pub fn stick(self) -> Stick {
        self.held
    }

    /// Esc è premuto.
    #[must_use]
    pub fn escape(self) -> bool {
        self.escape
    }
}

/// La riga di comando chiede di giocare e basta, senza pilota automatico: contiene `gioca`.
#[must_use]
pub fn wants_play(arguments: &[u8]) -> bool {
    has_word(arguments, b"gioca")
}

/// La riga di comando chiede il gioco più facile, con le buche chiuse dai ponti: contiene `facile`.
#[must_use]
pub fn wants_easy(arguments: &[u8]) -> bool {
    has_word(arguments, b"facile")
}

fn has_word(arguments: &[u8], wanted: &[u8]) -> bool {
    arguments
        .split(u8::is_ascii_whitespace)
        .any(|word| word.eq_ignore_ascii_case(wanted))
}

#[cfg(test)]
mod tests;
