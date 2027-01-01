//! La tastiera e il joystick nella porta 1. Quali tasti, lo dice [`dinoshark_controls`].

use dinoshark_controls::{Action, Platform, ways};

use super::call::{joystick, key_row, pressed};

pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
/// Il salto e, nel titolo, START.
pub const JUMP: u8 = 4;
/// Il suono, acceso o spento.
pub const MUTE: u8 = 8;
/// Torna al titolo.
pub const BACK: u8 = 16;

/// Le righe della matrice che si leggono, e che cosa fa ognuno dei loro otto tasti: niente, se zero.
const ROWS: [(u8, [u8; 8]); 6] = {
    let mut rows = [
        (2, [0; 8]),
        (3, [0; 8]),
        (4, [0; 8]),
        (5, [0; 8]),
        (7, [0; 8]),
        (8, [0; 8]),
    ];
    bind(&mut rows, Action::Walk, 0, LEFT);
    bind(&mut rows, Action::Walk, 1, RIGHT);
    bind(&mut rows, Action::Jump, 0, JUMP);
    bind(&mut rows, Action::Sound, 0, MUTE);
    bind(&mut rows, Action::ToTitle, 0, BACK);
    rows
};

/// Scrive in `rows` i tasti di `action` verso `place`. Un tasto in una riga che non si legge ferma il
/// compilatore.
const fn bind(rows: &mut [(u8, [u8; 8])], action: Action, place: usize, meaning: u8) {
    let ways = ways(Platform::Msx, action);
    let mut way = 0;
    while way < ways.len() {
        let (on, bit) = ways[way][place].msx().expect("un tasto dell'MSX");
        let mut row = 0;
        while rows[row].0 != on {
            row += 1;
        }
        rows[row].1[bit as usize] = meaning;
        way += 1;
    }
}

/// I contatti del joystick: su, giù, sinistra, destra e i due pulsanti.
const STICK: [u8; 8] = [JUMP, 0, LEFT, RIGHT, JUMP, JUMP, 0, 0];

/// Che cosa è premuto adesso.
pub fn held() -> u8 {
    // SAFETY: lettura del PSG.
    let mut held = meaning(unsafe { joystick() }, &STICK);
    for (row, keys) in &ROWS {
        // SAFETY: lettura della tastiera.
        held |= meaning(unsafe { key_row(*row) }, keys);
    }
    // SAFETY: una routine che ritorna soltanto.
    unsafe { pressed(held) }
}

/// Che cosa vogliono dire i contatti chiusi di `line`, che sono i bit a zero.
fn meaning(line: u8, keys: &[u8; 8]) -> u8 {
    let mut closed = !line;
    let mut held = 0;
    for key in keys {
        // Quasi sempre non si preme niente.
        if closed == 0 {
            break;
        }
        if closed & 1 != 0 {
            held |= key;
        }
        closed >>= 1;
    }
    held
}

/// I tasti appena premuti.
pub struct Presses(u8);

impl Presses {
    /// Quelli già premuti adesso non contano, finché non si lasciano.
    pub fn new() -> Self {
        Self(!0)
    }

    pub fn new_in(&mut self, held: u8) -> u8 {
        let fresh = held & !self.0;
        self.0 = held;
        fresh
    }
}
