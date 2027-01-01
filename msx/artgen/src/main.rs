//! Scrive i banchi dei dati della ROM e `assets.rs`, che dice dove sono.
//!
//! Uso: `dinoshark_msx_artgen <cartella da scrivere>`. Serve `magick` (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{Image, parse_pam};
use dinoshark_amiga_beach::LEVEL;
use dinoshark_amiga_beach::art::{
    BANDS, BED, FOODS, MOMENTS, Pose, SCENERY_COLORS, SPRITE_COLORS, board, critter, heaven, symbol,
};
use dinoshark_core::{Difficulty, Food, Level, Species, Tile};
use dinoshark_msx_artgen::cells::{Backdrop, Cells, Plane, map};
use dinoshark_msx_artgen::palette::{self, Picture};
use dinoshark_msx_artgen::sheet::{Cut, Sheet};

const PIXELLAB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../amiga/art/pixellab");
const TITLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../art");
/// I quattro piani della spiaggia, dal più lontano, nell'ordine delle fasce dell'Amiga.
const PLANES: [&str; 4] = ["clouds", "islands", "sea", "dunes"];
/// Il primo banco dei dati nella ROM, e la misura di un banco.
const FIRST_BANK: usize = 4;
const BANK: usize = 0x4000;
/// Dei quadri dell'Amiga qui ce ne sono meno: uno ogni due degli animaletti e uno ogni quattro dei cibi
/// e del letto.
const CRITTER_STEP: usize = 2;
const FOOD_STEP: usize = 4;
const BED_STEP: usize = 4;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [folder] = arguments.as_slice() else {
        eprintln!("uso: dinoshark_msx_artgen <cartella da scrivere>");
        return ExitCode::FAILURE;
    };
    match generate(Path::new(folder)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("msx artgen: {error}");
            ExitCode::FAILURE
        }
    }
}

/// I dati della ROM, in blocchi da 256 byte, e le costanti che dicono dove sono.
#[derive(Default)]
struct Rom {
    data: Vec<u8>,
    source: String,
}

impl Rom {
    fn add(&mut self, name: &str, comment: &str, bytes: &[u8]) {
        self.data.resize(self.data.len().next_multiple_of(256), 0);
        let at = self.data.len();
        let _ = writeln!(
            self.source,
            "/// {comment}\npub const {name}: Part = Part {{ bank: {}, address: 0x{:04X}, length: {} }};",
            FIRST_BANK + at / BANK,
            0x8000 + at % BANK,
            bytes.len() % 0x1_0000,
        );
        self.data.extend_from_slice(bytes);
    }
}

fn generate(folder: &Path) -> Result<(), String> {
    let mut rom = Rom {
        source: "// Generato da `make assets` (msx/artgen): non modificare.\n\n".into(),
        ..Rom::default()
    };
    let mut picture = Picture::default();
    let level = Level::from_ascii(LEVEL).map_err(|error| format!("{error:?}"))?;

    let planes: Vec<Plane> = PLANES
        .iter()
        .zip(BANDS)
        .map(|(name, band)| {
            Ok(Plane {
                image: read_png(&format!("{PIXELLAB}/beach/{name}.png"))?,
                haze: band.haze,
            })
        })
        .collect::<Result<_, String>>()?;
    let backdrop = Backdrop::new(&planes, &mut picture)?;
    let mut cells = Cells::default();
    for difficulty in Difficulty::ALL {
        let level = difficulty.level(level.clone());
        let map = map(&level, &backdrop, &mut picture, &mut cells)?;
        let text = text(&level);
        rom.add(
            &format!("LEVEL_{}", difficulty.name().to_uppercase()),
            "Il livello a questa difficoltà, in caratteri.",
            text.as_bytes(),
        );
        rom.add(
            &format!("MAP_{}", difficulty.name().to_uppercase()),
            "Le caselle del livello, colonna per colonna.",
            &map,
        );
    }
    eprintln!(
        "caselle: {}, colori dello sfondo: {}",
        cells.len(),
        picture.len()
    );
    sprites(&level, &mut rom)?;
    rom.add(
        "CELLS",
        "Le caselle: una pagina intera, e la lunghezza 0 vale 65536.",
        &cells.page()?,
    );
    let palettes: Vec<u8> = (0..MOMENTS.len())
        .flat_map(|index| palette::bytes(&picture.at(index)))
        .collect();
    // Ogni tavolozza sta in tre blocchi, così nessuna è a cavallo di un blocco.
    rom.add(
        "PALETTES",
        "Le tavolozze dei momenti, 768 byte l'una.",
        &palettes,
    );
    let _ = writeln!(rom.source, "pub const MOMENTS: u8 = {};", MOMENTS.len());
    title(&mut rom)?;

    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(folder.join(name), bytes).map_err(|error| format!("{name}: {error}"))
    };
    eprintln!(
        "dati: {} byte, {} banchi",
        rom.data.len(),
        rom.data.len().div_ceil(BANK)
    );
    write("data.bin", &rom.data)?;
    write("assets.rs", rom.source.as_bytes())
}

/// Il testo del livello `level`, che viene da [`LEVEL`] con i ponti della sua difficoltà.
fn text(level: &Level) -> String {
    let mut lines = Vec::new();
    for (y, row) in (0..level.height()).rev().zip(LEVEL.lines()) {
        let tile = |(x, symbol)| match level.tile(x, y) {
            Tile::Bridge => '=',
            Tile::Empty if symbol == '=' => '.',
            _ => symbol,
        };
        lines.push((0..).zip(row.chars()).map(tile).collect::<String>());
    }
    lines.join("\n")
}

/// La schermata iniziale, da `msx/art/title.py`.
fn title(rom: &mut Rom) -> Result<(), String> {
    let read = |name: &str| {
        std::fs::read(format!("{TITLE}/{name}")).map_err(|error| format!("{name}: {error}"))
    };
    let colours = read("title.pal")?;
    let (palette, steps) = colours.split_at(768);
    // I gruppi degli sprite, con la luce del disegno.
    let mut all = [0; 256];
    all[usize::from(palette::SCENERY) * 16 + 1..][..15].copy_from_slice(&SCENERY_COLORS);
    all[usize::from(palette::CREATURES) * 16 + 1..][..15].copy_from_slice(&SPRITE_COLORS);
    let sets = usize::from(palette::SCENERY) * 16 * 3;
    let palette = [&palette[..sets], &palette::bytes(&all)[sets..]].concat();
    rom.add(
        "TITLE",
        "La schermata iniziale: una pagina, con i pezzi che cambiano sotto la riga 212.",
        &read("title.bin")?,
    );
    rom.add("TITLE_PALETTE", "I suoi colori.", &palette);
    rom.add(
        "TITLE_STEPS",
        "I colori vivi, dal posto 1: un passo ogni blocco.",
        steps,
    );
    Ok(())
}

fn codes<'a>(rows: impl IntoIterator<Item = &'a &'static str>) -> Vec<Vec<u8>> {
    rows.into_iter()
        .map(|row| row.bytes().map(symbol).collect())
        .collect()
}

/// Il foglio degli sprite e le tabelle dei loro pezzi.
#[allow(
    clippy::too_many_lines,
    reason = "un elenco, un gruppo di disegni dopo l'altro"
)]
fn sprites(level: &Level, rom: &mut Rom) -> Result<(), String> {
    let mut sheet = Sheet::default();
    let mut groups: Vec<(&str, &str, Vec<Vec<Cut>>)> = Vec::new();

    let poses = Pose::ALL
        .iter()
        .map(|pose| sheet.cut(&codes(pose.drawing())))
        .collect();
    groups.push(("DINOSHARK", "Le pose del dinoshark.", poses));

    let mut species: Vec<Species> = level
        .critters()
        .iter()
        .map(|(_, species)| *species)
        .collect();
    species.sort_by_key(|species| species.index());
    species.dedup();
    let mut critters = Vec::new();
    for kind in &species {
        for demonic in [false, true] {
            critters.extend(
                critter(*kind, demonic)
                    .iter()
                    .step_by(CRITTER_STEP)
                    .map(|rows| sheet.cut(&codes(*rows))),
            );
        }
    }
    groups.push((
        "CRITTERS",
        "I quadri degli animaletti: specie per specie, prima i normali e poi i demoniaci.",
        critters,
    ));

    let mut foods: Vec<Food> = level.foods().iter().map(|(_, food)| *food).collect();
    foods.sort_by_key(|food| food.index());
    foods.dedup();
    let meals = foods
        .iter()
        .flat_map(|food| FOODS[food.index()].iter().step_by(FOOD_STEP));
    let meals = meals.map(|rows| sheet.cut(&codes(*rows))).collect();
    groups.push(("FOODS", "I quadri dei cibi del livello.", meals));
    let beds = BED
        .iter()
        .step_by(BED_STEP)
        .map(|rows| sheet.cut(&codes(*rows)))
        .collect();
    groups.push(("BED", "I quadri del letto.", beds));
    groups.push(("SUN", "Il sole.", vec![sheet.cut(&codes(&heaven::SUN))]));
    groups.push(("MOON", "La luna.", vec![sheet.cut(&codes(&heaven::MOON))]));
    let digits = board::DIGITS
        .iter()
        .map(|rows| sheet.cut(&codes(rows)))
        .collect();
    groups.push(("DIGITS", "Le cifre.", digits));
    groups.push((
        "HEART",
        "Il cuore, accanto agli animaletti tornati buoni.",
        vec![sheet.cut(&codes(&board::HEART))],
    ));
    groups.push((
        "BASKET",
        "Il cesto, accanto ai cibi.",
        vec![sheet.cut(&codes(&board::BASKET))],
    ));
    eprintln!("righe del foglio degli sprite: {}", sheet.rows());

    for (name, comment, frames) in groups {
        let _ = writeln!(
            rom.source,
            "/// {comment}\npub static {name}: [&[Piece]; {}] = [",
            frames.len()
        );
        for cuts in &frames {
            let pieces: Vec<String> = cuts
                .iter()
                .map(|cut| {
                    let piece = sheet.piece(*cut);
                    format!(
                        "Piece {{ left: {}, top: {}, size: 0x{:02X}, sheet: 0x{:02X}, tile: 0x{:02X} }}",
                        piece.left,
                        piece.top,
                        u8::from(piece.tall) << 6,
                        (piece.row / 16) << 4,
                        (piece.row % 16) << 4 | piece.column
                    )
                })
                .collect();
            let _ = writeln!(rom.source, "    &[{}],", pieces.join(", "));
        }
        let _ = writeln!(rom.source, "];");
    }
    let places = |chosen: &[usize], all: usize| -> Vec<String> {
        let place = |index| {
            chosen
                .iter()
                .position(|one| *one == index)
                .unwrap_or(0)
                .to_string()
        };
        (0..all).map(place).collect()
    };
    let of_species = places(
        &species.iter().map(|one| one.index()).collect::<Vec<_>>(),
        Species::ALL.len(),
    );
    let of_foods = places(
        &foods.iter().map(|one| one.index()).collect::<Vec<_>>(),
        Food::ALL.len(),
    );
    let _ = writeln!(
        rom.source,
        "/// Il posto di ogni specie e di ogni cibo tra quelli del livello.\n\
         pub static SPECIES: [u8; {}] = [{}];\npub static FOOD_PLACES: [u8; {}] = [{}];\n\
         pub const CRITTER_FRAMES: u8 = {};\npub const FOOD_FRAMES: u8 = {};",
        of_species.len(),
        of_species.join(", "),
        of_foods.len(),
        of_foods.join(", "),
        8 / CRITTER_STEP,
        8 / FOOD_STEP,
    );
    rom.add(
        "SHEET",
        "I disegni degli sprite: 64 KB, e la lunghezza 0 vale 65536.",
        &sheet.bytes()?,
    );
    Ok(())
}

fn read_png(path: &str) -> Result<Image, String> {
    let output = Command::new("magick")
        .args([path, "-alpha", "on", "-depth", "8", "PAM:-"])
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{path}: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    parse_pam(&output.stdout).map_err(|error| format!("{path}: {error}"))
}
