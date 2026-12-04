//! Avvio dell'interfaccia per agenti: solo collegamento a stdin e stdout (ADR 0006, ADR 0008).

use std::io;

fn main() -> io::Result<()> {
    dinoshark_agent::run(io::stdin().lock(), io::stdout().lock())
}
