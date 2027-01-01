//! Scrive `beach/src/art/drawings.rs` dai disegni in `amiga/art`.
//!
//! Uso: `dinoshark_amiga_artgen <file da scrivere>`. Serve `magick`
//! (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{
    Colour, background, colours_const, creatures, dinoshark, dither, drawing_const, ground, light,
    nearest, parse_pam, rows,
};
use dinoshark_core::Food;

/// Il lato di una casella, in punti: 32, con 8 caselle in altezza (ADR 0039).
const TILE: usize = ground::TILE;
/// I disegni di Sunny Land (ADR 0039).
const SUNNY_LAND: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../art/sunny-land");
/// Il dinoshark e gli animaletti generati con `PixelLab` (ADR 0042 e 0044).
const PIXELLAB: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../art/pixellab");
/// Il letto è largo e alto una casella e mezza (ADR 0048).
const BED_SIZE: (usize, usize) = (TILE * 3 / 2, TILE * 3 / 2);
/// La misura di un cibo: tutta la sua casella (ADR 0047).
const FOOD_SIZE: (usize, usize) = (TILE, TILE);
/// I quadri dell'animazione di un cibo e del letto.
const FOOD_FRAMES: usize = 8;
const BED_FRAMES: usize = 8;
/// Le varianti delle caselle di terra: una per ogni combinazione di lati liberi.
const GROUND_VARIANTS: usize = 16;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [output] = arguments.as_slice() else {
        eprintln!("uso: dinoshark_amiga_artgen <file da scrivere>");
        return ExitCode::FAILURE;
    };
    match generate(Path::new(output)).and_then(|source| {
        std::fs::write(output, source).map_err(|error| format!("{output}: {error}"))
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("artgen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn generate(output: &Path) -> Result<String, String> {
    let mut out = String::from(
        "//! Generato da `make art` con `amiga/artgen` dai disegni in `amiga/art`: non modificare a mano.\n\
         //!\n\
         //! Un carattere per punto: `.` è trasparente, `1`, `2`, ... il colore in quella posizione\n\
         //! della tavolozza del disegno.\n\n\
         use super::{Backcloth, Band, Moment};\n\n",
    );

    out.push_str(&colours_const(
        "SPRITE_COLORS",
        "I colori di tutti gli sprite, agganciati a coppie: dinoshark e animaletti.",
        &creatures::PALETTE,
    ));
    let path = Path::new(PIXELLAB).join(dinoshark::SHEET.file);
    let poses = creatures::frames(&read_png(&path)?, &dinoshark::SHEET)?;
    for (name, pose) in dinoshark::POSES.iter().zip(poses) {
        let indices: Vec<Option<usize>> = pose
            .into_iter()
            .flatten()
            .map(|colour| usize::from(colour).checked_sub(1))
            .collect();
        let _ = write!(
            out,
            "\n{}",
            drawing_const(
                &format!("DINOSHARK_{name}"),
                "Il dinoshark, da `PixelLab`, ripulito a mano.",
                &rows(&indices, dinoshark::SHEET.width)
            )
        );
    }

    creatures_source(&mut out)?;
    scenery(&mut out)?;
    backgrounds(output, &mut out)?;
    Ok(out)
}

/// Gli animaletti, quadro per quadro, normali e demoniaci, come costanti e come liste di quadri.
fn creatures_source(out: &mut String) -> Result<(), String> {
    for sheet in &creatures::SHEETS {
        let path = Path::new(PIXELLAB).join(sheet.file);
        let frames = creatures::frames(&read_png(&path)?, sheet)?;
        let mut names = Vec::new();
        for (index, frame) in frames.into_iter().enumerate() {
            let indices: Vec<Option<usize>> = frame
                .into_iter()
                .flatten()
                .map(|colour| usize::from(colour).checked_sub(1))
                .collect();
            let name = format!("{}_{index}", sheet.name);
            let comment = format!("Il quadro {index} di `{}`.", sheet.file);
            let _ = write!(
                out,
                "\n{}",
                drawing_const(&name, &comment, &rows(&indices, sheet.width))
            );
            names.push(format!("&{name}"));
        }
        let _ = write!(
            out,
            "\n/// I quadri di `{}`.\npub const {}: [&[&str; {}]; {}] = [{}];\n",
            sheet.file,
            sheet.name,
            sheet.height,
            sheet.frames,
            names.join(", ")
        );
    }
    Ok(())
}

/// Le caselle della spiaggia, il ponte, il letto e i cibi, nei bitplane, tutti con i 15 colori
/// della tavolozza scelta a mano (ADR 0035).
fn scenery(out: &mut String) -> Result<(), String> {
    let palette = ground::PALETTE;
    let _ = write!(
        out,
        "\n{}",
        colours_const(
            "SCENERY_COLORS",
            "I colori dello scenario, dall'1 dei bitplane in poi: lo 0 è il cielo.",
            &palette
        )
    );
    grounds_source(out)?;
    let bridge = animation_source(out, "BRIDGE", "bridge/bridge.png", (TILE, TILE), 4)?;
    let _ = write!(
        out,
        "\n/// Il ponte arcobaleno: la casella che si ripete e il capo sinistro, poi gli stessi per le buche (ADR 0080).\n\
         pub const BRIDGES: [&[&str; {TILE}]; 4] = {bridge};\n"
    );
    let list = |names: Vec<String>| {
        names
            .iter()
            .map(|name| format!("&{name}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let grounds = list(
        (0..ground::VARIANTS)
            .flat_map(|variant| {
                (0..GROUND_VARIANTS).map(move |open| format!("GROUND_{open:02}_{variant}"))
            })
            .chain((0..ground::BURIED.len()).map(|index| format!("BURIED_{index}")))
            .collect(),
    );
    let _ = write!(
        out,
        "\n/// Le caselle di terra, per variante e lati liberi: 1 sopra, 2 a destra, 4 sotto, 8 a\n\
         /// sinistra, e in fondo la terra piena con una cosa sepolta. Le prime {} righe sono i ciuffi sopra la\n\
         /// casella.\n\
         pub const GROUNDS: [&[&str; {}]; {}] = [{grounds}];\n",
        ground::TUFTS,
        ground::TILE + ground::TUFTS,
        GROUND_VARIANTS * ground::VARIANTS + ground::BURIED.len(),
    );
    let bed = animation_source(out, "BED", "bed/bed.png", BED_SIZE, BED_FRAMES)?;
    let _ = write!(
        out,
        "\n/// I quadri del letto.\npub const BED: [&[&str; {}]; {BED_FRAMES}] = {bed};\n",
        BED_SIZE.1
    );
    foods_source(out)
}

/// I quadri di un'animazione di `PixelLab` nei colori dello scenario, dal foglio `file`: una
/// costante per quadro, e la lista dei loro nomi.
fn animation_source(
    out: &mut String,
    name: &str,
    file: &str,
    (width, height): (usize, usize),
    frames: usize,
) -> Result<String, String> {
    let sheet = creatures::Sheet {
        name: "",
        file: "il foglio",
        width,
        height,
        frames,
    };
    let image = read_png(&Path::new(PIXELLAB).join(file))?;
    let frames = creatures::frames_in(&image, &sheet, &ground::PALETTE)
        .map_err(|error| format!("{file}: {error}"))?;
    let mut names = Vec::new();
    for (index, frame) in frames.into_iter().enumerate() {
        let indices: Vec<Option<usize>> = frame
            .into_iter()
            .flatten()
            .map(|colour| usize::from(colour).checked_sub(1))
            .collect();
        let name = format!("{name}_{index}");
        let comment = format!("Il quadro {index} di `{file}`.");
        let _ = write!(
            out,
            "\n{}",
            drawing_const(&name, &comment, &rows(&indices, width))
        );
        names.push(format!("&{name}"));
    }
    Ok(format!("[{}]", names.join(", ")))
}

/// I cibi di `PixelLab`, nei colori dello scenario: per ogni cibo i quadri della sua animazione, da
/// fermo il primo (ADR 0047).
fn foods_source(out: &mut String) -> Result<(), String> {
    let mut all = Vec::new();
    for food in Food::ALL {
        let file = format!("foods/{}.png", food.name());
        let name = format!("FOOD_{}", food.name().to_uppercase());
        all.push(animation_source(out, &name, &file, FOOD_SIZE, FOOD_FRAMES)?);
    }
    let _ = write!(
        out,
        "\n/// I quadri dei cibi, nell'ordine di `Food::ALL`.\n\
         pub const FOODS: [[&[&str; {}]; {FOOD_FRAMES}]; {}] = [{}];\n",
        FOOD_SIZE.1,
        Food::ALL.len(),
        all.join(", ")
    );
    Ok(())
}

/// Le caselle di terra dal foglio di Sunny Land, in tutte le varianti, come costanti.
fn grounds_source(out: &mut String) -> Result<(), String> {
    let sheet = read_png(&Path::new(SUNNY_LAND).join("tileset.png"))?;
    for variant in 0..ground::VARIANTS {
        for open in 0..GROUND_VARIANTS {
            let indices: Vec<Option<usize>> = ground::ground(&sheet, open, variant)?
                .into_iter()
                .flatten()
                .map(|colour| usize::from(colour).checked_sub(1))
                .collect();
            let comment = format!(
                "La casella di terra con i lati liberi {open}, variante {variant}: da Sunny Land."
            );
            let _ = write!(
                out,
                "\n{}",
                drawing_const(
                    &format!("GROUND_{open:02}_{variant}"),
                    &comment,
                    &rows(&indices, ground::TILE)
                )
            );
        }
    }
    for index in 0..ground::BURIED.len() {
        let indices: Vec<Option<usize>> = ground::buried(&sheet, index)?
            .into_iter()
            .flatten()
            .map(|colour| usize::from(colour).checked_sub(1))
            .collect();
        let _ = write!(
            out,
            "\n{}",
            drawing_const(
                &format!("BURIED_{index}"),
                "Una cosa sepolta nella terra piena (ADR 0088).",
                &rows(&indices, ground::TILE)
            )
        );
    }
    Ok(())
}

/// Un PNG letto da `ImageMagick` così com'è, punto per punto.
fn read_png(path: &Path) -> Result<dinoshark_amiga_artgen::Image, String> {
    let output = Command::new("magick")
        .arg(path)
        .args(["-depth", "8", "PAM:-"])
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        return Err(format!("magick non ha letto {}", path.display()));
    }
    parse_pam(&output.stdout)
}

/// Lo sfondo è largo 512 punti, 16 caselle, e si ripete.
const BACKGROUND_WIDTH: usize = 512;
/// Lo schermo, in righe.
const SCREEN_LINES: usize = 256;
/// I colori dello sfondo: i 15 del secondo playfield.
const BACKGROUND_COLOURS: usize = 15;
/// I colori delle prime due fasce, contati da 1, che lo sfondo lascia al sole, alla luna e alle stelle (ADR
/// 0071): le stelle, l'alone e il disco in quella delle nuvole, l'alone e il disco in quella delle
/// colline. Con questi numeri il cielo si scrive in due soli piani.
const HEAVEN_COLOURS: [&[usize]; 2] = [&[4, 8, 12], &[8, 12]];
/// Un piano dello sfondo: il disegno, grande quanto lo schermo, quanto scorre rispetto al terreno, la foschia, il
/// vento in caselle al secondo e quanto scende, in 256esimi del terreno, quando lo schermo sale (ADR
/// 0054).
type Plane = (&'static str, f32, f32, f32, usize);

/// Lo sfondo di un posto.
struct Place {
    name: &'static str,
    /// Dal più lontano (ADR 0050). I due in mezzo scendono insieme, così l'orizzonte non si apre.
    planes: [Plane; 4],
    /// La riga dell'orizzonte, e quella della metà del cielo, a 6/10 della strada fin lì, come nel gioco.
    horizon: usize,
    middle: usize,
    sea: bool,
}

const PLACES: [Place; 2] = [
    // Il nuvolone e il faro stanno nelle stesse righe delle colline e scorrono con loro, perché una riga ha
    // una velocità sola. L'orizzonte è dove il mare incontra il cielo: `HORIZON_Y` del gioco, 4,2 caselle
    // sopra il fondo dello schermo.
    Place {
        name: "beach",
        planes: [
            ("clouds", 0.04, 0.3, 0.12, 32),
            ("islands", 0.1, 0.35, 0.0, 64),
            ("sea", 0.22, 0.15, 0.0, 64),
            ("dunes", 0.5, 0.05, 0.0, 128),
        ],
        horizon: 155,
        middle: 93,
        sea: true,
    },
    // Qui l'orizzonte è ai piedi delle colline, nella foschia dietro agli alberi.
    Place {
        name: "forest",
        planes: [
            ("clouds", 0.04, 0.3, 0.12, 32),
            ("hills", 0.1, 0.3, 0.0, 64),
            ("woods", 0.22, 0.1, 0.0, 64),
            ("meadow", 0.5, 0.05, 0.0, 128),
        ],
        horizon: 110,
        middle: 66,
        sea: false,
    },
];
/// Di quante righe al più sale lo schermo: i livelli sono alti una casella più di lui.
const MOST_LIFT: usize = TILE;
/// I colori con meno punti di questi non prendono un posto della tavolozza.
const RARE: u64 = 20;
/// Una fascia più corta di queste righe va con quella sopra.
const SHORTEST_BAND: usize = 6;

/// Il cielo di `place` nella riga `line` alla luce di `moment`, come lo fa il copper.
fn sky(place: &Place, moment: light::Daylight, line: usize) -> Colour {
    #[allow(clippy::cast_precision_loss)]
    let colour = if line < place.middle {
        light::mix(
            moment.zenith,
            moment.middle,
            line as f32 / place.middle as f32,
        )
    } else {
        let amount = (line - place.middle) as f32 / (place.horizon - place.middle) as f32;
        light::mix(moment.middle, moment.horizon, amount.min(1.0))
    };
    light::srgb(colour)
}

/// Quante volte un colore compare: `(colore, volte)`, in ordine di colore.
fn tally(colours: impl Iterator<Item = Colour>) -> Vec<(Colour, u64)> {
    let mut counts: Vec<(Colour, u64)> = colours.map(|colour| (colour, 1)).collect();
    counts.sort_unstable();
    counts.dedup_by(|next, kept| {
        if next.0 == kept.0 {
            kept.1 += next.1;
            true
        } else {
            false
        }
    });
    counts
}

/// I posti della tavolozza della fascia `band`, da 0, che lo sfondo può usare: tutti tranne quelli del
/// cielo.
fn free_pens(band: usize) -> Vec<usize> {
    let reserved = HEAVEN_COLOURS.get(band).copied().unwrap_or_default();
    (0..BACKGROUND_COLOURS)
        .filter(|pen| !reserved.contains(&(pen + 1)))
        .collect()
}

/// La tavolozza intera di una fascia, con i colori `palette` nei posti `pens` e nero negli altri.
fn padded(pens: &[usize], palette: Vec<Colour>) -> Vec<Colour> {
    let mut out = vec![0; BACKGROUND_COLOURS];
    for (pen, colour) in pens.iter().zip(palette) {
        out[*pen] = colour;
    }
    out
}

/// Gli sfondi dei posti, ognuno con i bitplane nel suo file accanto a `output`, e la luce della giornata.
fn backgrounds(output: &Path, out: &mut String) -> Result<(), String> {
    let mut sources = String::new();
    let mut heights = Vec::new();
    for place in &PLACES {
        let bitplanes = output.with_file_name(format!("background-{}.bin", place.name));
        heights.push(background(place, &bitplanes, &mut sources)?);
    }
    // Nel gioco uno prende il posto dell'altro nella stessa memoria.
    heights.dedup();
    let [height] = heights[..] else {
        return Err(format!("gli sfondi hanno altezze diverse: {heights:?}"));
    };
    let moments = moments_source();
    let _ = write!(
        out,
        "\n/// La larghezza di uno sfondo, in punti: si ripete.\n\
         pub const BACKGROUND_WIDTH: usize = {BACKGROUND_WIDTH};\n\
         \n/// Le righe dei bitplane di uno sfondo: più dello schermo, perché le fasce scendono (ADR 0054).\n\
         pub const BACKGROUND_ROWS: usize = {height};\n\
         \n/// Di quante righe al più sale lo schermo.\n\
         pub const MOST_LIFT: i32 = {MOST_LIFT};\n\
         {sources}\
         \n/// La luce della giornata del gioco: {} passi dal mattino al tramonto, poi {} di notte.\n\
         pub const MOMENTS: [Moment; {}] = [\n{}];\n",
        light::DAY_STEPS + 1,
        light::NIGHT_STEPS,
        moments.len(),
        moments.concat(),
    );
    Ok(())
}

/// Lo sfondo a fasce di `place`: i bitplane in `bitplanes`, le fasce e i loro colori in `out`. Restituisce
/// quante righe ha.
fn background(place: &Place, bitplanes: &Path, out: &mut String) -> Result<usize, String> {
    let tile = f32::from(u16::try_from(TILE).unwrap_or(32));
    let mut planes = drawn_planes(place)?;
    mix_tones(place, &mut planes)?;
    let noon = light::daylight(0.3, 0.0);
    let composite = background::compose(&planes, BACKGROUND_WIDTH, SCREEN_LINES, 0, |line| {
        sky(place, noon, line)
    });
    let bands = background::bands(&composite, planes.len(), SHORTEST_BAND);
    // Le fasce vicine che scorrono allo stesso modo diventano una.
    let mut moving: Vec<(usize, i32, i32, usize)> = Vec::new();
    for &(line, plane) in &bands {
        let (_, factor, _, wind, _) = place.planes[plane];
        #[allow(clippy::cast_possible_truncation)]
        let speed = (factor * 256.0).round() as i32;
        // Il vento, in punti ogni 256 quadri da 1/50 s.
        #[allow(clippy::cast_possible_truncation)]
        let drift = (wind * tile / 50.0 * 256.0).round() as i32;
        if moving
            .last()
            .is_none_or(|last| (last.1, last.2) != (speed, drift))
        {
            moving.push((line, speed, drift, plane));
        }
    }
    // Ogni fascia ha i suoi 15 colori e la foschia media dei suoi punti.
    //
    // Le fasce si scrivono una sotto l'altra, ognuna con le righe in più che scopre quando la fascia
    // sotto scende più di lei; sopra la prima, il cielo che entra dall'alto.
    let drop = |plane: usize| MOST_LIFT * place.planes[plane].4 / 256;
    let sky_rows = drop(moving[0].3);
    let mut indices: Vec<Option<usize>> = vec![None; sky_rows * BACKGROUND_WIDTH];
    let mut palettes = Vec::new();
    let mut rows = Vec::new();
    for (index, &(line, speed, drift, plane)) in moving.iter().enumerate() {
        let end = moving.get(index + 1).map_or(SCREEN_LINES, |next| next.0);
        let more = moving
            .get(index + 1)
            .map_or(0, |next| drop(next.3).saturating_sub(drop(plane)));
        // Nelle righe in più ci sono solo i piani fino a questo.
        let behind = background::compose(
            &planes[..=plane],
            BACKGROUND_WIDTH,
            SCREEN_LINES,
            0,
            |line| sky(place, noon, line),
        );
        let points = [composite.rows(line..end), behind.rows(end..end + more)].concat();
        let row = indices.len() / BACKGROUND_WIDTH;
        let pens = free_pens(index);
        let counts = tally(points.iter().flatten().map(|(c, _)| *c));
        let palette = background::quantize(&dither::common(counts, RARE), pens.len());
        indices.extend(
            points
                .iter()
                .map(|point| point.map(|(colour, _)| pens[nearest(&palette, colour)])),
        );
        let haze = haze(place, &points);
        rows.push(format!(
            "    Band {{ line: {line}, row: {row}, rise: {}, speed: {speed}, drift: {drift}, \
             haze: {haze} }}, // {}\n",
            place.planes[plane].4, place.planes[plane].0
        ));
        palettes.push(padded(&pens, palette));
    }
    let height = indices.len() / BACKGROUND_WIDTH;
    let bytes = background::planar_bytes(&indices, BACKGROUND_WIDTH, height, 4);
    std::fs::write(bitplanes, bytes)
        .map_err(|error| format!("{}: {error}", bitplanes.display()))?;
    let palettes: Vec<String> = palettes
        .iter()
        .map(|palette| {
            let colours: Vec<String> = palette.iter().map(|c| hex(*c)).collect();
            format!("    [{}],\n", colours.join(", "))
        })
        .collect();
    let _ = write!(
        out,
        "\n/// Lo sfondo `{}`. Per ogni fascia, dall'alto: la prima riga dello schermo e quella dei bitplane,\n\
         /// quanto scende in 256esimi delle righe di cui lo schermo sale, quanto scorre in 256esimi del terreno,\n\
         /// quanto va da sola, in punti ogni 256 quadri, e quanto prende il colore dell'orizzonte, in\n\
         /// 256esimi. I colori sono quelli del disegno: la luce li tinge sull'Amiga.\n\
         pub const {}: Backcloth = Backcloth {{\n    bands: [\n{}],\n    colors: [\n{}],\n    \
         horizon: {},\n    middle: {},\n    sea: {},\n}};\n",
        place.name,
        place.name.to_uppercase(),
        rows.concat(),
        palettes.concat(),
        place.horizon,
        place.middle,
        place.sea,
    );
    Ok(height)
}

/// La foschia media dei punti di una fascia, in 256esimi.
fn haze(place: &Place, points: &[Option<(Colour, usize)>]) -> i32 {
    let owned: Vec<f32> = points
        .iter()
        .flatten()
        .map(|(_, plane)| place.planes[*plane].2)
        .collect();
    #[allow(clippy::cast_precision_loss)]
    let haze = owned.iter().sum::<f32>() / owned.len().max(1) as f32;
    #[allow(clippy::cast_possible_truncation)]
    let haze = (haze * 256.0).round() as i32;
    haze
}

/// I piani di `place`, disegnati con `PixelLab` (ADR 0050).
fn drawn_planes(place: &Place) -> Result<Vec<background::Plane>, String> {
    let folder = Path::new(PIXELLAB).join(place.name);
    place
        .planes
        .iter()
        .map(|(name, ..)| {
            let path = folder.join(format!("{name}.png"));
            let image = read_png(&path)?;
            if (image.width, image.height) != (BACKGROUND_WIDTH, SCREEN_LINES) {
                return Err(format!(
                    "{}: {BACKGROUND_WIDTH} × {SCREEN_LINES} punti, non {} × {}",
                    path.display(),
                    image.width,
                    image.height
                ));
            }
            // La foschia la mette l'Amiga, con la luce del momento: qui i colori restano quelli
            // del disegno.
            Ok(background::Plane {
                top: 0,
                image,
                haze: 0.0,
            })
        })
        .collect()
}

/// Le tinte piatte dei piani si sfumano mescolando i punti (ADR 0078): le nuvole dappertutto, al mare anche
/// l'acqua e la sabbia.
fn mix_tones(place: &Place, planes: &mut [background::Plane]) -> Result<(), String> {
    let [clouds, islands, sea, dunes] = planes else {
        return Err("i piani di uno sfondo sono quattro".into());
    };
    dither::clouds(&mut clouds.image);
    if !place.sea {
        return Ok(());
    }
    let water = dither::base_colours(&sea.image);
    let colours: Vec<Colour> = water.values().copied().chain([0x45_A3B1]).collect();
    dither::clouds(&mut islands.image);
    dither::sea(&mut sea.image, &water);
    dither::sand(&mut dunes.image, &colours);
    dither::sea(&mut dunes.image, &water);
    Ok(())
}

/// Il colore come lo scrive Rust: `0xRR_GGBB`.
fn hex(colour: Colour) -> String {
    format!("0x{:02X}_{:04X}", colour >> 16, colour & 0xFFFF)
}

/// I momenti della giornata, come righe di `MOMENTS`.
fn moments_source() -> Vec<String> {
    light::moments()
        .into_iter()
        .zip(light::heavens())
        .map(|(moment, heaven)| {
            format!(
                "    Moment {{ zenith: {}, middle: {}, horizon: {}, light: {}, disc: {}, rim: {}, \
                 star: {} }},\n",
                hex(light::srgb(moment.zenith)),
                hex(light::srgb(moment.middle)),
                hex(light::srgb(moment.horizon)),
                hex(light::srgb(moment.light)),
                hex(light::srgb(heaven.disc)),
                hex(light::srgb(heaven.rim)),
                hex(light::srgb(heaven.star)),
            )
        })
        .collect()
}
