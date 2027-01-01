//! Gli sprite di un quadro: quelli di modo 3 sono larghi 16 punti, e un disegno ne usa più d'uno.

use core::ptr::addr_of_mut;

use super::call::cast_put;
use super::vdp::END;
use crate::view::{HIGH, WIDE};

/// Un pezzo di un disegno, come lo taglia `msx/artgen/src/sheet.rs`.
#[repr(C)]
pub struct Piece {
    /// Dall'angolo in alto a sinistra del disegno.
    pub left: u8,
    pub top: u8,
    /// 40h se è alto 32 punti, 0 se è alto 16.
    pub size: u8,
    /// Il foglio, nei bit 4-6, e la casella nel foglio.
    pub sheet: u8,
    pub tile: u8,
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

/// Ricomincia la lista.
pub fn clear() {
    // SAFETY: un solo filo usa la lista, e l'interruzione no.
    unsafe {
        CAST_AT = addr_of_mut!(LIST).cast();
        CAST_LEFT = MOST as u8;
    }
}

/// Aggiunge un disegno, largo `width` punti, con l'angolo in alto a sinistra in `(x, y)` dello schermo: il
/// primo aggiunto sta davanti. `look` sono il gruppo di colori e [`GHOST`]. Chi guarda a sinistra si gira.
#[inline(never)]
pub fn put(pieces: &[Piece], (x, y): (i16, i16), width: u8, right: bool, look: u8) {
    if x <= -i16::from(width) || x >= WIDE || pieces.is_empty() {
        return;
    }
    // SAFETY: come in `clear`; la routine scrive al più `CAST_LEFT` sprite.
    unsafe {
        CAST_X = x;
        // Lo sprite comincia dalla riga dopo la sua Y.
        CAST_Y = y - 1;
        CAST_TURN = if right { 255 } else { width - 16 };
        CAST_LOOK = if right { look } else { look | MIRRORED };
        cast_put(pieces.as_ptr(), pieces.len() as u16);
    }
}

/// Come [`put`], con il disegno ridotto di `halvings` metà: il modo 3 li scala da sé. Il disegno è largo e
/// alto 32 punti, e il centro resta dov'è.
pub fn shrunk(pieces: &[Piece], (x, y): (i16, i16), halvings: u8, look: u8) {
    let halvings = halvings & 3;
    let inset = 16 - (16 >> halvings);
    for piece in pieces {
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
