//! Gli sprite hardware dell'AGA larghi 64 punti, con i bit `SPR32` e `SPAGEM` di `FMODE`: tre
//! colori più il trasparente (ADR 0040).
//!
//! L'hardware legge gli sprite a 64 bit. I dati di uno sprite, in memoria Chip e allineati a 8
//! byte, sono le due parole di controllo (posizione e altezza), ognuna seguita da tre parole vuote;
//! poi, per ogni riga, i 64 bit bassi del colore di ogni punto e i 64 alti; infine otto parole a
//! zero, che fermano lo sprite fino al quadro dopo.
//!
//! Due sprite della stessa coppia, il pari e il dispari, si possono agganciare: nello stesso posto,
//! il pari dà i due bit bassi del colore e il dispari i due alti, e i colori diventano 15.

use crate::view::FINE;

/// Il punto dello schermo che per gli sprite è il bordo sinistro, e la riga che è la prima: quelli
/// della finestra PAL standard, `DIWSTRT` = `$2C81`.
const LEFT: i32 = 128;
const TOP: i32 = 0x2C;
/// Quante righe sopra lo schermo può cominciare uno sprite: la parte di sopra non si vede.
pub const ABOVE: i32 = 16;

/// I punti di larghezza di uno sprite.
pub const WIDTH: usize = 64;
/// Le parole di una lettura dell'hardware: 64 bit.
const FETCH_WORDS: usize = WIDTH / 16;
/// Le parole di dati di una riga: i 64 bit bassi e i 64 alti.
pub const ROW_WORDS: usize = 2 * FETCH_WORDS;
/// Le parole di controllo e quelle di chiusura: due letture.
pub const CONTROL_WORDS: usize = 2 * FETCH_WORDS;

/// Le parole di uno sprite alto `height` righe: controllo, dati e chiusura.
#[must_use]
pub const fn words(height: usize) -> usize {
    CONTROL_WORDS + ROW_WORDS * height + CONTROL_WORDS
}

/// Le due parole di controllo di uno sprite con l'angolo in alto a sinistra nel punto `(x, y)` dello
/// schermo, `x` in quarti di punto, e alto `height` righe.
#[must_use]
pub fn control(x: i32, y: i32, height: i32) -> [u16; 2] {
    let start = (TOP + y).unsigned_abs();
    let stop = start + height.unsigned_abs();
    let fine = (FINE * LEFT + x).unsigned_abs();
    let left = fine >> 2;
    let first = (start & 0xFF) << 8 | (left >> 1 & 0xFF);
    let second = (stop & 0xFF) << 8 | (start >> 8 & 1) << 2 | (stop >> 8 & 1) << 1 | (left & 1);
    // I quarti di punto dell'AGA: `SH1` e `SH0`, i bit 4 e 3.
    let second = second | (fine & 3) << 3;
    [low_word(first), low_word(second)]
}

fn low_word(value: u32) -> u16 {
    u16::try_from(value & 0xFFFF).unwrap_or(0)
}

/// Il bit della seconda parola di controllo che aggancia uno sprite dispari al pari prima di lui.
const ATTACH: u16 = 0x0080;

/// Le parole di dati, otto per riga, del disegno `art` largo fino a 64 punti, girato a destra o
/// a sinistra: i bit del colore `shift` e `shift + 1`. Il pari di una coppia agganciata prende i
/// bit 0 e 1, il dispari i bit 2 e 3. Si può calcolare già al momento della compilazione.
#[must_use]
pub const fn data<const ROWS: usize>(
    art: &[&str; ROWS],
    facing_right: bool,
    shift: u32,
) -> [[u16; ROW_WORDS]; ROWS] {
    let mut words = [[0; ROW_WORDS]; ROWS];
    let mut row = 0;
    while row < ROWS {
        let points = art[row].as_bytes();
        let mut column = 0;
        while column < WIDTH && column < points.len() {
            let source = if facing_right {
                column
            } else {
                points.len() - 1 - column
            };
            let colour = crate::art::symbol(points[source]) >> shift;
            let bit = 0x8000 >> (column % 16);
            let half = column / 16;
            if colour & 1 == 1 {
                words[row][half] |= bit;
            }
            if colour & 2 == 2 {
                words[row][FETCH_WORDS + half] |= bit;
            }
            column += 1;
        }
        row += 1;
    }
    words
}

/// Scrive in `buffer` lo sprite fatto delle parole `data`, con l'angolo in alto a sinistra nel punto
/// `(x, y)` dello schermo, agganciato o no al pari prima di lui; fuori dallo schermo si spegne.
pub fn place(buffer: &mut [u16], data: &[u16], x: i32, y: i32, attach: bool) {
    buffer[CONTROL_WORDS..CONTROL_WORDS + data.len()].copy_from_slice(data);
    buffer[CONTROL_WORDS + data.len()..2 * CONTROL_WORDS + data.len()].fill(0);
    move_to(buffer, data.len() / ROW_WORDS, FINE * x, y, attach);
}

/// Le due parole di controllo di uno sprite alto `height` righe nel punto `(x, y)`, `x` in quarti di punto,
/// agganciato o no al pari prima di lui; a zero, cioè spento, se è fuori dallo schermo.
#[must_use]
pub fn controls(height: usize, (x, y): (i32, i32), attach: bool) -> [u16; 2] {
    let rows = i32::try_from(height).unwrap_or(0);
    let wide = i32::try_from(WIDTH).unwrap_or(0);
    let visible = (FINE * (1 - wide)..FINE * crate::SCREEN_WIDTH).contains(&x)
        && (-ABOVE..crate::SCREEN_HEIGHT).contains(&y);
    if !visible {
        return [0, 0];
    }
    // Sotto lo schermo non si legge più niente: lo sprite finisce lì.
    let [first, second] = control(x, y, rows.min(crate::SCREEN_HEIGHT - y));
    [first, second | if attach { ATTACH } else { 0 }]
}

/// Sposta lo sprite in `buffer`, alto `height` righe e con i dati già scritti, nel punto `(x, y)`,
/// `x` in quarti di punto: riscrive solo le parole di controllo.
pub fn move_to(buffer: &mut [u16], height: usize, x: i32, y: i32, attach: bool) {
    let [first, second] = controls(height, (x, y), attach);
    buffer[..CONTROL_WORDS].fill(0);
    buffer[0] = first;
    buffer[FETCH_WORDS] = second;
}

/// Scrive in `buffer` lo sprite del disegno `art`, a tre colori, girato a destra o a sinistra, con
/// l'angolo in alto a sinistra nel punto `(x, y)` dello schermo.
pub fn draw<const ROWS: usize>(
    buffer: &mut [u16],
    art: &[&str; ROWS],
    facing_right: bool,
    x: i32,
    y: i32,
) {
    place(
        buffer,
        data(art, facing_right, 0).as_flattened(),
        x,
        y,
        false,
    );
}

/// Spegne lo sprite in `buffer`: controllo a zero, come se finisse prima di cominciare.
pub fn hide(buffer: &mut [u16]) {
    buffer[..CONTROL_WORDS].fill(0);
}

#[cfg(test)]
mod tests;
