//! Gli sprite hardware: 16 punti di larghezza, tre colori più il trasparente.
//!
//! I dati di uno sprite, in memoria Chip, sono due parole di controllo (posizione e altezza), due
//! parole per riga (il bit basso e quello alto del colore di ogni punto) e due parole a zero, che
//! fermano lo sprite fino al quadro dopo.

/// Il punto dello schermo che per gli sprite è il bordo sinistro, e la riga che è la prima: quelli
/// della finestra PAL standard, `DIWSTRT` = `$2C81`.
const LEFT: i32 = 128;
const TOP: i32 = 0x2C;

/// Le parole di uno sprite alto `height` righe: controllo, dati e chiusura.
#[must_use]
pub const fn words(height: usize) -> usize {
    2 + 2 * height + 2
}

/// Le due parole di controllo di uno sprite con l'angolo in alto a sinistra nel punto `(x, y)` dello
/// schermo e alto `height` righe.
#[must_use]
pub fn control(x: i32, y: i32, height: i32) -> [u16; 2] {
    let start = (TOP + y).unsigned_abs();
    let stop = start + height.unsigned_abs();
    let left = (LEFT + x).unsigned_abs();
    let first = (start & 0xFF) << 8 | (left >> 1 & 0xFF);
    let second = (stop & 0xFF) << 8 | (start >> 8 & 1) << 2 | (stop >> 8 & 1) << 1 | (left & 1);
    [low_word(first), low_word(second)]
}

fn low_word(value: u32) -> u16 {
    u16::try_from(value & 0xFFFF).unwrap_or(0)
}

/// Scrive in `buffer` lo sprite del disegno `art`, girato a destra o a sinistra, con l'angolo in alto
/// a sinistra nel punto `(x, y)` dello schermo; fuori dallo schermo lo sprite si spegne.
pub fn draw(buffer: &mut [u16], art: &[&str], facing_right: bool, x: i32, y: i32) {
    let height = art.len();
    let rows = i32::try_from(height).unwrap_or(0);
    let visible =
        (-15..crate::SCREEN_WIDTH).contains(&x) && y >= 0 && y + rows <= crate::SCREEN_HEIGHT;
    let [first, second] = if visible { control(x, y, rows) } else { [0, 0] };
    buffer[0] = first;
    buffer[1] = second;
    for (row, line) in art.iter().enumerate() {
        let points = line.as_bytes();
        let (mut low, mut high) = (0u16, 0u16);
        for column in 0..16 {
            let source = if facing_right { column } else { 15 - column };
            let colour = crate::art::digit(points[source]);
            let bit = 0x8000 >> column;
            if colour & 1 == 1 {
                low |= bit;
            }
            if colour & 2 == 2 {
                high |= bit;
            }
        }
        buffer[2 + 2 * row] = low;
        buffer[3 + 2 * row] = high;
    }
    buffer[2 + 2 * height] = 0;
    buffer[3 + 2 * height] = 0;
}

/// Spegne lo sprite in `buffer`: controllo a zero, come se finisse prima di cominciare.
pub fn hide(buffer: &mut [u16]) {
    buffer[0] = 0;
    buffer[1] = 0;
}

#[cfg(test)]
mod tests;
