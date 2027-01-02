//! Il joystick nella porta 2 e la tastiera.
//!
//! Le direzioni stanno in `JOY1DAT`: destra e sinistra sono i bit 1 e 9, giù e su il loro OR
//! esclusivo con i bit 0 e 8. Il fuoco è il bit 7 della porta A del CIA-A, basso quando è premuto.
//!
//! L'ultimo tasto della tastiera resta nel registro seriale del CIA-A, negato e ruotato di un bit:
//! lo legge il sistema, e si può rileggere. Guardandolo spesso si seguono le pressioni e i rilasci
//! dei tasti, e la tastiera fa da joystick. Quali tasti, lo dice [`dinoshark_controls`].

use dinoshark_controls::{Action, Platform, ways};
use dinoshark_core::{Difficulty, Horizontal, Intent};

/// Il bit del fuoco della porta 2 nella porta A del CIA-A.
const BUTTON: u8 = 0x80;
/// I codici dei tasti premuti: rilasciati hanno anche il bit 7.
const RELEASED: u8 = 0x80;

/// I codici di `action` verso `place`, un bit per codice; da [`dinoshark_controls`], mentre si compila.
const fn codes(action: Action, place: usize) -> u128 {
    let ways = ways(Platform::Amiga, action);
    let mut codes = 0;
    let mut way = 0;
    while way < ways.len() {
        codes |= match ways[way][place].amiga() {
            Some(code) => 1 << code,
            None => 0,
        };
        way += 1;
    }
    codes
}

const LEFT: u128 = codes(Action::Walk, 0);
const RIGHT: u128 = codes(Action::Walk, 1);
const UP: u128 = codes(Action::ChooseRow, 0);
const DOWN: u128 = codes(Action::ChooseRow, 1);
/// La freccia su salta anche lei, ma nelle impostazioni sceglie: conta come la leva in su.
const FIRE: u128 = codes(Action::Jump, 0) & !UP;
const ESCAPE: u128 = codes(Action::ToTitle, 0);
const SOUND: u128 = codes(Action::Sound, 0);
const SETTINGS: u128 = codes(Action::OpenSettings, 0);
const QUIT: u128 = codes(Action::Quit, 0);
const YES: u128 = codes(Action::Yes, 0);
const NO: u128 = codes(Action::No, 0);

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
            fire: cia & BUTTON == 0,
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

/// La tastiera usata come joystick: le frecce, la barra per saltare, Esc per tornare indietro.
///
/// Vede solo l'ultimo tasto, quindi va guardata spesso: due tasti cambiati tra un'occhiata e
/// l'altra contano come il solo secondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// L'ultimo codice visto, per accorgersi di quando cambia.
    last: u8,
    /// I tasti giù, e quelli premuti che nessuno ha ancora chiesto: un bit per codice.
    down: u128,
    fresh: u128,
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
        let key = 1 << (code & !RELEASED);
        if code & RELEASED == 0 {
            self.down |= key;
            self.fresh |= key;
        } else {
            self.down &= !key;
        }
    }

    /// I tasti per muoversi e saltare tenuti premuti, come un joystick.
    #[must_use]
    pub fn stick(self) -> Stick {
        let held = |keys: u128| self.down & keys != 0;
        Stick {
            left: held(LEFT),
            right: held(RIGHT),
            up: held(UP),
            down: held(DOWN),
            fire: held(FIRE),
        }
    }

    /// Uno di `keys` è stato premuto dall'ultima volta che si è chiesto.
    fn asked(&mut self, keys: u128) -> bool {
        let asked = self.fresh & keys != 0;
        self.fresh &= !keys;
        asked
    }

    /// Si è chiesto di spegnere o riaccendere il suono.
    pub fn sound(&mut self) -> bool {
        self.asked(SOUND)
    }

    /// Si sono chieste le impostazioni.
    pub fn settings(&mut self) -> bool {
        self.asked(SETTINGS)
    }

    /// Si è chiesto di uscire.
    pub fn quit(&mut self) -> bool {
        self.asked(QUIT)
    }

    /// Che cosa si è risposto alla domanda, se si è risposto.
    pub fn answer(&mut self) -> Option<bool> {
        if self.asked(NO) {
            Some(false)
        } else {
            self.asked(YES).then_some(true)
        }
    }

    /// Esc è premuto.
    #[must_use]
    pub fn escape(self) -> bool {
        self.down & ESCAPE != 0
    }
}

/// Come comincia il programma, secondo la riga di comando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    /// Senza parole: la schermata iniziale, poi si gioca.
    Title,
    /// `gioca`: si gioca subito, senza schermata né pilota automatico.
    Play(Difficulty),
    /// `prova`: una giornata del pilota automatico, per le misure, o quante ne dice il numero che segue.
    Pilot(Difficulty, u32),
    /// `schermata`: la schermata iniziale da sola per un po', per le misure.
    Watch,
}

impl Launch {
    /// La difficoltà da cui si parte.
    #[must_use]
    pub fn difficulty(self) -> Difficulty {
        match self {
            Self::Title | Self::Watch => Difficulty::default(),
            Self::Play(difficulty) | Self::Pilot(difficulty, _) => difficulty,
        }
    }

    /// La difficoltà è `facile` o `difficile`; senza, si gioca com'è disegnato il livello.
    #[must_use]
    pub fn read(arguments: &[u8]) -> Self {
        let difficulty = if has_word(arguments, b"facile") {
            Difficulty::Easy
        } else if has_word(arguments, b"difficile") {
            Difficulty::Hard
        } else {
            Difficulty::Normal
        };
        if has_word(arguments, b"gioca") {
            Self::Play(difficulty)
        } else if has_word(arguments, b"prova") {
            Self::Pilot(difficulty, number(arguments).unwrap_or(1))
        } else if has_word(arguments, b"schermata") {
            Self::Watch
        } else {
            Self::Title
        }
    }
}

/// Il primo numero tra le parole.
fn number(arguments: &[u8]) -> Option<u32> {
    arguments
        .split(u8::is_ascii_whitespace)
        .find_map(|word| core::str::from_utf8(word).ok()?.parse().ok())
}

fn has_word(arguments: &[u8], wanted: &[u8]) -> bool {
    arguments
        .split(u8::is_ascii_whitespace)
        .any(|word| word.eq_ignore_ascii_case(wanted))
}

#[cfg(test)]
mod tests;
