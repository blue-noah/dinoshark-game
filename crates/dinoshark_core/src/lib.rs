//! Regole del gioco come funzioni pure su dati (ADR 0002).
//!
//! Niente I/O, niente orologio, niente caso non controllato, niente Bevy.

#[cfg(test)]
mod architecture_tests {
    /// Dipendenze ammesse nel core: solo librerie pure (ADR 0002, ADR 0006).
    const ALLOWED_DEPENDENCIES: &[&str] = &["glam"];

    #[test]
    fn given_the_core_manifest_when_reading_its_dependencies_then_only_allowed_ones_are_present() {
        let manifest: toml::Table = include_str!("../Cargo.toml")
            .parse()
            .expect("Cargo.toml del core valido");

        let dependencies: Vec<&str> = manifest
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .map(|table| table.keys().map(String::as_str).collect())
            .unwrap_or_default();

        let forbidden: Vec<&str> = dependencies
            .into_iter()
            .filter(|name| !ALLOWED_DEPENDENCIES.contains(name))
            .collect();
        assert!(
            forbidden.is_empty(),
            "dipendenze non ammesse nel core: {forbidden:?}"
        );
    }
}
