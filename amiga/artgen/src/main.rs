//! Scrive `beach/src/art/drawings.rs` dagli SVG del gioco.
//!
//! Uso: `dinoshark_amiga_artgen <cartella art degli asset> <file da scrivere>`. Serve `magick`
//! (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{
    Colour, SUPERSAMPLE, background, colours_const, declared_colours, drawing_const, keep_closest,
    merge_colours, nearest, parse_pam, reduce, rows,
};
use dinoshark_core::{Food, Species};

/// Il lato di una casella, in punti: 24, perché sull'Amiga si vedano 10,7 caselle in altezza,
/// come le 10 del gioco (ADR 0032).
const TILE: usize = 24;
/// Il dinoshark è largo 4/3 di una casella e alto una, come nel gioco: 32 × 24 punti.
const DINOSHARK_SIZE: (usize, usize) = (TILE * 4 / 3, TILE);
/// Gli animaletti sono grandi una casella.
const CRITTER_SIZE: (usize, usize) = (TILE, TILE);
/// I colori di uno sprite agganciato sono 15, ma gli ultimi otto servono agli animaletti.
const DINOSHARK_MOST_COLOURS: usize = 8;
/// Uno sprite da solo ha tre colori.
const CRITTER_COLOURS: usize = 3;

const DINOSHARK_FRAMES: [(&str, &str); 8] = [
    ("STAND", "stand"),
    ("BREATHE", "breathe"),
    ("WALK_0", "walk_0"),
    ("WALK_1", "walk_1"),
    ("WALK_2", "walk_2"),
    ("WALK_3", "walk_3"),
    ("JUMP", "jump"),
    ("FALL", "fall"),
];
/// Il livello sta nel primo playfield, quattro bitplane: 15 colori più lo 0, trasparente
/// (ADR 0033).
const SCENERY_COLOURS: usize = 15;
/// Il letto è largo 1,6 caselle, come nel gioco.
const BED_SIZE: (usize, usize) = (TILE * 8 / 5, TILE);
/// I cibi sono grandi 0,7 caselle, come nel gioco.
const FOOD_SIZE: (usize, usize) = (TILE * 7 / 10, TILE * 7 / 10);
/// Le varianti delle caselle di terra: una per ogni combinazione di lati liberi.
const GROUND_VARIANTS: usize = 16;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [art, output] = arguments.as_slice() else {
        eprintln!("uso: dinoshark_amiga_artgen <cartella art> <file da scrivere>");
        return ExitCode::FAILURE;
    };
    let bitplanes = Path::new(output).with_file_name("background.bin");
    match generate(Path::new(art), &bitplanes).and_then(|source| {
        std::fs::write(output, source).map_err(|error| format!("{output}: {error}"))
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("artgen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn generate(art: &Path, bitplanes: &Path) -> Result<String, String> {
    let mut out = String::from(
        "//! Generato da `make art` con `amiga/artgen` dagli SVG del gioco: non modificare a mano.\n\
         //!\n\
         //! Un carattere per punto: `.` è trasparente, `1`, `2`, ... il colore in quella posizione\n\
         //! della tavolozza del disegno.\n\n\
         use super::Band;\n\n",
    );

    let frames: Vec<(&str, String)> = DINOSHARK_FRAMES
        .iter()
        .map(|(name, file)| Ok((*name, read(&art.join(format!("dinoshark/{file}.svg")))?)))
        .collect::<Result<_, String>>()?;
    let mut palette: Vec<Colour> = frames
        .iter()
        .flat_map(|(_, svg)| declared_colours(svg))
        .collect();
    palette.sort_unstable();
    palette.dedup();
    if palette.len() > DINOSHARK_MOST_COLOURS {
        return Err(format!("il dinoshark ha {} colori", palette.len()));
    }
    out.push_str(&colours_const(
        "DINOSHARK_COLORS",
        "I colori del dinoshark, nella coppia di sprite agganciati 0 e 1.",
        &palette,
    ));
    let (width, height) = DINOSHARK_SIZE;
    for ((name, _), (_, file)) in frames.iter().zip(DINOSHARK_FRAMES) {
        let image = rasterize(&art.join(format!("dinoshark/{file}.svg")), width, height)?;
        let points = reduce(&image, width, height, &palette);
        let comment = format!("Il dinoshark, `dinoshark/{file}.svg`.");
        let _ = write!(
            out,
            "\n{}",
            drawing_const(
                &format!("DINOSHARK_{name}"),
                &comment,
                &rows(&points, width)
            )
        );
    }

    let (width, height) = CRITTER_SIZE;
    for species in Species::ALL.map(Species::name) {
        for suffix in ["", "_demon"] {
            let path = art.join(format!("critters/{species}{suffix}.svg"));
            let declared = declared_colours(&read(&path)?);
            let image = rasterize(&path, width, height)?;
            let points = reduce(&image, width, height, &declared);
            let (colours, points) = keep_closest(&points, &declared, CRITTER_COLOURS);
            let name = format!("{species}{suffix}").to_uppercase();
            let source = format!("`critters/{species}{suffix}.svg`");
            let _ = write!(
                out,
                "\n{}{}",
                colours_const(
                    &format!("{name}_COLORS"),
                    &format!("I tre colori di {source}."),
                    &colours
                ),
                drawing_const(
                    &name,
                    &format!("Il disegno di {source}."),
                    &rows(&points, width)
                ),
            );
        }
    }
    scenery(art, &mut out)?;
    background(art, bitplanes, &mut out)?;
    Ok(out)
}

/// Un disegno dello scenario: il nome della costante, l'SVG e le misure in punti.
struct Piece {
    name: String,
    file: String,
    width: usize,
    height: usize,
}

impl Piece {
    fn new(
        name: impl Into<String>,
        file: impl Into<String>,
        (width, height): (usize, usize),
    ) -> Self {
        Self {
            name: name.into(),
            file: file.into(),
            width,
            height,
        }
    }
}

/// Le caselle della spiaggia, il ponte, il letto e i cibi, nei bitplane: tutti con gli stessi 63
/// colori, i più fedeli all'insieme dei disegni.
fn scenery(art: &Path, out: &mut String) -> Result<(), String> {
    let tile = (TILE, TILE);
    let mut pieces: Vec<Piece> = (0..GROUND_VARIANTS)
        .map(|open| {
            Piece::new(
                format!("GROUND_{open:02}"),
                format!("ground/beach/ground_{open:02}.svg"),
                tile,
            )
        })
        .collect();
    pieces.push(Piece::new("BRIDGE", "bridge.svg", tile));
    pieces.push(Piece::new("BRIDGE_END", "bridge_end.svg", tile));
    pieces.push(Piece::new("BED", "bed.svg", BED_SIZE));
    for food in Food::ALL {
        let name = food.name();
        pieces.push(Piece::new(
            format!("FOOD_{}", name.to_uppercase()),
            format!("food/{name}.svg"),
            FOOD_SIZE,
        ));
    }

    let mut drawn: Vec<Vec<Option<Colour>>> = Vec::new();
    let mut counts: Vec<(Colour, u64)> = Vec::new();
    for piece in &pieces {
        let path = art.join(&piece.file);
        let declared = declared_colours(&read(&path)?);
        let image = rasterize(&path, piece.width, piece.height)?;
        let points: Vec<Option<Colour>> = reduce(&image, piece.width, piece.height, &declared)
            .into_iter()
            .map(|point| point.map(|index| declared[index]))
            .collect();
        counts.extend(points.iter().flatten().map(|colour| (*colour, 1)));
        drawn.push(points);
    }
    let palette = merge_colours(&counts, SCENERY_COLOURS);
    let _ = write!(
        out,
        "\n{}",
        colours_const(
            "SCENERY_COLORS",
            "I colori dello scenario, dall'1 dei bitplane in poi: lo 0 è il cielo.",
            &palette
        )
    );
    for (piece, points) in pieces.iter().zip(&drawn) {
        let indices: Vec<Option<usize>> = points
            .iter()
            .map(|point| point.map(|colour| nearest(&palette, colour)))
            .collect();
        let comment = format!("`{}`.", piece.file);
        let _ = write!(
            out,
            "\n{}",
            drawing_const(&piece.name, &comment, &rows(&indices, piece.width))
        );
    }
    let list = |names: Vec<String>| {
        names
            .iter()
            .map(|name| format!("&{name}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let grounds = list(
        (0..GROUND_VARIANTS)
            .map(|open| format!("GROUND_{open:02}"))
            .collect(),
    );
    let foods = list(
        Food::ALL
            .iter()
            .map(|food| format!("FOOD_{}", food.name().to_uppercase()))
            .collect(),
    );
    let _ = write!(
        out,
        "\n/// Le caselle di terra, per lati liberi: 1 sopra, 2 a destra, 4 sotto, 8 a sinistra.\n\
         pub const GROUNDS: [&[&str; {TILE}]; {GROUND_VARIANTS}] = [{grounds}];\n\
         \n/// I cibi, nell'ordine di `Food::ALL`.\n\
         pub const FOODS: [&[&str; {}]; {}] = [{foods}];\n",
        FOOD_SIZE.1,
        Food::ALL.len(),
    );
    Ok(())
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// L'SVG rasterizzato da `ImageMagick` a [`SUPERSAMPLE`] volte `width` × `height`.
fn rasterize(
    path: &Path,
    width: usize,
    height: usize,
) -> Result<dinoshark_amiga_artgen::Image, String> {
    let size = format!("{}x{}!", width * SUPERSAMPLE, height * SUPERSAMPLE);
    let output = Command::new("magick")
        .args(["-background", "none", "-density", "288"])
        .arg(path)
        .args(["-resize", &size, "-depth", "8", "PAM:-"])
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        return Err(format!("magick non ha rasterizzato {}", path.display()));
    }
    parse_pam(&output.stdout)
}

/// Lo sfondo è largo quanto i piani della spiaggia del gioco, 32 caselle, e si ripete.
const BACKGROUND_WIDTH: usize = 32 * TILE;
/// Lo schermo, in righe.
const SCREEN_LINES: usize = 256;
/// I colori dello sfondo: i 15 del secondo playfield.
const BACKGROUND_COLOURS: usize = 15;
/// I piani dello sfondo, come in `BACKGROUND` di `parallax.rs` del gioco: il disegno, il bordo
/// inferiore e l'altezza nel mondo in caselle, quanto scorre rispetto al terreno, la foschia e il
/// vento in caselle al secondo. Il piano davanti al terreno non c'è. Le nuvole vicine stanno nelle
/// stesse righe delle isole: sull'Amiga scorrono con loro, senza vento, perché una riga ha una
/// velocità sola.
const BEACH_PLANES: [(&str, f32, f32, f32, f32, f32); 8] = [
    ("clouds_far", 6.0, 4.5, 0.04, 0.3, 0.12),
    ("islands", 3.9, 2.625, 0.1, 0.45, 0.0),
    ("clouds_near", 4.6, 3.5, 0.1, 0.2, 0.0),
    ("sea", -1.8, 6.0, 0.22, 0.15, 0.0),
    ("sea_glints", 0.95, 3.25, 0.22, 0.15, -0.35),
    ("sea_waves", 0.95, 3.25, 0.22, 0.15, 0.22),
    ("dunes_back", -1.5, 9.0, 0.5, 0.05, 0.0),
    ("dunes", -1.5, 9.0, 0.5, 0.05, 0.0),
];
/// Il cielo dell'Amiga, come in `art.rs` della spiaggia: in cima, all'orizzonte e in fondo.
const SKY_TOP: Colour = 0x4A_7FC1;
const SKY_HORIZON: Colour = 0xBF_E3F7;
const SKY_BOTTOM: Colour = 0xE6_F4FB;
const HORIZON_LINE: usize = 180;
/// Una fascia più corta di queste righe va con quella sopra.
const SHORTEST_BAND: usize = 6;

/// Il cielo nella riga `line`, come lo fa il copper.
fn sky(line: usize) -> Colour {
    #[allow(clippy::cast_precision_loss)]
    if line < HORIZON_LINE {
        background::blend(SKY_TOP, SKY_HORIZON, line as f32 / HORIZON_LINE as f32)
    } else {
        let rest = SCREEN_LINES - HORIZON_LINE;
        background::blend(
            SKY_HORIZON,
            SKY_BOTTOM,
            (line - HORIZON_LINE) as f32 / rest as f32,
        )
    }
}

/// Lo sfondo a fasce: i bitplane in `bitplanes`, i colori e le fasce in `out`.
fn background(art: &Path, bitplanes: &Path, out: &mut String) -> Result<(), String> {
    let tile = f32::from(u16::try_from(TILE).unwrap_or(24));
    let mut planes = Vec::new();
    for (name, bottom, height, _, haze, _) in BEACH_PLANES {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = (height * tile).round() as usize;
        #[allow(clippy::cast_possible_truncation)]
        let top = (256.0 - (bottom + height) * tile).round() as i32;
        let image = rasterize_exact(
            &art.join(format!("beach/{name}.svg")),
            BACKGROUND_WIDTH,
            pixels,
        )?;
        planes.push(background::Plane { top, image, haze });
    }
    let composite = background::compose(&planes, BACKGROUND_WIDTH, SCREEN_LINES, SKY_HORIZON, sky);
    let bands = background::bands(&composite, planes.len(), SHORTEST_BAND);
    let mut counts: Vec<(Colour, u64)> = composite
        .points
        .iter()
        .flatten()
        .map(|(colour, _)| (*colour, 1))
        .collect();
    counts.sort_unstable();
    counts.dedup_by(|next, kept| {
        if next.0 == kept.0 {
            kept.1 += next.1;
            true
        } else {
            false
        }
    });
    let palette = background::quantize(&counts, BACKGROUND_COLOURS);
    let indices: Vec<Option<usize>> = composite
        .points
        .iter()
        .map(|point| point.map(|(colour, _)| nearest(&palette, colour)))
        .collect();
    let bytes = background::planar_bytes(&indices, BACKGROUND_WIDTH, SCREEN_LINES, 4);
    std::fs::write(bitplanes, bytes)
        .map_err(|error| format!("{}: {error}", bitplanes.display()))?;
    let _ = write!(
        out,
        "\n{}",
        colours_const(
            "BACKGROUND_COLORS",
            "I colori dello sfondo, dal 17 in poi: il secondo playfield.",
            &palette
        )
    );
    // Le fasce vicine che scorrono allo stesso modo diventano una.
    let mut moving: Vec<(usize, i32, i32, &str)> = Vec::new();
    for &(line, plane) in &bands {
        let (name, _, _, factor, _, wind) = BEACH_PLANES[plane];
        #[allow(clippy::cast_possible_truncation)]
        let speed = (factor * 256.0).round() as i32;
        // Il vento, in punti ogni 256 quadri da 1/50 s.
        #[allow(clippy::cast_possible_truncation)]
        let drift = (wind * tile / 50.0 * 256.0).round() as i32;
        if moving
            .last()
            .is_none_or(|last| (last.1, last.2) != (speed, drift))
        {
            moving.push((line, speed, drift, name));
        }
    }
    let rows: Vec<String> = moving
        .iter()
        .map(|(line, speed, drift, name)| {
            format!("    Band {{ line: {line}, speed: {speed}, drift: {drift} }}, // {name}\n")
        })
        .collect();
    let _ = write!(
        out,
        "\n/// La larghezza dello sfondo, in punti: si ripete.\n\
         pub const BACKGROUND_WIDTH: usize = {BACKGROUND_WIDTH};\n\
         \n/// Le fasce dello sfondo, dall'alto: la prima riga, quanto scorre in 256esimi del terreno e\n\
         /// quanto va da sola, in punti ogni 256 quadri.\n\
         pub const BANDS: [Band; {}] = [\n{}];\n",
        rows.len(),
        rows.concat()
    );
    Ok(())
}

/// L'SVG rasterizzato da `ImageMagick` proprio a `width` × `height`, con le sfumature.
fn rasterize_exact(
    path: &Path,
    width: usize,
    height: usize,
) -> Result<dinoshark_amiga_artgen::Image, String> {
    let size = format!("{width}x{height}!");
    let output = Command::new("magick")
        .args(["-background", "none", "-density", "96"])
        .arg(path)
        .args(["-resize", &size, "-depth", "8", "PAM:-"])
        .output()
        .map_err(|error| format!("magick: {error}"))?;
    if !output.status.success() {
        return Err(format!("magick non ha rasterizzato {}", path.display()));
    }
    parse_pam(&output.stdout)
}
