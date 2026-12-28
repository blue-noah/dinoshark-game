//! Scrive `beach/src/art/drawings.rs` dagli SVG del gioco.
//!
//! Uso: `dinoshark_amiga_artgen <cartella art degli asset> <file da scrivere>`. Serve `magick`
//! (`ImageMagick`) nel `PATH`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode};

use dinoshark_amiga_artgen::{
    Colour, SUPERSAMPLE, colours_const, declared_colours, drawing_const, keep_closest, parse_pam,
    reduce, rows,
};

/// Il dinoshark è largo 4/3 di una casella e alto una, come nel gioco: 21 × 16 punti.
const DINOSHARK_SIZE: (usize, usize) = (21, 16);
/// Gli animaletti sono grandi una casella.
const CRITTER_SIZE: (usize, usize) = (16, 16);
/// I colori di uno sprite agganciato sono 15, ma gli ultimi sette servono agli animaletti.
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
const SPECIES: [&str; 5] = ["crab", "snail", "imp", "hedgehog", "penguin"];

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [art, output] = arguments.as_slice() else {
        eprintln!("uso: dinoshark_amiga_artgen <cartella art> <file da scrivere>");
        return ExitCode::FAILURE;
    };
    match generate(Path::new(art)).and_then(|source| {
        std::fs::write(output, source).map_err(|error| format!("{output}: {error}"))
    }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("artgen: {error}");
            ExitCode::FAILURE
        }
    }
}

fn generate(art: &Path) -> Result<String, String> {
    let mut out = String::from(
        "//! Generato da `make art` con `amiga/artgen` dagli SVG del gioco: non modificare a mano.\n\
         //!\n\
         //! Un carattere per punto: `.` è trasparente, `1`, `2`, ... il colore in quella posizione\n\
         //! della tavolozza del disegno.\n\n",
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
        "I colori del dinoshark, negli sprite agganciati da 0 a 3.",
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
    for species in SPECIES {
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
    Ok(out)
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
