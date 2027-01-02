//! Le caselle dello schermo, da 32 × 32 punti di un byte, e le mappe del livello.
//!
//! Lo schermo del V9968 è uno solo: dietro la terra c'è lo sfondo, e si muovono insieme. Ogni casella
//! del livello è una casella dello sfondo con sopra, se c'è, una di terra, di ponte o d'acqua. Le caselle
//! uguali stanno una volta sola nella VRAM.

use dinoshark_amiga_artgen::Image;
use dinoshark_amiga_beach::TILE;
use dinoshark_amiga_beach::art::{OPEN_TOP, Stamp, open_sides, symbol, tile_stamp, water_stamp};
use dinoshark_core::{Level, Tile};

use crate::palette::{Picture, SCENERY, SKY_FIRST, STARS, STARS_FIRST, sky_step};
use crate::scenery::{Painter, earth, water_colour};

pub const SIDE: usize = TILE.unsigned_abs() as usize;
/// Le righe di caselle del livello: 256 punti, quanto una pagina della VRAM.
pub const ROWS: usize = 8;
/// Le caselle che stanno in una pagina, e quelle in tutto: l'ultima fila sta sotto gli sprite (ADR 0088).
pub const PAGE: usize = 64;
pub const MOST: usize = PAGE + 8;
/// Nessuna casella.
pub const NONE: u8 = 0xFF;

type Cell = Vec<u8>;

/// Le caselle diverse tra loro, nell'ordine in cui si incontrano.
#[derive(Default)]
pub struct Cells(Vec<Cell>);

impl Cells {
    /// # Errors
    ///
    /// Se le caselle non stanno in una pagina.
    fn place(&mut self, cell: Cell) -> Result<u8, String> {
        let index = self
            .0
            .iter()
            .position(|one| *one == cell)
            .unwrap_or_else(|| {
                self.0.push(cell);
                self.0.len() - 1
            });
        u8::try_from(index).map_err(|_| "troppe caselle".into())
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// La pagina della VRAM con le caselle, otto per riga, e la fila che va sotto gli sprite.
    ///
    /// # Errors
    ///
    /// Se sono più di [`MOST`].
    pub fn pages(&self) -> Result<[Vec<u8>; 2], String> {
        if self.len() > MOST {
            return Err(format!("{} caselle, e ne stanno {MOST}", self.len()));
        }
        let mut lines = vec![0; 256 * SIDE * MOST / 8];
        for (index, cell) in self.0.iter().enumerate() {
            let (left, top) = (index % 8 * SIDE, index / 8 * SIDE);
            for (row, points) in cell.as_chunks::<SIDE>().0.iter().enumerate() {
                let at = (top + row) * 256 + left;
                lines[at..at + SIDE].copy_from_slice(points);
            }
        }
        let below = lines.split_off(256 * SIDE * PAGE / 8);
        Ok([lines, below])
    }
}

/// Lo sfondo, largo [`COLUMNS`] caselle e poi ripetuto: il cielo, le stelle e i piani del disegno, dal più
/// lontano, ognuno con la sua foschia.
pub struct Backdrop {
    points: Vec<u8>,
    /// Ogni quante colonne si ripete dietro la terra, dove si intravede appena tra i ciuffi d'erba.
    hidden: usize,
}

/// Il motivo si ripete ogni 8 caselle, uno schermo: il doppio non starebbe in una pagina.
pub const COLUMNS: usize = 8;
/// La prima fila, dall'alto, che la terra copre quasi dappertutto.
const GROUND: usize = 6;
const WIDTH: usize = COLUMNS * SIDE;
const HEIGHT: usize = ROWS * SIDE;

impl Backdrop {
    /// # Errors
    ///
    /// Se i colori sono troppi.
    pub fn new(planes: [Image; 4], picture: &mut Picture) -> Result<Self, String> {
        let painter = Painter::new(planes, picture.cloth, WIDTH);
        let mut points = Vec::with_capacity(WIDTH * HEIGHT);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                points.push(Self::point(&painter, picture, x, y)?);
            }
        }
        // Il prato del bosco è tutto uguale, e le caselle sono contate.
        let hidden = if picture.cloth.sea {
            COLUMNS
        } else {
            COLUMNS / 2
        };
        Ok(Self { points, hidden })
    }

    fn point(painter: &Painter, picture: &mut Picture, x: usize, y: usize) -> Result<u8, String> {
        if let Some((colour, haze)) = painter.point(x, y) {
            return picture.place(colour, haze);
        }
        let step = sky_step(picture.cloth, x, y);
        // Le stelle stanno nelle prime tre righe di caselle, sempre negli stessi punti di ogni casella.
        let star = y < 3 * SIDE && is_star(x % SIDE, y) && step / 2 < STARS;
        Ok(if star {
            STARS_FIRST + step / 2
        } else {
            SKY_FIRST + step
        })
    }

    /// La casella `(column, row)`, dall'alto.
    fn cell(&self, column: usize, row: usize) -> Cell {
        let every = if row < GROUND { COLUMNS } else { self.hidden };
        (0..SIDE)
            .flat_map(|y| {
                let at = (row * SIDE + y) * WIDTH + column % every * SIDE;
                self.points[at..at + SIDE].iter().copied()
            })
            .collect()
    }
}

/// Se nel punto `(x, y)` di una colonna di caselle c'è una stella.
fn is_star(x: usize, y: usize) -> bool {
    [(5, 9), (22, 20), (13, 41), (28, 55), (3, 66), (18, 83)].contains(&(x, y))
}

/// I punti di `stamp`, con 0 dov'è trasparente. La terra, `depth` righe sotto l'erba, ha i suoi toni.
fn stamped(stamp: &Stamp, depth: Option<usize>, picture: &mut Picture) -> Result<Cell, String> {
    let mut out = Vec::with_capacity(SIDE * SIDE);
    for (y, row) in stamp.rows.iter().enumerate() {
        let mut codes: Vec<u8> = row.bytes().map(symbol).collect();
        if stamp.mirrored {
            codes.reverse();
        }
        for (x, code) in codes.into_iter().enumerate() {
            let soil = depth.and_then(|depth| earth(code, x, y, depth + y));
            out.push(match soil {
                Some(colour) => picture.place(colour, 0)?,
                None if code == 0 => 0,
                None => SCENERY << 4 | code,
            });
        }
    }
    Ok(out)
}

/// La casella d'acqua nella colonna `x`, `depth` caselle sotto quella in cima (ADR 0061 e 0070).
fn water(x: i32, depth: i32, picture: &mut Picture) -> Result<Cell, String> {
    // Sul fondo basta una delle due metà del motivo: le caselle sono contate.
    let stamp = water_stamp(if depth > 0 { 0 } else { x }, depth);
    let above = depth.unsigned_abs() as usize * SIDE;
    let mut out = Vec::new();
    for (y, codes) in stamp.rows.iter().enumerate() {
        for (x, code) in codes.bytes().map(symbol).enumerate() {
            out.push(match water_colour(code, x, above + y) {
                Some(colour) => picture.place(colour, 0)?,
                None if code == 0 => 0,
                None => SCENERY << 4 | code,
            });
        }
    }
    Ok(out)
}

/// La mappa di `level`: per ogni colonna, dall'alto, la casella dello sfondo e quella che ci va sopra,
/// oppure [`NONE`]. Dove quella sopra copre tutto, quella sotto non c'è.
///
/// # Errors
///
/// Se le caselle sono troppe.
pub fn map(
    level: &Level,
    backdrop: &Backdrop,
    picture: &mut Picture,
    cells: &mut Cells,
) -> Result<Vec<u8>, String> {
    let pits = level.pits();
    let mut out = Vec::new();
    for x in 0..level.width() {
        for row in 0..ROWS {
            let y = i32::try_from(ROWS - 1 - row).unwrap_or(0);
            // Sotto una casella con l'erba la terra continua a scurirsi da dove era arrivata.
            let depth = (level.tile(x, y) == Tile::Solid)
                .then(|| usize::from(open_sides(level, x, y) & OPEN_TOP == 0) * SIDE);
            let mut front = tile_stamp(level, x, y, picture.cloth.sea)
                .map(|stamp| stamped(&stamp, depth, picture))
                .transpose()?;
            let wet = pits
                .iter()
                .find(|pit| (pit.left..pit.right).contains(&x) && y <= pit.top);
            if let Some(pit) = wet {
                let mut water = water(x, pit.top - y, picture)?;
                // Il ponte passa sopra l'acqua.
                if level.tile(x, y) == Tile::Bridge {
                    for (under, over) in water.iter_mut().zip(front.iter().flatten()) {
                        *under = if *over == 0 { *under } else { *over };
                    }
                }
                front = Some(water);
            }
            let covered = front
                .as_ref()
                .is_some_and(|front| front.iter().all(|point| *point != 0));
            let column = usize::try_from(x).unwrap_or(0);
            out.push(if covered {
                NONE
            } else {
                cells.place(backdrop.cell(column, row))?
            });
            out.push(front.map_or(Ok(NONE), |front| cells.place(front))?);
        }
    }
    Ok(out)
}
