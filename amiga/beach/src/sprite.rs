//! Gli sprite hardware: 16 punti di larghezza, tre colori più il trasparente.
//!
//! I dati di uno sprite, in memoria Chip, sono due parole di controllo (posizione e altezza), due
//! parole per riga (il bit basso e quello alto del colore di ogni punto) e due parole a zero, che
//! fermano lo sprite fino al quadro dopo.
//!
//! Due sprite della stessa coppia, il pari e il dispari, si possono agganciare: nello stesso posto,
//! il pari dà i due bit bassi del colore e il dispari i due alti, e i colori diventano 15. Un
//! disegno più largo di 16 punti si fa con più pezzi affiancati.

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

/// Il bit della seconda parola di controllo che aggancia uno sprite dispari al pari prima di lui.
const ATTACH: u16 = 0x0080;

/// Le parole di dati, due per riga, del pezzo largo 16 punti del disegno `art` che comincia alla
/// colonna `from`, girato a destra o a sinistra: i bit del colore `shift` e `shift + 1`. Il pari di
/// una coppia agganciata prende i bit 0 e 1, il dispari i bit 2 e 3. Si può calcolare già al
/// momento della compilazione.
#[must_use]
pub const fn data<const ROWS: usize>(
    art: &[&str; ROWS],
    facing_right: bool,
    from: usize,
    shift: u32,
) -> [[u16; 2]; ROWS] {
    let mut words = [[0; 2]; ROWS];
    let mut row = 0;
    while row < ROWS {
        let points = art[row].as_bytes();
        let mut column = 0;
        while column < 16 {
            let at = from + column;
            let inside = at < points.len();
            let source = if facing_right || !inside {
                at
            } else {
                points.len() - 1 - at
            };
            let colour = if inside {
                crate::art::symbol(points[source]) >> shift
            } else {
                0
            };
            let bit = 0x8000 >> column;
            if colour & 1 == 1 {
                words[row][0] |= bit;
            }
            if colour & 2 == 2 {
                words[row][1] |= bit;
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
    let height = data.len() / 2;
    let rows = i32::try_from(height).unwrap_or(0);
    let visible =
        (-15..crate::SCREEN_WIDTH).contains(&x) && y >= 0 && y + rows <= crate::SCREEN_HEIGHT;
    let [first, second] = if visible { control(x, y, rows) } else { [0, 0] };
    buffer[0] = first;
    buffer[1] = second | if attach && visible { ATTACH } else { 0 };
    buffer[2..2 + data.len()].copy_from_slice(data);
    buffer[2 + data.len()] = 0;
    buffer[3 + data.len()] = 0;
}

/// Scrive in `buffer` lo sprite del disegno `art`, largo 16 punti e a tre colori, girato a destra o
/// a sinistra, con l'angolo in alto a sinistra nel punto `(x, y)` dello schermo.
pub fn draw<const ROWS: usize>(
    buffer: &mut [u16],
    art: &[&str; ROWS],
    facing_right: bool,
    x: i32,
    y: i32,
) {
    place(
        buffer,
        data(art, facing_right, 0, 0).as_flattened(),
        x,
        y,
        false,
    );
}

/// Spegne lo sprite in `buffer`: controllo a zero, come se finisse prima di cominciare.
pub fn hide(buffer: &mut [u16]) {
    buffer[0] = 0;
    buffer[1] = 0;
}

#[cfg(test)]
mod tests;
