//! Scrive i tasti di ogni versione in JSON, per le pagine del sito (ADR 0092):
//! `cargo run -p dinoshark_controls --example keys > keys.json`.

use dinoshark_controls::{Action, Platform, ways};

fn list(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

fn main() {
    let platforms = Platform::ALL.map(|platform| {
        let actions = Action::ALL
            .into_iter()
            .map(|action| (action, ways(platform, action)))
            .filter(|(_, ways)| !ways.is_empty())
            .map(|(action, ways)| {
                let ways = list(ways.iter().map(|way| {
                    format!(
                        "[{}]",
                        list(way.iter().map(|key| format!("{:?}", key.label())))
                    )
                }));
                format!("    {:?}: [{ways}]", action.name())
            })
            .collect::<Vec<_>>()
            .join(",\n");
        format!("  {:?}: {{\n{actions}\n  }}", platform.name())
    });
    println!("{{\n{}\n}}", platforms.join(",\n"));
}
