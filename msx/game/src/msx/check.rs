//! La ROM di `make core-check`: la partita di riferimento del core, senza lo schermo del gioco.

use core::hint::black_box;

use dinoshark_core::Difficulty;

use super::reference::{TICKS, play_on};
use super::start::{self, Morning};
use super::{far, marks, note, write};

/// Il primo livello della spiaggia, com'è disegnato.
const LEVEL: &[u8; 657] = include_bytes!("../../../../assets/levels/spiaggia-1.txt");

/// L'impronta, che lo script di openMSX legge alla fine.
#[unsafe(no_mangle)]
pub static mut RESULT: u32 = 0;

/// Gioca, e mostra l'impronta.
pub fn run() {
    write(b"Core check: ");
    note(marks::GAME);
    let mark = |begins| note(if begins { marks::TICK } else { marks::TICKED });
    let mut day = None;
    // Sulla pila: nella ROM starebbe in pagina 2, dove durante la chiamata c'è il banco lontano.
    let text = black_box(*LEVEL);
    far(
        start::load,
        &mut Morning {
            text: &text,
            difficulty: Difficulty::Normal,
            day: &mut day,
        },
    );
    let value = day.map_or(0, |mut day| play_on(&mut day, TICKS, mark).fingerprint);
    for byte in value.to_be_bytes() {
        for digit in [byte >> 4, byte & 15] {
            write(&[if digit < 10 {
                b'0' + digit
            } else {
                b'A' - 10 + digit
            }]);
        }
    }
    // SAFETY: scritto una volta, letto solo da openMSX.
    unsafe { core::ptr::addr_of_mut!(RESULT).write_volatile(value) };
    note(marks::END);
}
