//! La schermata iniziale: il titolo, START e, per i grandi, la difficoltà.

use dinoshark_core::Difficulty;

use super::controls::{self, Presses};
use super::vdp::{self, Copy};
use super::{assets, cast, marks, note, play};
use crate::sound;

/// Ogni quanti quadri cambiano i colori vivi.
const PACE: u8 = 6;
/// Dove stanno il cartellino della difficoltà e l'icona del suono, e quanto sono grandi (`art/title.py`).
const LABEL: (u8, u8, u8) = (80, 0, 198);
const LABEL_SIZE: (u8, u8) = (96, 12);
const SOUND: (u8, u8, u8) = (220, 0, 4);
const SOUND_SIZE: (u8, u8) = (32, 14);

/// Mostra il titolo finché si preme START: la difficoltà scelta, a partire da `difficulty`.
pub fn open(mut difficulty: Difficulty) -> Difficulty {
    vdp::screen_off();
    assets::TITLE.load(0);
    assets::TITLE_PALETTE.load_palette(0);
    label(difficulty);
    icon();
    cast::clear();
    vdp::show(cast::finish(), (0, 0));
    vdp::wait_after(vdp::frames());
    vdp::screen_on(false);
    play::theme();
    note(marks::TITLE);

    let mut presses = Presses::new();
    let (mut step, mut left) = (0, PACE);
    loop {
        vdp::wait_after(vdp::frames());
        left -= 1;
        if left == 0 {
            left = PACE;
            step = (step + 1) & 15;
            assets::TITLE_STEPS.blocks(step, 63 * 3).load_palette(1);
        }
        let fresh = presses.new_in(controls::held());
        if fresh & controls::LEFT != 0 {
            difficulty = difficulty.previous();
            label(difficulty);
        }
        if fresh & controls::RIGHT != 0 {
            difficulty = difficulty.next();
            label(difficulty);
        }
        if fresh & controls::MUTE != 0 {
            play::toggle_sound();
            icon();
        }
        if fresh & controls::JUMP != 0 {
            play::hush();
            play::play(&sound::FANFARE);
            return difficulty;
        }
    }
}

/// Copia un pezzo che sta sotto l'immagine.
fn patch(from: (u8, u8, u8), to: (u8, u8, u8), size: (u8, u8)) {
    while !vdp::idle() {}
    vdp::copy(from, to, size, Copy::Whole);
}

fn label(difficulty: Difficulty) {
    let row = match difficulty {
        Difficulty::Easy => 212,
        Difficulty::Normal => 224,
        Difficulty::Hard => 236,
    };
    patch((0, 0, row), LABEL, LABEL_SIZE);
}

fn icon() {
    patch(
        (96, 0, if play::muted() { 226 } else { 212 }),
        SOUND,
        SOUND_SIZE,
    );
}
