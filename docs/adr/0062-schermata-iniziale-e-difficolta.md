# 62. La schermata iniziale, la difficoltà e l'interruttore del suono

## Stato

Accettata, per computer e web. L'Amiga ha la sua versione, in un'ADR a parte.

## Contesto

Il gioco partiva subito dentro la giornata. Serve il classico inizio dei vecchi arcade: il titolo, START
e la scelta della difficoltà. Chi gioca ha cinque anni e non legge: per lui il gioco più facile è quello
giusto, e la scelta è una cosa in più per l'adulto. Serve anche un modo per zittire il gioco. Il gioco è
per tutto il mondo.

## Decisione

- **Per giocare basta toccare un punto qualunque, o saltare.** Destra e sinistra, o le due frecce accanto
  alla parola, cambiano la difficoltà.
- **Le poche parole sono in inglese, in tutte le versioni:** START, e per l'adulto EASY, NORMAL e HARD.
  Sono la sola eccezione a "niente parole, solo figure e cifre" dell'[ADR 0055](0055-riepilogo-della-sera.md),
  e sono disegni: il gioco resta senza font. Anche la pagina web e la scheda dell'app sono in inglese.
- **Si parte sempre da EASY, e la scelta non si salva:** la volta dopo il bambino ritrova il gioco facile
  senza dover sapere che cosa è stato scelto prima. Vale per tutti i livelli: ponti sulle fosse,
  animaletti e tempi vengono da `Difficulty`, nel core.
- **Il suono si spegne con l'iconcina in alto a destra**, sempre visibile e lontana dai pollici, o con il
  tasto V; nella schermata iniziale anche con M, che nel gioco apre la mappa. Non S: sta in mezzo ai tasti
  per camminare. Tace tutto, anche quello che sta suonando. Questa scelta si salva, in una riga in più del
  salvataggio: quelli di prima valgono ancora, con il suono acceso.
- **Il titolo e il quadro sono ridisegnati in SVG a pezzi**, dagli originali di PixelLab, con il metodo
  dell'[ADR 0052](0052-spiaggia-vettoriale-dal-quadro.md): 48 disegni, generati da
  `tools/title_art.py`. A pezzi si muove quasi tutto: il dinoshark vero cammina e saltella, le lettere
  ondeggiano, un riflesso attraversa titolo e arcobaleno, e si muovono barca, onde, luccichii, nuvole,
  raggi, palme e felci.
- **Ogni lettera ha tre strati:** alone, bordo e corpo. Prima si disegnano tutti gli aloni, poi tutti i
  bordi, poi i corpi: il contorno del titolo è uno solo, anche mentre le lettere ondeggiano. Con un disegno
  intero per lettera, il bordo di una copriva quella accanto.
- **Il riflesso è una striscia che ridisegna più chiaro il pezzo di disegno sotto di sé.** Nessuno shader
  nuovo: è il materiale di Bevy con un colore più alto di 1.
- **La musica è calcolata come gli altri suoni** ([ADR 0022](0022-suoni-sintetizzati.md)): otto battute che
  ricominciano, circa 12 secondi, nessun file. Si calcola solo se serve.
- **La giornata aspetta ferma sotto il titolo**, come sotto la mappa. I disegni del titolo si caricano per
  primi e si liberano quando si comincia.
- **Solo il gioco vero apre il titolo:** test ed esempi partono dalla giornata, come prima.

## Misure

Build web di pubblicazione, dal commit di partenza e da questo.

| | Prima | Dopo |
| --- | --- | --- |
| Tutti i file | 36,44 MB | 38,52 MB |
| Wasm, compresso con brotli | 3,61 MB | 3,63 MB |
| Disegni del titolo | — | 30 PNG, 1,95 MB |

In Chrome su un Mac, a 1440×900 con schermo 2x, la schermata va a 60 fotogrammi al secondo.

## Conseguenze

- Nel browser la musica comincia al primo tocco o tasto, perché prima l'audio è bloccato: chi comincia
  subito sente solo la fanfara.
- Cambiare la difficoltà voleva dire riaprire il gioco: poi è arrivato Esc, nell'[ADR 0092](0092-esc-torna-al-titolo.md).
- Una lingua nuova non chiede traduzioni.
