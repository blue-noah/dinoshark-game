//! I fogli degli sprite di modo 3: 256 punti di larghezza, 4 bit per punto.
//!
//! Un disegno è più largo di uno sprite, che ha sempre 16 punti: lo si taglia in strisce alte 32 o 16 punti,
//! saltando quelle vuote. Nel foglio le strisce da 32 stanno a coppie di righe, quelle da 16 nelle altre. I
//! disegni guardano a destra: a sinistra li gira il VDP.

/// Le strisce per riga, e le righe da 16 punti: due fogli da 32 KB.
const ACROSS: usize = 16;
const DOWN: usize = 32;
/// In fondo al secondo foglio ci sono una fila di caselle, alta quattro righe, e le due tabelle degli sprite.
const USABLE: usize = DOWN - 5;
pub const BYTES: usize = DOWN * 16 * 128;

/// Un pezzo di un disegno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// Dall'angolo in alto a sinistra del disegno.
    pub left: u8,
    pub top: u8,
    pub tall: bool,
    /// La riga e la colonna nel foglio.
    pub row: u8,
    pub column: u8,
}

/// Una striscia di disegno: righe di 16 colori.
type Strip = Vec<[u8; 16]>;

#[derive(Default)]
pub struct Sheet {
    tall: Vec<Strip>,
    short: Vec<Strip>,
}

/// Un pezzo che non ha ancora il suo posto.
#[derive(Debug, Clone, Copy)]
pub struct Cut {
    left: usize,
    top: usize,
    tall: bool,
    index: usize,
}

fn keep(strips: &mut Vec<Strip>, strip: Strip) -> usize {
    strips
        .iter()
        .position(|one| *one == strip)
        .unwrap_or_else(|| {
            strips.push(strip);
            strips.len() - 1
        })
}

impl Sheet {
    /// Taglia `drawing`, righe di colori da 0 a 15, e ne mette le strisce nel foglio.
    pub fn cut(&mut self, drawing: &[Vec<u8>]) -> Vec<Cut> {
        let width = drawing[0].len();
        let mut cuts = Vec::new();
        for left in (0..width).step_by(16) {
            let strip = |top: usize, height: usize| -> Strip {
                let point = |x: usize, y: usize| drawing.get(y).and_then(|row| row.get(x)).copied();
                let row = |y| core::array::from_fn(|x| point(left + x, y).unwrap_or(0));
                (top..top + height).map(row).collect()
            };
            let full = |y: &usize| {
                drawing[*y]
                    .iter()
                    .skip(left)
                    .take(16)
                    .any(|code| *code != 0)
            };
            let Some(mut top) = (0..drawing.len()).find(full) else {
                continue;
            };
            let last = (0..drawing.len()).rev().find(full).unwrap_or(top);
            while top <= last {
                let tall = last - top >= 16;
                let strips = if tall {
                    &mut self.tall
                } else {
                    &mut self.short
                };
                let index = keep(strips, strip(top, if tall { 32 } else { 16 }));
                cuts.push(Cut {
                    left,
                    top,
                    tall,
                    index,
                });
                top += if tall { 32 } else { 16 };
            }
        }
        cuts
    }

    /// Le righe di strisce occupate.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.tall.len().div_ceil(ACROSS) * 2 + self.short.len().div_ceil(ACROSS)
    }

    /// Il posto di `cut`, quando il foglio è finito.
    #[must_use]
    pub fn piece(&self, cut: Cut) -> Piece {
        let small = |value: usize| u8::try_from(value).unwrap_or(u8::MAX);
        let first = if cut.tall {
            0
        } else {
            self.tall.len().div_ceil(ACROSS) * 2
        };
        let lines = if cut.tall { 2 } else { 1 };
        Piece {
            left: small(cut.left),
            top: small(cut.top),
            tall: cut.tall,
            row: small(first + cut.index / ACROSS * lines),
            column: small(cut.index % ACROSS),
        }
    }

    /// I byte del foglio, con sotto la fila di caselle `below`.
    ///
    /// # Errors
    ///
    /// Se le strisce non ci stanno.
    pub fn bytes(&self, below: &[u8]) -> Result<Vec<u8>, String> {
        if self.rows() > USABLE {
            return Err(format!(
                "il foglio ha {} righe, e ne stanno {USABLE}",
                self.rows()
            ));
        }
        let mut out = vec![0; BYTES];
        let at = USABLE * 16 * 128;
        out[at..at + below.len()].copy_from_slice(below);
        let first = self.tall.len().div_ceil(ACROSS) * 2;
        let tall = self
            .tall
            .iter()
            .enumerate()
            .map(|(index, strip)| (index, 0, 2, strip));
        let short = self
            .short
            .iter()
            .enumerate()
            .map(|(index, strip)| (index, first, 1, strip));
        for (index, first, lines, strip) in tall.chain(short) {
            let top = (first + index / ACROSS * lines) * 16;
            for (y, row) in strip.iter().enumerate() {
                for (x, pair) in row.as_chunks::<2>().0.iter().enumerate() {
                    out[(top + y) * 128 + index % ACROSS * 8 + x] = pair[0] << 4 | pair[1];
                }
            }
        }
        Ok(out)
    }
}
