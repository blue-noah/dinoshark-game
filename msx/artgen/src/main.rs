//! Scrive i banchi dei dati della ROM e `assets.rs`, che dice dove sono.
//!
//! Uso: `dinoshark_msx_artgen <cartella da scrivere>`. Serve `magick` (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{Image, parse_pam};
use dinoshark_amiga_beach::art::{
    BED, FOODS, MOMENTS, Pose, SCENERY_COLORS, SPRITE_COLORS, board, critter, heaven, symbol,
};
use dinoshark_amiga_beach::place::Place;
use dinoshark_core::{Difficulty, Food, Level, Species, Tile};
use dinoshark_msx_artgen::cells::{Backdrop, Cells, map};
use dinoshark_msx_artgen::music;
use dinoshark_msx_artgen::palette::{self, Picture};
use dinoshark_msx_artgen::sheet::{Cut, Sheet};
use dinoshark_msx_artgen::tones;

const PIXELLAB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../amiga/art/pixellab");
const TITLE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../art");
/// I quattro piani di ogni posto, dal più lontano, nell'ordine delle fasce dell'Amiga. Le isole sono composte
/// apposta per uno sfondo largo la metà (ADR 0091).
const PLANES: [[&str; 4]; 2] = [
    [
        "beach/clouds",
        "beach/islands-msx",
        "beach/sea",
        "beach/dunes",
    ],
    [
        "forest/clouds",
        "forest/hills",
        "forest/woods",
        "forest/meadow",
    ],
];
/// Un livello in una difficoltà: il testo, lungo [`TEXT`], e dopo [`MAP`] byte la mappa. Tutti ne occupano
/// [`LEVEL`], così nessuno è a cavallo di due banchi.
const LEVEL: usize = 2048;
const TEXT: usize = 656;
const MAP: usize = 768;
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
    let mut worlds = Vec::new();
    for (place, planes) in Place::ALL.into_iter().zip(PLANES) {
        worlds.push(world(place, planes, &mut rom)?);
    }
    let _ = writeln!(
        rom.source,
        "/// I posti, nell'ordine dell'Amiga.\npub static WORLDS: [World; {}] = [\n{}];\n\
         pub const LEVELS: u8 = {};\npub const LEVEL_BLOCKS: u8 = {};\npub const MAP_BLOCKS: u8 = {};\npub const TEXT: u16 = {TEXT};\n\
         pub const MOMENTS: u8 = {};\npub const CRITTER_FRAMES: u8 = {};\npub const FOOD_FRAMES: u8 = {};",
        worlds.len(),
        worlds.concat(),
        dinoshark_amiga_beach::place::LEVELS,
        LEVEL / 256,
        MAP / 256,
        MOMENTS.len(),
        8 / CRITTER_STEP,
        8 / FOOD_STEP,
    );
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

/// I dati di `place`, e il suo `World` per `assets.rs`.
fn world(place: Place, planes: [&str; 4], rom: &mut Rom) -> Result<String, String> {
    let name = format!("{place:?}").to_uppercase();
    let mut picture = Picture::new(place.backcloth());
    let [far, hills, near, ground] =
        planes.map(|plane| read_png(&format!("{PIXELLAB}/{plane}.png")));
    let backdrop = Backdrop::new([far?, hills?, near?, ground?], &mut picture)?;
    let mut cells = Cells::default();
    let mut levels = Vec::new();
    let mut species = Vec::new();
    for ascii in place.levels() {
        let level = Level::from_ascii(ascii).map_err(|error| format!("{error:?}"))?;
        species.extend(level.critters().iter().map(|(_, species)| *species));
        for difficulty in Difficulty::ALL {
            let level = difficulty.level(level.clone());
            let start = levels.len();
            levels.extend(text(&level, ascii).bytes());
            if levels.len() != start + TEXT {
                return Err(format!("il testo di un livello non è di {TEXT} byte"));
            }
            levels.resize(start + MAP, 0);
            levels.extend(map(&level, &backdrop, &mut picture, &mut cells)?);
            if levels.len() > start + LEVEL {
                return Err("un livello è troppo largo".into());
            }
            levels.resize(start + LEVEL, 0);
        }
    }
    species.sort_by_key(|species| species.index());
    species.dedup();
    let menu = place.menu();
    eprintln!(
        "{name}: {} caselle, {} colori dello sfondo, {} specie, {} cibi",
        cells.len(),
        picture.len(),
        species.len(),
        menu.len()
    );
    rom.data.resize(rom.data.len().next_multiple_of(BANK), 0);
    rom.add(
        &format!("{name}_LEVELS"),
        "I livelli: uno dopo l'altro, ognuno alle tre difficoltà.",
        &levels,
    );
    let [page, below] = cells.pages()?;
    let looks = sprites(&name, &species, &menu, &below, &mut picture, rom)?;
    rom.add(
        &format!("{name}_CELLS"),
        "Le caselle: una pagina intera, e la lunghezza 0 vale 65536.",
        &page,
    );
    let palettes: Vec<u8> = (0..MOMENTS.len())
        .flat_map(|index| palette::bytes(&picture.at(index)))
        .collect();
    // Ogni tavolozza sta in tre blocchi, così nessuna è a cavallo di un blocco.
    rom.add(
        &format!("{name}_PALETTES"),
        "Le tavolozze dei momenti, 768 byte l'una.",
        &palettes,
    );
    let kinds = Species::ALL.map(|one| species.iter().position(|kind| *kind == one).unwrap_or(0));
    Ok(format!(
        "    World {{ levels: {name}_LEVELS, frames: {name}_FRAMES, sheet: {name}_SHEET, cells: {name}_CELLS, \
         palettes: {name}_PALETTES, species: {kinds:?}, menu: {}, food_looks: &{looks:?} }},\n",
        menu.len()
    ))
}

/// Il testo del livello `level`, che viene da `ascii` con i ponti della sua difficoltà.
fn text(level: &Level, ascii: &str) -> String {
    let mut lines = Vec::new();
    for (y, row) in (0..level.height()).rev().zip(ascii.lines()) {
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

/// Il foglio degli sprite del posto `name` e le tabelle dei loro pezzi: restituisce il gruppo di colori di ogni
/// quadro dei cibi.
#[allow(
    clippy::too_many_lines,
    reason = "un elenco, un gruppo di disegni dopo l'altro"
)]
fn sprites(
    name: &str,
    species: &[Species],
    menu: &[Food],
    below: &[u8],
    picture: &mut Picture,
    rom: &mut Rom,
) -> Result<Vec<u8>, String> {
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

    let mut critters = Vec::new();
    for kind in species {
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
    let meals: Vec<_> = menu
        .iter()
        .map(|food| {
            let frames = FOODS[food.index()].iter().step_by(FOOD_STEP);
            let frames: Vec<_> = frames.map(|rows| codes(*rows)).collect();
            tones::paint(&frames, &SCENERY_COLORS, TONES)
        })
        .collect();
    let (colours, places) = tones::split(&meals);
    let looks = places
        .iter()
        .flat_map(|place| [palette::FOODS[*place]; 8 / FOOD_STEP])
        .collect();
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
    // In ogni posto i quadri hanno gli stessi numeri: ciò che può cambiare di quantità va per ultimo.
    groups.push((
        "CRITTERS",
        "I quadri degli animaletti: specie per specie, prima i normali e poi i demoniaci.",
        critters,
    ));
    groups.push(("FOODS", "I quadri dei cibi, nell'ordine del menu.", meals));
    eprintln!("righe del foglio degli sprite: {}", sheet.rows());

    let mut frames = Vec::new();
    for (group, comment, cuts) in groups {
        let first = format!("pub const {group}: u8 = {};\n", frames.len());
        if !rom.source.contains(&first) {
            if rom.source.contains(&format!("pub const {group}:")) {
                return Err(format!(
                    "{group} non comincia dallo stesso quadro in tutti i posti"
                ));
            }
            let _ = write!(rom.source, "/// {comment}\n{first}");
        }
        frames.extend(cuts);
    }
    rom.data.resize(rom.data.len().next_multiple_of(BANK), 0);
    rom.add(
        &format!("{name}_FRAMES"),
        "I quadri degli sprite: per ognuno dove sono i suoi pezzi e quanti, e poi i pezzi (`cast.rs`).",
        &table(&sheet, &frames)?,
    );
    rom.add(
        &format!("{name}_SHEET"),
        "I disegni degli sprite: 64 KB, e la lunghezza 0 vale 65536.",
        &sheet.bytes(below)?,
    );
    Ok(looks)
}

/// I quadri come li legge `cast.s`, dall'inizio di un banco in pagina 2.
fn table(sheet: &Sheet, frames: &[Vec<Cut>]) -> Result<Vec<u8>, String> {
    let mut places = Vec::new();
    let mut pieces = Vec::new();
    for cuts in frames {
        let at = 0x8000 + frames.len() * 4 + pieces.len();
        places.extend(u16::try_from(at).unwrap_or(0).to_le_bytes());
        places.extend([u8::try_from(cuts.len()).unwrap_or(0), 0]);
        for cut in cuts {
            let piece = sheet.piece(*cut);
            pieces.extend([
                piece.left,
                piece.top,
                u8::from(piece.tall) << 6,
                (piece.row / 16) << 4,
                (piece.row % 16) << 4 | piece.column,
            ]);
        }
    }
    places.extend(pieces);
    if frames.len() > 256 || places.len() > BANK {
        return Err("troppi quadri di sprite".into());
    }
    Ok(places)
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
