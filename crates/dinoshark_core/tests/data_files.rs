//! Tutti i file di dati del repo si caricano senza errori (ADR 0005).

use std::fs;
use std::path::Path;

use dinoshark_core::Level;

#[test]
fn given_every_level_file_in_the_repository_when_parsing_it_then_it_is_a_valid_level() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/levels");
    let mut checked = 0;

    for entry in fs::read_dir(&directory).expect("cartella dei livelli") {
        let path = entry.expect("voce della cartella").path();
        let text = fs::read_to_string(&path).expect("file di livello leggibile");

        let parsed = Level::from_ascii(&text);

        assert!(parsed.is_ok(), "{}: {:?}", path.display(), parsed.err());
        checked += 1;
    }
    assert!(checked > 0, "nessun livello in {}", directory.display());
}
