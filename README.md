# Dinoshark

Un platform 2D per bambini di cinque anni: il dinoshark attraversa spiaggia, bosco e neve, mangia frutta e verdura dei colori dell'arcobaleno e la sera va a dormire. Niente parole che un bambino debba leggere, niente tempo che scade; ogni cosa che succede ha il suo versetto, e i cibi suonano la nota del loro colore. I progressi si salvano da soli, e dalla mappa dei mondi (il pulsante in alto a sinistra, o il tasto M) si può ripartire dal mondo che si vuole. Si comincia toccando la schermata iniziale o saltando; lì un adulto può scegliere la difficoltà con le frecce, e Esc riporta lì. Il suono si spegne con l'iconcina in alto a destra, o con il tasto V. Sul computer Q chiude il gioco, dopo averlo chiesto.

**Gioca nel browser:** https://blue-noah.github.io/dinoshark-game/

Su iPhone e iPad: aprilo in Safari, poi *Condividi → Aggiungi alla schermata Home* per giocare a schermo intero.

## Statistiche

Su `dinoshark.keepcalm.fun/play/` il gioco conta le visite e i minuti di gioco, senza cookie e senza nulla che distingua una persona dall'altra. Con *Do Not Track* o *Global Privacy Control* attivi non manda niente. I dettagli sono nell'[ADR 0067](docs/adr/0067-statistiche-anonime.md).

## Sviluppo

- Desktop: `cargo run -p dinoshark`
- Web: `trunk serve` e poi http://127.0.0.1:8080
- MSX2++ con il V9968: `make -C msx play`, e `make -C msx game-check core-check test` per le prove; che cosa serve è scritto nel [Makefile](msx/Makefile)
- Test con copertura: `cargo llvm-cov --workspace`

Le scelte di architettura sono in [docs/adr](docs/adr/README.md). Le regole per disegnare la grafica sono nella [guida alla pixel art](docs/guida-pixel-art.md).

## Licenza

Tutti i diritti riservati: vedi [`LICENSE`](LICENSE). Ciò che viene da altri tiene la sua licenza, in [`CREDITS.md`](CREDITS.md).
