# 1. Rust, Bevy e WebAssembly

## Stato

Accettata

## Contesto

Il gioco deve girare come applicazione desktop su macOS e Linux, nel browser, e su iPad e iPhone dentro il browser, a schermo intero. Tutto lo stack deve essere open source.

## Decisione

- Linguaggio Rust, con la toolchain fissata in `rust-toolchain.toml`.
- Motore Bevy 0.20 (MIT / Apache 2.0).
- Desktop: binario nativo. Web: build WebAssembly, installabile come PWA ("Aggiungi a Home"), che su iPhone e iPad è l'unico modo per avere lo schermo intero.
- Un solo codice: le differenze tra piattaforme stanno nel crate binario e dietro le porte (ADR 0002).

## Conseguenze

- Un solo linguaggio per logica, test e strumenti (pipeline degli asset).
- Il peso del file WebAssembly e la fluidità su iPhone vanno misurati nel primo prototipo web.
- Bevy cambia API a ogni versione minore: un aggiornamento è un lavoro esplicito, in una PR dedicata.
- La prima compilazione di Bevy richiede minuti; in debug le dipendenze sono compilate ottimizzate, perché il gioco resti fluido.
