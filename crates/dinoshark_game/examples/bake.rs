//! Prepara gli asset della build web in `target/web-assets`: ogni disegno SVG diventa il PNG che il
//! browser carica senza doverlo convertire (ADR 0049), il resto si copia com'è.
//!
//! `cargo run -p dinoshark_game --example bake`, dalla cartella del progetto.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::thread;

use bevy::prelude::Handle;
use dinoshark_core::{Food, Species};
use dinoshark_game::art::{self, Art};
use dinoshark_game::drawing::{SvgSettings, baked_path, encode_png};
use dinoshark_game::place::Place;
use dinoshark_game::svg_asset::render;
use dinoshark_game::title::art::TitleArt;

const SOURCE: &str = "assets";
const TARGET: &str = "target/web-assets";

/// I disegni che il gioco chiede, ognuno con le sue impostazioni.
fn drawings() -> Vec<(String, SvgSettings)> {
    let asked = RefCell::new(BTreeMap::new());
    let ask = |path: String, settings: SvgSettings| {
        let before = asked.borrow_mut().insert(path.clone(), settings);
        assert!(
            before.is_none_or(|before| before == settings),
            "{path} è chiesto in due modi diversi"
        );
        Handle::default()
    };
    let _ = art::all(ask);
    let _ = TitleArt::all(ask);
    Art::default().keep_critters(&Species::ALL, |path| ask(path, SvgSettings::default()));
    Art::default().keep_foods(&Food::ALL, |path| ask(path, SvgSettings::default()));
    Art::default().keep_places(&Place::ALL, ask);
    asked.into_inner().into_iter().collect()
}

fn bake(path: &str, settings: SvgSettings) -> usize {
    let svg = fs::read(Path::new(SOURCE).join(path)).expect("disegno leggibile");
    let image = render(&svg, settings).expect("SVG valido");
    let pixels = image.data.as_ref().expect("pixel");
    let png = encode_png((image.width(), image.height()), pixels).expect("PNG scritto");
    let target = Path::new(TARGET).join(baked_path(path));
    fs::create_dir_all(target.parent().expect("cartella")).expect("cartella creata");
    fs::write(target, &png).expect("PNG salvato");
    png.len()
}

fn main() {
    if Path::new(TARGET).exists() {
        fs::remove_dir_all(TARGET).expect("cartella svuotata");
    }
    let levels = Path::new(TARGET).join("levels");
    fs::create_dir_all(&levels).expect("cartella creata");
    for level in fs::read_dir(Path::new(SOURCE).join("levels")).expect("livelli") {
        let level = level.expect("livello").path();
        fs::copy(&level, levels.join(level.file_name().expect("nome"))).expect("livello copiato");
    }

    let drawings = drawings();
    let workers = thread::available_parallelism().map_or(1, usize::from);
    let bytes: usize = thread::scope(|scope| {
        let hands: Vec<_> = (0..workers)
            .map(|worker| {
                let mine = drawings.iter().skip(worker).step_by(workers);
                scope.spawn(move || {
                    mine.map(|(path, settings)| bake(path, *settings))
                        .sum::<usize>()
                })
            })
            .collect();
        hands
            .into_iter()
            .map(|hand| hand.join().expect("disegni convertiti"))
            .sum()
    });
    println!("{} disegni, {} KiB", drawings.len(), bytes / 1024);
}
