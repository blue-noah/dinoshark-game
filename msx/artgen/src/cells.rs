//! Le caselle dello schermo, da 32 × 32 punti di un byte, e le mappe del livello.
//!
//! Lo schermo del V9968 è uno solo: dietro la terra c'è lo sfondo, e si muovono insieme. Ogni casella
//! del livello è una casella dello sfondo con sopra, se c'è, una di terra, di ponte o d'acqua. Le caselle
//! uguali stanno una volta sola nella VRAM.

use dinoshark_amiga_artgen::Image;
use dinoshark_amiga_beach::TILE;
use dinoshark_amiga_beach::art::{Stamp, symbol, tile_stamp, water_stamp};
use dinoshark_core::{Level, Tile};

use crate::palette::{Picture, SCENERY, SKY_FIRST, STARS, STARS_FIRST, sky_step};

pub const SIDE: usize = TILE.unsigned_abs() as usize;
/// Le righe di caselle del livello: 256 punti, quanto una pagina della VRAM.
pub const ROWS: usize = 8;
/// Le caselle che stanno in una pagina.
pub const MOST: usize = 64;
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

    /// La pagina della VRAM con le caselle, otto per riga.
    ///
    /// # Errors
    ///
    /// Se sono più di [`MOST`].
    pub fn page(&self) -> Result<Vec<u8>, String> {
        if self.len() > MOST {
            return Err(format!(
                "{} caselle, e nella pagina ne stanno {MOST}",
                self.len()
            ));
        }
        let mut page = vec![0; 256 * 256];
        for (index, cell) in self.0.iter().enumerate() {
            let (left, top) = (index % 8 * SIDE, index / 8 * SIDE);
            for (row, points) in cell.as_chunks::<SIDE>().0.iter().enumerate() {
                let at = (top + row) * 256 + left;
                page[at..at + SIDE].copy_from_slice(points);
            }
        }
        Ok(page)
    }
}

/// Lo sfondo, largo [`COLUMNS`] caselle e poi ripetuto: il cielo, le stelle e i piani del disegno, dal più
/// lontano, ognuno con la sua foschia.
pub struct Backdrop {
    points: Vec<u8>,
}

/// Un piano dello sfondo: il disegno e quanto prende il colore dell'orizzonte, in 256esimi.
pub struct Plane {
    pub image: Image,
    pub haze: u32,
}

/// Il motivo si ripete ogni 8 caselle, uno schermo: il doppio non starebbe in una pagina. Comincia dal
/// punto [`START`] del disegno, dove la fine e l'inizio si somigliano e la giunta non si vede, e ci restano
/// il faro e la nuvola grande.
pub const COLUMNS: usize = 8;
const START: usize = 491;
const WIDTH: usize = COLUMNS * SIDE;
const HEIGHT: usize = ROWS * SIDE;

impl Backdrop {
    /// # Errors
    ///
    /// Se i colori sono troppi.
    pub fn new(planes: &[Plane], picture: &mut Picture) -> Result<Self, String> {
        let mut points = Vec::with_capacity(WIDTH * HEIGHT);
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                points.push(Self::point(planes, picture, x, y)?);
            }
        }
        Ok(Self { points })
    }

    fn point(planes: &[Plane], picture: &mut Picture, x: usize, y: usize) -> Result<u8, String> {
        for plane in planes.iter().rev() {
            let across = (START + x) % plane.image.width;
            let [red, green, blue, alpha] = plane.image.pixels[y * plane.image.width + across];
            if alpha >= 128 {
                let colour = u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue);
                return picture.place(colour, plane.haze);
            }
        }
        let step = sky_step(y);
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
        (0..SIDE)
            .flat_map(|y| {
                let at = (row * SIDE + y) * WIDTH + column % COLUMNS * SIDE;
                self.points[at..at + SIDE].iter().copied()
            })
            .collect()
    }
}

/// Se nel punto `(x, y)` di una colonna di caselle c'è una stella.
fn is_star(x: usize, y: usize) -> bool {
    [(5, 9), (22, 20), (13, 41), (28, 55), (3, 66), (18, 83)].contains(&(x, y))
}

/// I punti di `stamp`, con 0 dov'è trasparente.
fn stamped(stamp: &Stamp) -> Cell {
    stamp
        .rows
        .iter()
        .flat_map(|row| {
            let codes = row
                .bytes()
                .map(symbol)
                .map(|code| if code == 0 { 0 } else { SCENERY << 4 | code });
            let mut codes: Vec<u8> = codes.collect();
            if stamp.mirrored {
                codes.reverse();
            }
            codes
        })
        .collect()
}

/// L'acqua delle buche (ADR 0061): sull'Amiga i suoi colori li cambia il copper riga per riga, qui il blu si
/// fa più scuro ogni mezza casella.
const WATER: [u32; 4] = [0x4F_B8E0, 0x3A_98D2, 0x2C_7ABC, 0x24_62A6];
/// I raggi di luce, di quanto sono più chiari, e i riflessi con il loro codice nel disegno.
const RAYS: u32 = 0x12_1410;
const GLINTS: [(u8, u32); 3] = [(0x6, 0x7F_D4F2), (0xA, 0xA8_E8F8), (0xB, 0xD8_F8FF)];

/// La casella d'acqua nella colonna `x`, `depth` caselle sotto quella in cima.
fn water(x: i32, depth: i32, picture: &mut Picture) -> Result<Cell, String> {
    // Sul fondo basta una delle due metà del motivo: le caselle sono contate.
    let stamp = water_stamp(if depth > 0 { 0 } else { x }, depth);
    let mut out = Vec::new();
    for (row, codes) in stamp.rows.iter().enumerate() {
        let below = depth.unsigned_abs() as usize * 2 + row / (SIDE / 2);
        let blue = WATER[below.min(WATER.len() - 1)];
        for code in codes.bytes().map(symbol) {
            let glint = GLINTS.iter().find(|(one, _)| *one == code);
            out.push(match code {
                0 => 0,
                0xE => picture.place(blue, 0)?,
                1 => picture.place(blue + RAYS, 0)?,
                _ => match glint {
                    Some((_, colour)) => picture.place(*colour, 0)?,
                    None => SCENERY << 4 | code,
                },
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
            let mut front = tile_stamp(level, x, y).map(|stamp| stamped(&stamp));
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
