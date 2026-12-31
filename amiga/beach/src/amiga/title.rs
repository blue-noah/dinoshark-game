//! La schermata iniziale sull'hardware: la memoria Chip, gli sprite e il giro dei quadri. Che cosa si
//! vede lo decide [`crate::title`].

use dinoshark_amiga_rt::{frames, print};
use dinoshark_core::{Difficulty, Species};

use super::{
    BELOW_SCREEN, CIA_A_SDR, COPINIT, Chip, DMA_NEEDED, DMA_SET, DMACON, DMACONR, FIELD_LINES,
    FORBID, PERMIT, Sprites, beam_line, call, on_reference_machine, read_cia, read_custom,
    read_stick, start_copper, wait_watching, write_custom,
};
use crate::art::title::BOAT;
use crate::art::{CRITTER_ROWS, critter_frame};
use crate::bank::{self, Bank};
use crate::cast::Kind;
use crate::gallery::ROWS;
use crate::joystick::Keyboard;
use crate::sprite;
use crate::title::{self, Shades, Step, TWINKLE_ROWS, TWINKLES, Title};

/// Come si esce dalla schermata.
pub enum Exit {
    Play(Difficulty),
    Quit,
}

/// La barca e le scintille, in Chip dopo i quadri della serie: la barca nei due versi, poi le
/// scintille, ognuna una coppia agganciata.
const BOAT_WORDS: usize = 2 * sprite::words(BOAT.len());
const TWINKLE_WORDS: usize = 2 * sprite::words(TWINKLE_ROWS);

/// Mostra la schermata finché non si comincia o si esce. Con `watch` nessuno la tocca: dopo quei
/// quadri si esce, per misurarla.
pub fn show(exec: u32, graphics: u32, watch: Option<u32>) -> Exit {
    let preparing = frames();
    // Senza memoria per la schermata si gioca lo stesso, facile.
    let otherwise = Exit::Play(Difficulty::default());
    let Some(mut planes) = Chip::new(exec, title::BYTES) else {
        return otherwise;
    };
    planes
        .bytes()
        .copy_from_slice(&title::PICTURE[..title::BYTES]);
    let bank = Bank::new([Species::Crab]);
    let extra = bank.words();
    let words = extra + 2 * BOAT_WORDS + TWINKLES.len() * TWINKLE_WORDS;
    let Some(mut chip) = Chip::new(exec, 2 * words) else {
        return otherwise;
    };
    bank.fill(chip.words());
    let twinkles = extra + 2 * BOAT_WORDS;
    for (index, right) in [true, false].into_iter().enumerate() {
        put(chip.words(), extra + index * BOAT_WORDS, &BOAT, right);
    }
    for (index, art) in TWINKLES.iter().enumerate() {
        put(chip.words(), twinkles + index * TWINKLE_WORDS, art, true);
    }
    let mut sprites = Sprites {
        bank,
        chip,
        shown: [bank::BLANK; 8],
    };
    let (list, layout) = title::build(planes.address);
    let Some(mut copper) = Chip::new(exec, 2 * list.len()) else {
        return otherwise;
    };
    copper.words().copy_from_slice(&list);
    drop(list);
    let shades = Shades::default();
    let mut title = Title::default();
    let fast = on_reference_machine(exec);
    let draw = |title: &Title, sprites: &mut Sprites, copper: &mut Chip| {
        let (pose, right, place) = title.dinoshark();
        sprites.show(0, bank::dinoshark(pose, right), ROWS, place);
        let (right, place) = title.crab();
        let kind = Kind {
            species: Species::Crab,
            demonic: false,
        };
        let frame = critter_frame(Species::Crab, place.0, right, title.frame);
        let at = sprites.bank.critter(kind, frame, right);
        sprites.show(2, at, CRITTER_ROWS, place);
        let (right, place) = title.boat();
        let at = extra + usize::from(!right) * BOAT_WORDS;
        sprites.show(4, at, BOAT.len(), place);
        match title.twinkle() {
            Some((art, place)) => {
                sprites.show(6, twinkles + art * TWINKLE_WORDS, TWINKLE_ROWS, place);
            }
            None => sprites.hide(6),
        }
        layout.point_sprites(copper.words(), sprites.pointers());
        if title.frame == 0 {
            layout.light(copper.words(), &shades, 0);
        } else {
            layout.live(copper.words(), &shades, title.frame, fast);
        }
    };
    draw(&title, &mut sprites, &mut copper);

    // SAFETY: Forbid di exec.library, in coppia con il Permit più sotto.
    unsafe { call(exec, FORBID, 0, 0, 0, 0) };
    let old_dma = read_custom(DMACONR);
    start_copper(copper.address);
    write_custom(DMACON, DMA_SET | DMA_NEEDED);
    let started = frames();
    let prepared = started.wrapping_sub(preparing) & 0x00FF_FFFF;
    let mut keyboard = Keyboard::new(read_cia(CIA_A_SDR));
    let mut busiest = 0;
    let exit = loop {
        wait_watching(&mut keyboard);
        let step = title.step(read_stick().or(keyboard.stick()));
        draw(&title, &mut sprites, &mut copper);
        if step == Step::Relabel {
            title::write_label(planes.bytes(), title.difficulty);
        }
        busiest = busiest.max((beam_line() + FIELD_LINES - BELOW_SCREEN) % FIELD_LINES);
        if step == Step::Begin {
            break Exit::Play(title.difficulty);
        }
        if keyboard.escape() || watch.is_some_and(|frames| title.frame >= frames) {
            break Exit::Quit;
        }
    };
    let elapsed = frames().wrapping_sub(started) & 0x00FF_FFFF;

    // La lista del sistema, che non mostra niente, prima di restituire la memoria della nostra.
    // SAFETY: un campo pubblico della base di graphics.library, e Permit di exec.library.
    let copinit = unsafe { core::ptr::read_volatile((graphics + COPINIT) as *const u32) };
    if copinit != 0 {
        start_copper(copinit);
    }
    write_custom(DMACON, DMA_NEEDED & !old_dma);
    unsafe { call(exec, PERMIT, 0, 0, 0, 0) };
    print(
        b"schermata: pronta in %ld quadri, riga piu' tarda %ld\n\0",
        prepared,
        busiest,
    );
    print(
        b"schermata: %ld quadri mostrati, %ld persi\n\0",
        title.frame,
        elapsed.saturating_sub(title.frame),
    );
    exit
}

/// Scrive in `words`, dalla parola `at`, la coppia agganciata del disegno `art`.
fn put<const LINES: usize>(
    words: &mut [u16],
    at: usize,
    art: &'static [&'static str; LINES],
    right: bool,
) {
    let length = sprite::words(LINES);
    for piece in 0..2 {
        let start = at + piece * length;
        let shift = if piece == 1 { 2 } else { 0 };
        let data = sprite::data(art, right, shift);
        sprite::place(
            &mut words[start..start + length],
            data.as_flattened(),
            0,
            -1,
            false,
        );
    }
}
