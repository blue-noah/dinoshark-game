# 81. Amiga e MSX giocabili nel browser

## Stato

Accettata.

## Contesto

Le versioni per Amiga e per MSX si provano solo con un emulatore installato. Nel browser le può provare chiunque, e gli
emulatori liberi esistono: Copperline per l'Amiga e webBlueMSX+, che emula il V9968, per l'MSX. Hira Hira li usa già.

## Decisione

**Le pagine stanno nel sito** (`blue-noah/dinoshark-site`), a `/amiga/play` e `/msx/play`. L'emulatore è in una cornice:
resta un programma separato, con la sua licenza GPL e il suo sorgente accanto.

**La CI non compila mai gli emulatori.** Sono due archivi fissi, controllati con la loro impronta SHA-256. Si rifanno solo per
passare a una versione nuova.

**Il dischetto e la cartuccia li prepara il workflow `retro`**, quando si mette un'etichetta `retro-N`, e li pubblica in una
release. Il sito ne fissa l'impronta. Non si rifanno a ogni merge: il gioco per il browser non ne ha bisogno.

**Nel browser il lettore di dischetti dell'Amiga è più veloce di uno vero.** Alla velocità giusta la schermata iniziale arriva
dopo circa 27 secondi, così dopo 8 o 9.

## Conseguenze

- Una versione nuova per Amiga o MSX arriva sul sito in due passi: l'etichetta qui, e l'impronta nuova là.
- Con un dischetto vero l'attesa resta di circa 27 secondi, più 18 per il livello. Comprimere il programma e i disegni la
  ridurrebbe.
- I due giochi restano provati solo negli emulatori.
