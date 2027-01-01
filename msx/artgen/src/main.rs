//! Scrive i banchi dei dati della ROM e `assets.rs`, che dice dove sono.
//!
//! Uso: `dinoshark_msx_artgen <cartella da scrivere>`. Serve `magick` (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{Image, parse_pam};
use dinoshark_amiga_beach::LEVEL;
use dinoshark_amiga_beach::art::{
    BED, FOODS, MOMENTS, Pose, SCENERY_COLORS, SPRITE_COLORS, board, critter, heaven, symbol,
};
use dinoshark_core::{Difficulty, Food, Level, Species, Tile};
use dinoshark_msx_artgen::cells::{Backdrop, Cells, map};
use dinoshark_msx_artgen::music;
use dinoshark_msx_artgen::palette::{self, Picture};
use dinoshark_msx_artgen::sheet::{Cut, Sheet};
use dinoshark_msx_artgen::tones;

const PIXELLAB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../amiga/art/pixellab");
const TITLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../art");
/// I quattro piani della spiaggia, dal più lontano, nell'ordine delle fasce dell'Amiga. Le isole sono composte
/// apposta per uno sfondo largo la metà (ADR 0091).
const PLANES: [&str; 4] = ["clouds", "islands-msx", "sea", "dunes"];
/// Il primo banco dei dati nella ROM, e la misura di un banco.
const FIRST_BANK: usize = 4;
const BANK: usize = 0x4000;
/// Dei quadri dell'Amiga qui ce ne sono meno: uno ogni due degli animaletti e uno ogni quattro dei cibi
/// e del letto.
const CRITTER_STEP: usize = 2;
const FOOD_STEP: usize = 4;
const BED_STEP: usize = 4;
/// I toni di una tinta: gli animaletti sono tre per gruppo di colori, e ne hanno meno.
const TONES: usize = 5;
const CRITTER_TONES: usize = 3;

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
    /// Il prossimo pezzo, lungo `length`, comincia un banco nuovo se no starebbe a cavallo di due.
    fn whole(&mut self, length: usize) {
        let at = self.data.len().next_multiple_of(256);
        if at % BANK + length > BANK {
            self.data.resize(at.next_multiple_of(BANK), 0);
        }
    }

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

    let [clouds, islands, sea, dunes] =
        PLANES.map(|name| read_png(&format!("{PIXELLAB}/beach/{name}.png")));
    let backdrop = Backdrop::new([clouds?, islands?, sea?, dunes?], &mut picture)?;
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
    let [page, below] = cells.pages()?;
    sprites(&level, &below, &mut picture, &mut rom)?;
    rom.add(
        "CELLS",
        "Le caselle: una pagina intera, e la lunghezza 0 vale 65536.",
        &page,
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
    for (name, comment, list) in [
        (
            "DAY_FM",
            "La musica del giorno per l'FM dell'MSX-MUSIC.",
            music::fm(),
        ),
        (
            "DAY_PSG",
            "La musica del giorno per due canali del PSG.",
            music::psg(),
        ),
    ] {
        rom.whole(list.len());
        rom.add(name, comment, &list);
    }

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
fn sprites(
    level: &Level,
    below: &[u8],
    picture: &mut Picture,
    rom: &mut Rom,
) -> Result<(), String> {
    let mut sheet = Sheet::default();
    let mut groups: Vec<(&str, &str, Vec<Vec<Cut>>)> = Vec::new();

    let poses: Vec<_> = Pose::ALL.iter().map(|pose| codes(pose.drawing())).collect();
    let poses = tones::paint(&poses, &SPRITE_COLORS, TONES);
    let colours = tones::palette(&poses, tones::SET);
    let poses = poses
        .iter()
        .map(|pose| sheet.cut(&tones::codes(pose, &colours, 1)))
        .collect();
    picture.sprites(palette::DINOSHARK, 1, colours);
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
            let drawings = critter(*kind, demonic);
            let frames = drawings.iter().step_by(CRITTER_STEP);
            let frames: Vec<_> = frames.map(|rows| codes(*rows)).collect();
            critters.push(tones::paint(&frames, &SPRITE_COLORS, CRITTER_TONES));
        }
    }
    // I buoni e i demoniaci, che si alternano, hanno un gruppo di colori ciascuno.
    let mut looks = Vec::new();
    for (demonic, group, first) in [
        (0, palette::CREATURES, 1),
        (1, palette::HEAVEN, palette::DEMONS_FIRST),
    ] {
        let mine = critters.iter().skip(demonic).step_by(2).flatten();
        let colours = tones::palette(mine, tones::SET + 1 - usize::from(first));
        picture.sprites(group, first, colours.clone());
        looks.push((colours, usize::from(first)));
    }
    let critters = critters
        .iter()
        .zip(looks.iter().cycle())
        .flat_map(|(frames, (colours, first))| {
            let codes = |frame| tones::codes(frame, colours, *first);
            frames.iter().map(codes)
        })
        .map(|codes| sheet.cut(&codes))
        .collect();
    groups.push((
        "CRITTERS",
        "I quadri degli animaletti: specie per specie, prima i normali e poi i demoniaci.",
        critters,
    ));

    let mut foods: Vec<Food> = level.foods().iter().map(|(_, food)| *food).collect();
    foods.sort_by_key(|food| food.index());
    foods.dedup();
    let meals: Vec<_> = foods
        .iter()
        .map(|food| {
            let frames = FOODS[food.index()].iter().step_by(FOOD_STEP);
            let frames: Vec<_> = frames.map(|rows| codes(*rows)).collect();
            tones::paint(&frames, &SCENERY_COLORS, TONES)
        })
        .collect();
    let (colours, places) = tones::split(&meals);
    let looks: Vec<String> = places
        .iter()
        .flat_map(|place| vec![palette::FOODS[*place].to_string(); 8 / FOOD_STEP])
        .collect();
    let _ = writeln!(
        rom.source,
        "/// Il gruppo di colori di ogni quadro dei cibi.\npub static FOOD_LOOKS: [u8; {}] = [{}];",
        looks.len(),
        looks.join(", ")
    );
    let meals = meals
        .iter()
        .zip(&places)
        .flat_map(|(meal, place)| {
            meal.iter()
                .map(|frame| tones::codes(frame, &colours[*place], 1))
        })
        .map(|codes| sheet.cut(&codes))
        .collect();
    for (set, colours) in palette::FOODS.into_iter().zip(colours) {
        picture.sprites(set, 1, colours);
    }
    groups.push(("FOODS", "I quadri dei cibi del livello.", meals));
    let beds = BED
        .iter()
        .step_by(BED_STEP)
        .map(|rows| sheet.cut(&codes(*rows)))
        .collect();
    groups.push(("BED", "I quadri del letto.", beds));
    groups.push((
        "SUN",
        "Il sole.",
        heaven::SUN
            .iter()
            .map(|sun| sheet.cut(&codes(sun)))
            .collect(),
    ));
    groups.push((
        "MOON",
        "La luna.",
        heaven::MOON
            .iter()
            .map(|moon| sheet.cut(&codes(moon)))
            .collect(),
    ));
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
        &sheet.bytes(below)?,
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
