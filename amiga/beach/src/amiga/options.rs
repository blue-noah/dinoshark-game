//! La pagina delle impostazioni sull'hardware: che cosa si vede e si sceglie lo decide
//! [`crate::options`].

use super::paula::Paula;
use super::records::Records;
use super::{
    BELOW_SCREEN, CIA_A_SDR, DMA_NEEDED, DMA_SET, DMACON, Memory, beam_line, read_cia, read_stick,
    start_copper, wait_watching, write_custom,
};
use crate::joystick::Keyboard;
use crate::options::{self, Action, Facts, Page};

/// Apre la pagina al posto dello schermo di adesso, e resta finché non la si chiude; poi torna la lista
/// del copper `back`. Senza memoria non fa niente.
pub fn open(
    exec: u32,
    back: u32,
    mut paula: Option<&mut Paula>,
    records: &mut Records,
    facts: Facts,
) {
    let Some((mut planes, list)) = blank(exec) else {
        return;
    };
    let mut page = Page::default();
    let mut choices = records.choices;
    page.paint(planes.bytes(), choices, facts);
    swap_list(list.address);
    let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
    loop {
        wait_watching(&mut keyboard);
        if let Some(paula) = &mut paula {
            paula.step();
        }
        if keyboard.sound() {
            records.toggle_sound(paula.as_deref_mut());
        }
        let stick = read_stick().or(keyboard.stick());
        match page.step(stick, &mut choices, facts.machine) {
            Action::Nothing => {}
            Action::Moved(before) => {
                for entry in [before, page.selected()] {
                    page.paint_entry(planes.bytes(), entry, choices, facts);
                }
            }
            Action::Changed => page.paint_entries(planes.bytes(), choices, facts),
            Action::Close => break,
        }
        if keyboard.settings() || keyboard.escape() {
            break;
        }
    }
    records.choose(choices);
    // Da qui il copper non legge più la memoria che si restituisce.
    swap_list(back);
}

/// Chiede se uscire, al posto dello schermo di adesso, e aspetta la risposta (ADR 0092). Senza memoria per
/// chiederlo si esce.
pub fn confirm_quit(exec: u32, back: u32, mut paula: Option<&mut Paula>) -> bool {
    let Some((mut planes, list)) = blank(exec) else {
        return true;
    };
    options::paint_question(planes.bytes());
    swap_list(list.address);
    let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
    let quit = loop {
        wait_watching(&mut keyboard);
        if let Some(paula) = &mut paula {
            paula.step();
        }
        if let Some(quit) = keyboard.answer() {
            break quit;
        }
    };
    swap_list(back);
    quit
}

/// I bitplane vuoti di una pagina e la sua lista del copper; `None` se manca memoria.
fn blank(exec: u32) -> Option<(Memory, Memory)> {
    let planes = Memory::chip(exec, options::BYTES + options::BLANK_BYTES)?;
    let mut list = Memory::chip(exec, 2 * options::MOST_WORDS)?;
    let words = options::copper(planes.address);
    for (to, word) in list.words().iter_mut().zip(words) {
        *to = word;
    }
    Some((planes, list))
}

/// Passa alla lista `list` sotto lo schermo, così l'ultimo quadro di quella di prima resta intero.
fn swap_list(list: u32) {
    while beam_line() < BELOW_SCREEN {}
    start_copper(list);
    write_custom(DMACON, DMA_SET | DMA_NEEDED);
}
