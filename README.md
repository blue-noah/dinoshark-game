# Dinoshark

Un platform 2D per bambini di cinque anni: il dinoshark attraversa la spiaggia, mangia frutta e verdura dei colori dell'arcobaleno e la sera va a dormire. Niente parole da leggere, niente tempo che scade.

**Gioca nel browser:** https://blue-noah.github.io/dinoshark-game/

Su iPhone e iPad: aprilo in Safari, poi *Condividi → Aggiungi alla schermata Home* per giocare a schermo intero.

## Sviluppo

- Desktop: `cargo run -p dinoshark`
- Web: `trunk serve` e poi http://127.0.0.1:8080
- Test con copertura: `cargo llvm-cov --workspace`

Le scelte di architettura sono in [docs/adr](docs/adr/README.md).

## Licenza

MIT.
