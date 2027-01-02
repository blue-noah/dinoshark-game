//! Lo sfondo, la terra e l'acqua con più toni di quelli dell'Amiga (ADR 0077). I contorni e i particolari dei
//! disegni restano com'erano: le sfumature prendono il posto delle sole tinte piatte.

use std::collections::BTreeMap;

use dinoshark_amiga_artgen::Image;
use dinoshark_amiga_beach::art::Backcloth;
use dinoshark_amiga_beach::light::mix;

use crate::shade::{along, blend, tone};

/// I piani dello sfondo, dal più lontano, nell'ordine delle fasce dell'Amiga. Nel bosco sono le nuvole, le colline,
/// gli alberi e il prato.
const CLOUDS: usize = 0;
const ISLANDS: usize = 1;
const SEA: usize = 2;
const DUNES: usize = 3;

/// Una tinta è piatta se copre almeno questi punti.
const FLAT: usize = 500;

/// Le nuvole: piene di luce sul bordo in alto, e più fredde e scure verso il basso.
const CLOUD_TONES: usize = 6;
const CLOUD_LIGHT: u32 = 0xFF_FFFA;
const CLOUD_SHADE: u32 = 0xA4_B2D4;
/// A quanti punti dal bordo la nuvola è del tutto in ombra.
const CLOUD_DEPTH: usize = 64;

/// Le colline si perdono nella foschia verso il basso.
const ISLAND_TONES: usize = 2;

/// Il mare: dalla foschia dell'orizzonte al verde profondo, e più chiaro dove tocca la sabbia.
const SEA_TONES: usize = 12;
const SEA_LINES: [usize; 2] = [157, 200];
const SEA_STOPS: [(usize, u32); 4] = [
    (0, 0xA6_E0DA),
    (90, 0x6C_C6CC),
    (180, 0x48_A9BC),
    (256, 0x3A_93AE),
];
const SEA_HAZE: [u32; 2] = [96, 8];

/// Le dune: chiare sulla cresta, più calde sotto. Il prato è più fresco sotto.
const DUNE_TONES: usize = 5;
const DUNE_DEPTH: usize = 20;

/// Ciò che cambia da un posto all'altro.
struct Look {
    /// Il punto da cui comincia il motivo in ogni piano: lì la fine e l'inizio si somigliano e la giunta non si vede.
    /// Sulla spiaggia ci restano il faro e la nuvola grande, nel bosco il mulino, la casetta e il laghetto.
    starts: [usize; 4],
    /// Di quanto si gira il motivo delle colline: nel bosco il mulino non finisce sotto la nuvola.
    turn: usize,
    /// Di quante righe scendono le nuvole: nel bosco così occupano una fila di caselle in meno, e si vedono meglio.
    down: usize,
    /// Quanto le colline prendono del colore dell'orizzonte in cima e in fondo, e tra quali righe.
    haze: [u32; 2],
    lines: [usize; 2],
    /// La luce e l'ombra del piano più vicino.
    light: u32,
    shade: u32,
}

const BEACH: Look = Look {
    starts: [491; 4],
    turn: 0,
    down: 0,
    haze: [64, 112],
    lines: [112, 155],
    light: 0xFF_E9B4,
    shade: 0xD8_9A5C,
};
const FOREST: Look = Look {
    starts: [491, 128, 128, 504],
    turn: 110,
    down: 18,
    haze: [40, 88],
    lines: [85, 121],
    light: 0xE8_EC94,
    shade: 0x4E_8A58,
};

/// Lo sfondo che si ripete ogni `width` punti.
pub struct Painter {
    planes: [Image; 4],
    cloth: &'static Backcloth,
    look: Look,
    width: usize,
    /// Quanti punti copre ogni colore di ogni piano.
    areas: [BTreeMap<u32, usize>; 4],
    /// Il colore di base di ogni riga del mare: gli altri sono onde e riflessi, e restano.
    water: BTreeMap<usize, u32>,
}

impl Painter {
    #[must_use]
    pub fn new(planes: [Image; 4], cloth: &'static Backcloth, width: usize) -> Self {
        let mut painter = Self {
            planes,
            cloth,
            look: if cloth.sea { BEACH } else { FOREST },
            width,
            areas: [const { BTreeMap::new() }; 4],
            water: BTreeMap::new(),
        };
        for plane in 0..painter.planes.len() {
            for y in 0..painter.planes[plane].height {
                let mut row = BTreeMap::<u32, usize>::new();
                for colour in (0..width).filter_map(|x| painter.colour(plane, x, y)) {
                    *row.entry(colour).or_default() += 1;
                }
                for (colour, points) in &row {
                    *painter.areas[plane].entry(*colour).or_default() += points;
                }
                let most = row.into_iter().max_by_key(|(_, points)| *points);
                if let Some((colour, _)) = most.filter(|_| plane == SEA && cloth.sea) {
                    painter.water.insert(y, colour);
                }
            }
        }
        painter
    }

    /// Il colore del disegno `plane`, se lì c'è.
    fn colour(&self, plane: usize, x: usize, y: usize) -> Option<u32> {
        let y = if plane == CLOUDS {
            y.checked_sub(self.look.down)?
        } else {
            y
        };
        let x = if plane == ISLANDS {
            x + self.look.turn
        } else {
            x
        };
        let image = &self.planes[plane];
        let across = (self.look.starts[plane] + x % self.width) % image.width;
        let [red, green, blue, alpha] = image.pixels[y * image.width + across];
        (alpha >= 128).then(|| u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue))
    }

    /// Il colore del punto `(x, y)` e la sua foschia, o niente dove si vede il cielo.
    #[must_use]
    pub fn point(&self, x: usize, y: usize) -> Option<(u32, u32)> {
        let (plane, colour) = (0..self.planes.len())
            .rev()
            .find_map(|plane| Some((plane, self.colour(plane, x, y)?)))?;
        let haze = self.cloth.bands[plane].haze;
        if plane >= SEA && self.is_water(y, colour) {
            let [first, last] = SEA_LINES;
            let tone = tone(y.saturating_sub(first), last - first, SEA_TONES, (x, y));
            let part = tone * 256 / (SEA_TONES - 1);
            let [far, near] = SEA_HAZE;
            return Some((along(&SEA_STOPS, part), mix(far, near, as_part(part))));
        }
        // Le isole hanno i loro toni, anche piccoli: la foschia le vela tutte allo stesso modo.
        if plane != ISLANDS
            && self.areas[plane]
                .get(&colour)
                .is_none_or(|area| *area < FLAT)
        {
            return Some((colour, haze));
        }
        Some(match plane {
            CLOUDS => {
                let depth = self.depth(plane, x, y, CLOUD_DEPTH);
                let tone = tone(depth, CLOUD_DEPTH, CLOUD_TONES, (x, y));
                let light = mix(colour, CLOUD_LIGHT, 150);
                let shade = mix(colour, CLOUD_SHADE, 150);
                (blend(light, shade, tone, CLOUD_TONES), haze)
            }
            ISLANDS => {
                let [first, last] = self.look.lines;
                let tone = tone(y.saturating_sub(first), last - first, ISLAND_TONES, (x, y));
                let [top, bottom] = self.look.haze;
                (colour, blend(top, bottom, tone, ISLAND_TONES))
            }
            DUNES => {
                let depth = self.depth(plane, x, y, DUNE_DEPTH);
                let tone = tone(depth, DUNE_DEPTH, DUNE_TONES, (x, y));
                let light = mix(colour, self.look.light, 128);
                let shade = mix(colour, self.look.shade, 110);
                (blend(light, shade, tone, DUNE_TONES), haze)
            }
            _ => (colour, haze),
        })
    }

    /// Se `colour` è l'acqua della riga `y`, senza onde. Sotto l'ultima riga del mare continua quella.
    fn is_water(&self, y: usize, colour: u32) -> bool {
        let row = self.water.range(..=y).next_back();
        row.is_some_and(|(_, water)| *water == colour)
    }

    /// Quanto il punto è lontano dal bordo in alto della sua forma, fino a `most`: di lato conta meno, così la
    /// luce gira intorno alle curve.
    fn depth(&self, plane: usize, x: usize, y: usize, most: usize) -> usize {
        let inside = |x: usize, y: usize| {
            self.colour(plane, x, y).is_some_and(|colour| {
                plane != DUNES || !self.water.values().any(|one| *one == colour)
            })
        };
        let mut nearest = most;
        for across in 0..=most {
            for side in [x + across, x + self.width - across] {
                for up in 0..=y {
                    let far = (across * across + up * up).isqrt();
                    if far >= nearest {
                        break;
                    }
                    if !inside(side, y - up) {
                        nearest = far;
                        break;
                    }
                }
            }
        }
        nearest
    }
}

fn as_part(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(256)
}

/// La terra: il colore piatto sotto i sassi diventa una sfumatura che scende per due caselle, con chiazze più
/// chiare e più scure. I sassi si scuriscono con lei.
const EARTH: u8 = 2;
const EARTH_TONES: usize = 6;
const EARTH_STOPS: [(usize, u32); 4] = [
    (0, 0x80_4D52),
    (80, 0x69_3F50),
    (170, 0x50_3247),
    (256, 0x3A_273C),
];
const EARTH_DEPTH: usize = 64;
/// Le chiazze, su una griglia di 8 × 8 punti che si ripete a ogni casella: quante righe più su o più giù
/// prende il colore.
const PATCHES: [[usize; 4]; 4] = [[9, 2, 6, 0], [1, 7, 11, 4], [8, 3, 0, 10], [5, 12, 4, 2]];
const PATCH: usize = 8;

/// Il colore del punto `(x, y)` della terra, `depth` righe sotto l'erba, se il codice `code` del disegno è terra.
#[must_use]
pub fn earth(code: u8, x: usize, y: usize, depth: usize) -> Option<u32> {
    if code != EARTH {
        return None;
    }
    let tone = tone(depth + patch(x, y), EARTH_DEPTH + 12, EARTH_TONES, (x, y));
    Some(along(&EARTH_STOPS, tone * 256 / (EARTH_TONES - 1)))
}

/// Il valore delle chiazze in `(x, y)`, sfumato tra i punti della griglia.
fn patch(x: usize, y: usize) -> usize {
    let (column, row) = (x / PATCH, y / PATCH);
    let (right, down) = (x % PATCH, y % PATCH);
    let at = |column: usize, row: usize| PATCHES[row % 4][column % 4];
    let line = |row| at(column, row) * (PATCH - right) + at(column + 1, row) * right;
    (line(row) * (PATCH - down) + line(row + 1) * down) / (PATCH * PATCH)
}

/// I codici dell'acqua nel disegno: il blu, i raggi e i riflessi.
const BLUE: u8 = 14;
const RAY: u8 = 1;
const GLINTS: [u8; 3] = [6, 10, 11];
const WATER_TONES: usize = 10;
/// Quanto sono profonde le buche, e i colori e la luce dei raggi a ogni profondità, come sull'Amiga.
const WATER_DEPTH: usize = 63;
const SURFACE: usize = 7;
const DEEP: [(usize, u32); 5] = [
    (SURFACE, 0x7F_D4F2),
    (16, 0x4F_A6EC),
    (30, 0x3A_72D6),
    (46, 0x2A_449C),
    (WATER_DEPTH, 0x20_2458),
];
const SUN: u32 = 0xC8_F4FF;
const RAYS: [(usize, u32); 4] = [(SURFACE, 0), (18, 72), (34, 44), (58, 0)];
const SHINE: u32 = 0xFF_F8E4;

/// Il colore del punto d'acqua `code` nella colonna `x`, `depth` righe sotto la cima della buca.
#[must_use]
pub fn water_colour(code: u8, x: usize, depth: usize) -> Option<u32> {
    let tone = tone(
        depth.saturating_sub(SURFACE),
        WATER_DEPTH - SURFACE,
        WATER_TONES,
        (x, depth),
    );
    let depth = SURFACE + tone * (WATER_DEPTH - SURFACE) / (WATER_TONES - 1);
    let blue = along(&DEEP, depth);
    if code == BLUE {
        Some(blue)
    } else if code == RAY {
        Some(mix(blue, SUN, along(&RAYS, depth)))
    } else if let Some(glint) = GLINTS.iter().position(|one| *one == code) {
        // I riflessi più in basso sono più tenui.
        let bright = [200, 150, 110][glint];
        let depth = SURFACE + tone / 5 * 20;
        Some(mix(along(&DEEP, depth), SHINE, bright - as_part(depth)))
    } else {
        None
    }
}
