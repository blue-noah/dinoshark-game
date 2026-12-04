# 6. Strategia di test e quality gate

## Stato

Accettata

## Contesto

Vogliamo una copertura dei test il più vicina possibile al 100%. Una copertura alta senza asserzioni che la sostengano non protegge da nulla.

## Decisione

- **Copertura al 100%** di righe e regioni su `dinoshark_core` e `dinoshark_game`, misurata con `cargo-llvm-cov`: sotto soglia la build fallisce. Resta escluso solo il crate binario `dinoshark`.
- **Mutation testing** con `cargo-mutants`: nessun mutante sopravvissuto nel core, a ogni PR; sullo shell, in un job settimanale.
- **Lo shell si testa headless**: un'`App` Bevy con `MinimalPlugins`, intent o eventi in ingresso, `app.update()`, verifica di componenti ed eventi. Il codice che richiede finestra o GPU vive solo nel binario.
- **Property test** con `proptest` per gli invarianti del movimento (ADR 0004).
- **Test di architettura**: un test del core verifica che le sue dipendenze siano solo quelle ammesse (ADR 0002).
- **Test dei dati**: tutti i file di dati del repo vengono caricati e validati (ADR 0005).
- **In CI**: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo deny` per licenze compatibili con MIT e avvisi di sicurezza.

## Conseguenze

- Un cambio non è finito finché ogni riga è coperta e ogni mutante del core è ucciso.
- Su Rust stabile `cargo-llvm-cov` non misura i rami; il mutation testing copre quella mancanza.
- L'aspetto del gioco (grafica, animazioni, suoni) si verifica giocando, non con i test.
- La CI impiega minuti, non secondi.
