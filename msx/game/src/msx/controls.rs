//! La tastiera e il joystick nella porta 1.

use super::call::{joystick, key_row, pressed};

pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
/// Il salto e, nel titolo, START.
pub const JUMP: u8 = 4;
/// Il suono, acceso o spento: il tasto M.
pub const MUTE: u8 = 8;
/// Torna al titolo: ESC.
pub const BACK: u8 = 16;

/// Che cosa è premuto adesso.
pub fn held() -> u8 {
    // SAFETY: letture della tastiera e del PSG.
    let (arrows, letters, others, stick) =
        unsafe { (!key_row(8), !key_row(4), !key_row(7), !joystick()) };
    let mut held = 0;
    for (line, bit, action) in [
        (arrows, 0x10, LEFT),
        (arrows, 0x80, RIGHT),
        (arrows, 0x21, JUMP), // spazio e freccia in su
        (letters, 0x04, MUTE),
        (others, 0x04, BACK),
        (others, 0x80, JUMP), // invio
        (stick, 0x04, LEFT),
        (stick, 0x08, RIGHT),
        (stick, 0x31, JUMP), // su e i due pulsanti
    ] {
        if line & bit != 0 {
            held |= action;
        }
    }
    // SAFETY: una routine che ritorna soltanto.
    unsafe { pressed(held) }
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
