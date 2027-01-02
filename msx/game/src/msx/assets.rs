//! Dove sono i disegni nella ROM e nella VRAM, scritti da `make assets` (msx/artgen).

use dinoshark_core::{Difficulty, Food, Species};

use super::vdp::Part;

include!("../../../build/assets/assets.rs");

/// Le pagine della VRAM dove stanno i disegni degli sprite e le caselle.
pub const SHEET_PAGE: u8 = 2;
pub const CELLS_PAGE: u8 = 3;
/// I gruppi da 16 colori degli sprite (`msx/artgen/src/palette.rs`).
pub const DINOSHARK_SET: u8 = 9;
pub const SIGNS: u8 = 12;
pub const HEAVEN: u8 = 13;
pub const SCENERY: u8 = 14;
pub const CREATURES: u8 = 15;

/// Un posto delle giornate: i suoi livelli, i disegni e i colori.
pub struct World {
    levels: Part,
    pub frames: Part,
    pub sheet: Part,
    pub cells: Part,
    pub palettes: Part,
    /// Il posto di ogni specie tra quelle di qui.
    species: [u8; 5],
    /// Quanti cibi diversi ci sono.
    menu: u8,
    /// Il gruppo di colori di ogni quadro dei cibi.
    food_looks: &'static [u8],
}

impl World {
    /// Il testo del livello numero `level`, da 0, a questa difficoltà. Nella ROM stanno uno dopo l'altro, ognuno
    /// alle tre difficoltà.
    pub fn text(&self, level: u8) -> Part {
        self.levels.blocks(level * LEVEL_BLOCKS, TEXT)
    }

    /// La sua mappa.
    pub fn map(&self, level: u8) -> Part {
        self.levels.blocks(level * LEVEL_BLOCKS + MAP_BLOCKS, 0)
    }

    /// Il primo quadro di una specie.
    pub fn critter(&self, species: Species, demonic: bool) -> u8 {
        let kind = self.species.get(species.index()).copied().unwrap_or(0) * 2 + u8::from(demonic);
        CRITTERS + kind * CRITTER_FRAMES
    }

    /// Il primo quadro di un cibo del livello. Appena letto un livello li offre tutti, a turno: il loro numero è il
    /// posto nel livello, e il menu di qui si ripete.
    #[allow(clippy::cast_possible_truncation)]
    pub fn food(&self, food: Food) -> u8 {
        let mut place = food.index() as u8;
        while place >= self.menu {
            place -= self.menu;
        }
        FOODS + place * FOOD_FRAMES
    }

    /// Il gruppo di colori del quadro `frame` di un cibo.
    pub fn food_look(&self, frame: u8) -> u8 {
        let look = self.food_looks.get(usize::from(frame - FOODS));
        *look.unwrap_or(&SCENERY)
    }
}

/// Il posto della giornata dopo `days` giornate, e il suo livello a questa difficoltà: spiaggia e bosco a turno, e
/// ogni volta che ci si torna il livello dopo, come sull'Amiga (ADR 0096).
pub fn of_day(days: u8, difficulty: Difficulty) -> (&'static World, u8) {
    let (place, turn) = (days & 1, days >> 1);
    (&WORLDS[usize::from(place)], turn * 3 + difficulty as u8)
}
