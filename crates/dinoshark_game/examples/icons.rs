//! Le icone PNG dell'app web, dall'icona SVG: servono a iOS ("Aggiungi a Home") e al manifest.
//! Si generano a ogni build web, così nel repository c'è solo il disegno originale (ADR 0009).
//!
//! `cargo run -p dinoshark_game --example icons -- <icona.svg> <cartella>`

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

/// Le misure richieste: 180 per iOS, 192 e 512 per il manifest.
const SIZES: [u32; 3] = [180, 192, 512];

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let source = arguments.first().map_or("web/icon.svg", String::as_str);
    let folder = std::path::Path::new(arguments.get(1).map_or("target/web-icons", String::as_str));
    let svg = std::fs::read(source).expect("icona leggibile");
    let tree =
        Tree::from_data(&svg, &Options::default(), &Resolvers::default()).expect("SVG valido");
    std::fs::create_dir_all(folder).expect("cartella creata");
    for size in SIZES {
        let mut pixmap = Pixmap::new(size, size).expect("misura");
        #[allow(clippy::cast_precision_loss)]
        let scale = size as f32 / tree.size().width();
        resvg::render(
            &tree,
            Transform::from_scale(scale, scale),
            &mut pixmap.as_mut(),
        );
        let path = folder.join(format!("icon-{size}.png"));
        pixmap.save_png(&path).expect("PNG salvato");
        println!("{}", path.display());
    }
}
