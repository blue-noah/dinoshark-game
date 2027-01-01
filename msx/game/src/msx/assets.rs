//! Dove sono i disegni nella ROM e nella VRAM, scritti da `make assets` (msx/artgen).

use super::cast::Piece;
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
