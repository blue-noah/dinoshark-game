# 24. Un gioco web più leggero

## Stato

Accettata

## Contesto

Una revisione del codice ha misurato il gioco pubblicato: il file WebAssembly è quasi tutto il download, e Bevy porta con sé funzioni che il gioco non usa. Su un telefono contano anche la memoria e la banda della GPU, e il service worker teneva una copia di ogni versione pubblicata, circa 25 MB alla volta, senza mai buttarle.

## Decisione

- **Bevy con le sole funzioni usate.** Al posto del profilo `2d`, un elenco esplicito: sprite, finestra, input da tastiera, touch e gamepad, render WebGL2 e desktop, e l'audio senza decoder dell'ADR 0022. Restano fuori testo, font, gizmo, scene, picking, stati, animazioni, post-processing, appunti, cursori personalizzati e informazioni di sistema. Il PNG serve solo all'esempio della schermata, che lo chiede come dipendenza di sviluppo.
- **Niente multisampling.** Gli sprite sono dritti e i disegni hanno già i bordi sfumati: la telecamera usa `Msaa::Off`, che risparmia memoria e banda senza cambiare l'immagine.
- **I pixel dei disegni stanno solo sulla GPU.** Nessun sistema rilegge i pixel dopo il caricamento: le immagini sono `RenderAssetUsages::RENDER_WORLD`, e la copia in RAM si libera appena caricata sulla GPU.
- **Nei build di release restano solo avvisi ed errori nei log**, con `release_max_level_warn` di `log` e `tracing`: meno testo nel file e nella console.
- **Il service worker prende dalla copia salvata i file con l'impronta nel nome**, che non cambiano mai, e salvandone uno nuovo butta le versioni vecchie dello stesso file. La pagina e i file senza impronta vengono ancora prima dalla rete.

## Conseguenze

- Una funzione di Bevy nuova va aggiunta all'elenco in `Cargo.toml`.
- Le misure sono nella PR che introduce queste scelte.
