# 26. Amiga 1200: il core in Rust così com'è, misurato da una sonda

## Stato

Proposta. La sonda è fatta e misurata; resta da scegliere come rendere il core abbastanza veloce
sull'A1200 di serie (Conseguenze).

## Contesto

Si vuole portare Dinoshark sull'Amiga 1200 AGA. Il progetto HiraHira ha già una catena completa per
Rust su m68k: nightly fissata con il target di livello 3 `m68k-unknown-none-elf`, un `llc` di LLVM
23.1.7 corretto da 21 patch per il 68020, il collegatore GNU m68k e vlink dentro container, e
Copperline come emulatore. Il core di Dinoshark però usa `f32` e glam ovunque, e l'A1200 non ha FPU:
ogni operazione in virgola mobile diventa una funzione di `compiler_builtins`.

Prima di decidere se riscrivere la fisica in virgola fissa serviva una misura, non una stima.

## Decisione

- **Il core è `no_std` con `alloc`**, su tutte le piattaforme: nessun cambiamento di comportamento.
  glam è senza `std` con `nostd-libm`, quindi fuori dal core Bevy riattiva `std` e la matematica di
  sistema, mentre dove `std` manca la fa libm. `f32::floor` non c'è in `core`: `tile_of` tronca e
  scende di uno sotto lo zero, con un test sui casi limite, NaN compreso.
- **La sonda (`amiga/probe`)**, un crate fuori dal workspace come in HiraHira. Gioca una partita di
  riferimento sul primo livello della spiaggia: 1 200 passi con tasti da uno xorshift. Ne calcola
  un'impronta FNV-1a di posizioni e velocità bit per bit, eventi e animaletti. `cargo test` la
  gioca sul Mac e fissa l'impronta attesa. `make probe` la compila per il 68020, con il `llc`
  corretto in `~/.cache/hirahira/llvm-m68k`, e la gioca in Copperline. La memoria è un'arena nella
  sezione BSS, il tempo il contatore TOD del CIA-A, l'uscita la porta di debug dell'emulatore.
- **Gli strumenti si riusano, il codice no.** La catena è quella di HiraHira: stessa nightly, stesso
  `llc`, stessa immagine amiga-gcc fissata per impronta. I file di Dinoshark sono però scritti da
  capo, perché HiraHira non ha licenza libera e Dinoshark è MIT.

## Misure

Con la ROM AROS di Copperline 1.4.0, il 28 dicembre 2026:

| Macchina | Impronta | Quadri per 1 200 passi | Passi al secondo | Rispetto ai 60 richiesti |
|---|---|---|---|---|
| Mac (riferimento) | `0a3d6497` | — | — | — |
| A1200 con 68030 a 50 MHz | `0a3d6497` | 282 | 213 | 3,5 volte |
| A1200 di serie, 68EC020 a 14 MHz | `0a3d6497` | 1 551 | 39 | 0,65 volte |

L'impronta coincide al bit: somme, prodotti e quozienti in virgola mobile sono arrotondati allo
stesso modo, e il backend corretto non sbaglia la fisica. Sulla macchina di serie, però, la sola
simulazione, senza disegnare nulla, va a due terzi della velocità richiesta.

## Conseguenze

- Il core si può portare senza cambiare una regola, e la sonda lo controlla a ogni modifica.
- Sull'A1200 con acceleratore il core in `f32` basta e avanza; su quello di serie no. Le strade:
  - **virgola fissa nel core, per tutte le piattaforme**, come HiraHira: un solo core, identico
    ovunque e molte volte più veloce sul 68020, ma è una riscrittura di fisica e test;
  - **solo A1200 con acceleratore**, il core resta com'è;
  - **ridurre le operazioni in virgola mobile** nei punti caldi: probabilmente non basta a lasciare
    tempo alla grafica.
- La sonda non gira ancora in CI: serve la catena di HiraHira (il `llc` corretto e le immagini).
