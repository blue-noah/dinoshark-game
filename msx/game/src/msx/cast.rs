//! Gli sprite di un quadro: quelli di modo 3 sono larghi 16 punti, e un disegno ne usa più d'uno.

use core::ptr::{addr_of, addr_of_mut};

use super::call::cast_put;
use super::vdp::{END, Part};
use crate::view::{HIGH, WIDE};

/// Un pezzo di un disegno, come lo taglia `msx/artgen/src/sheet.rs`.
#[derive(Clone, Copy)]
#[repr(C)]
struct Piece {
    /// Dall'angolo in alto a sinistra del disegno.
    left: u8,
    top: u8,
    /// 40h se è alto 32 punti, 0 se è alto 16.
    size: u8,
    /// Il foglio, nei bit 4-6, e la casella nel foglio.
    sheet: u8,
    tile: u8,
}

/// Gli sprite del V9968.
const MOST: usize = 64;
/// L'attributo che gira uno sprite verso sinistra, e quelli che lo fanno trasparente a metà.
const MIRRORED: u8 = 1 << 4;
pub const GHOST: u8 = 2 << 6;

/// La lista da mandare al VDP, e i dati di `cast_put`.
static mut LIST: [u8; MOST * 8 + 2] = [0; MOST * 8 + 2];
#[unsafe(no_mangle)]
static mut CAST_AT: *mut u8 = core::ptr::null_mut();
#[unsafe(no_mangle)]
static mut CAST_LEFT: u8 = 0;
#[unsafe(no_mangle)]
static mut CAST_X: i16 = 0;
#[unsafe(no_mangle)]
static mut CAST_Y: i16 = 0;
#[unsafe(no_mangle)]
static mut CAST_TURN: u8 = 0;
#[unsafe(no_mangle)]
static mut CAST_LOOK: u8 = 0;
#[unsafe(no_mangle)]
static mut CAST_BANK: u8 = 0;
/// I quadri di questo posto: in cima a un banco, 4 byte per quadro, e poi i pezzi.
static mut FRAMES: Part = Part {
    bank: 0,
    address: 0,
    length: 0,
};

/// Da qui in poi i quadri sono `frames`.
pub fn open(frames: Part) {
    // SAFETY: un solo filo li usa.
    unsafe {
        CAST_BANK = frames.bank;
        FRAMES = frames;
    }
}

/// Ricomincia la lista.
pub fn clear() {
    // SAFETY: un solo filo usa la lista, e l'interruzione no.
    unsafe {
        CAST_AT = addr_of_mut!(LIST).cast();
        CAST_LEFT = MOST as u8;
    }
}

/// Aggiunge il quadro `frame`, largo `width` punti, con l'angolo in alto a sinistra in `(x, y)` dello schermo: il
/// primo aggiunto sta davanti. `look` sono il gruppo di colori e [`GHOST`]. Chi guarda a sinistra si gira.
#[inline(never)]
pub fn put(frame: u8, (x, y): (i16, i16), width: u8, right: bool, look: u8) {
    if x <= -i16::from(width) || x >= WIDE {
        return;
    }
    // SAFETY: come in `clear`; la routine scrive al più `CAST_LEFT` sprite.
    unsafe {
        CAST_X = x;
        // Lo sprite comincia dalla riga dopo la sua Y.
        CAST_Y = y - 1;
        CAST_TURN = if right { 255 } else { width - 16 };
        CAST_LOOK = if right { look } else { look | MIRRORED };
        cast_put(frame);
    }
}

/// Come [`put`], con il disegno ridotto di `halvings` metà: il modo 3 li scala da sé. Il disegno è largo e
/// alto 32 punti, e il centro resta dov'è.
pub fn shrunk(frame: u8, (x, y): (i16, i16), halvings: u8, look: u8) {
    let halvings = halvings & 3;
    let inset = 16 - (16 >> halvings);
    // SAFETY: lo scrive solo `open`.
    let frames = unsafe { addr_of!(FRAMES).read() };
    let mut bytes = [0; 32];
    frames.read(u16::from(frame) * 4, &mut bytes);
    let [low, high, count, ..] = bytes;
    frames.read(u16::from_le_bytes([low, high]) - frames.address, &mut bytes);
    for &[left, top, size, sheet, tile] in bytes.as_chunks().0.iter().take(usize::from(count)) {
        let piece = Piece {
            left,
            top,
            size,
            sheet,
            tile,
        };
        let (x, y) = (
            x + inset + i16::from(piece.left >> halvings),
            y + inset + i16::from(piece.top >> halvings),
        );
        if x < 0 || x >= WIDE || y < 1 || y >= HIGH {
            continue;
        }
        let height = (16 + (piece.size >> 2)) >> halvings;
        let sprite = [
            (y - 1) as u8,
            piece.size,
            height,
            look,
            x as u8,
            piece.sheet,
            16 >> halvings,
            piece.tile,
        ];
        // SAFETY: come in `clear`, e il posto c'è.
        unsafe {
            if CAST_LEFT > 0 {
                CAST_LEFT -= 1;
                CAST_AT.cast::<[u8; 8]>().write_unaligned(sprite);
                CAST_AT = CAST_AT.add(8);
            }
        }
    }
}

/// La lista chiusa, com'è per il VDP.
pub fn finish() -> &'static [u8] {
    // SAFETY: come in `clear`; dopo l'ultimo sprite c'è sempre posto per la chiusura.
    unsafe {
        CAST_AT.cast::<[u8; 2]>().write_unaligned(END);
        let length = CAST_AT as usize + 2 - addr_of_mut!(LIST) as usize;
        core::slice::from_raw_parts(addr_of_mut!(LIST).cast(), length)
    }
}
