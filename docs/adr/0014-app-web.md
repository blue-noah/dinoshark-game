# 14. App web con trunk, PWA su GitHub Pages

## Stato

Accettata

## Contesto

Su iPhone e iPad il gioco si usa dal browser, aggiunto alla Home per averlo a schermo intero (ADR 0001), e la versione web vive su GitHub Pages (ADR 0007). Deve partire presto anche con una connessione lenta.

## Decisione

- `trunk` costruisce l'app da `web/index.html`: compila il WebAssembly, lo collega con `wasm-bindgen`, lo riduce con `wasm-opt` e copia disegni, livelli, manifest e service worker.
- Bevy usa solo le funzioni 2D e l'audio senza decoder: niente 3D e UI, che il gioco non usa. L'elenco esatto è nell'ADR 0024. Il profilo `web` ottimizza per dimensione.
- La pagina è una PWA: manifest, icone generate dall'SVG a ogni build, meta tag per iOS, un service worker che preferisce la rete e ripiega sulla copia salvata.
- La pagina richiede fino a tre volte ciò che non arriva per un errore di rete o un guasto del server (5xx): Bevy lo chiede una volta sola, e quel disegno mancherebbe fino al prossimo avvio.
- Un workflow pubblica l'app su GitHub Pages a ogni merge su `main`.

## Conseguenze

- I percorsi sono relativi: la stessa build gira in locale e sotto `/dinoshark-game/`.
- Il primo caricamento scarica alcuni megabyte; dopo, il gioco parte anche offline.
- Aggiungere l'audio o la UI di Bevy vuol dire riattivarne le funzioni, e pesa sul download. L'audio è stato aggiunto senza decoder, con suoni calcolati dal codice (ADR 0022).
