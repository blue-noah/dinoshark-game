//! Scrive il file dei dati del gioco (ADR 0066): `cargo run --example pack -- FILE`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("uso: pack FILE");
        return ExitCode::from(2);
    };
    match std::fs::write(&path, dinoshark_amiga_beach::data::pack()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
