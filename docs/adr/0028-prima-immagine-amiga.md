# 28. La prima immagine sull'Amiga: copper, bitplane e sprite

## Stato

Accettata.

## Contesto

Con la fisica a virgola fissa ([ADR 0027](0027-virgola-fissa.md)) il core fa 508 passi al secondo
sull'A1200 di serie, e un passo costa circa un decimo di quadro. Mancava qualcosa da vedere: la
sonda gioca di nascosto e scrive solo righe sulla console dell'emulatore. Lo studio sulla grafica
AGA proponeva, come primo passo, un cielo del copper, un livello che scorre e il dinoshark come
sprite.

## Decisione

- **Un programma nuovo, `amiga/beach`**, mostra il primo livello della spiaggia in bassa
  risoluzione PAL, 320 × 256, con il core vero e un pilota automatico al posto delle dita: corre a
  destra e salta, con il tasto tenuto, davanti a un muro, a una buca o a un animaletto demoniaco.
- **Il livello si disegna una volta sola** in quattro bitplane larghi quanto tutto il livello, più
  una parola vuota a sinistra. Scorre spostando i puntatori dei bitplane e il ritardo fine di
  `BPLCON1`, leggendo una parola prima del bordo (`DDFSTRT` = `$30`). I cibi mangiati si cancellano
  dai bitplane.
- **Il dinoshark e gli animaletti sono sprite hardware**: il dinoshark nello sprite 0; gli
  animaletti demoniaci nel 2 e nel 3, quelli tornati normali nel 4 e nel 5, perché ogni coppia ha
  i suoi tre colori. Gli altri sprite puntano a uno sprite vuoto.
- **I colori sono a 24 bit**, quelli dei disegni SVG del gioco: il copper scrive ogni colore in due
  metà, i 4 bit alti di ogni canale e poi, con `LOCT` acceso in `BPLCON3`, i 4 bassi. Il cielo
  cambia riga per riga ed è liscio, senza le strisce dei 12 bit dell'OCS.
- **Il bordo è nero** (`BRDRBLNK`): fuori dalla finestra Copperline mostra il colore di fondo a
  12 bit, e il cielo lì sarebbe a strisce.
- **Lo schermo si prende dal sistema in modo educato**: `LoadView(NULL)`, la nostra lista in
  `COP1LC`, `Forbid` finché si gioca; alla fine la lista del sistema (`gb_copinit`), `Permit` e lo
  schermo di prima. Le librerie si chiamano da uno stub assembly di poche righe (`call.s`), che
  mette la base in a6 e gli argomenti nei registri. Le interruzioni restano del sistema.
- **Un quadro, i passi che toccano**: lo schermo PAL fa 50 quadri al secondo e il gioco 60 passi,
  quindi ogni quadro fa uno o due passi, con lo schema 1, 1, 1, 1, 2.
- **`amiga/rt`** raccoglie memoria, panico, console e orologio, usati dalla sonda e dalla spiaggia.
  La stessa ricetta del Makefile costruisce entrambi i programmi.
- I disegni a 16 punti del dinoshark, degli animaletti e delle caselle sono provvisori, fatti a
  mano a caratteri: la conversione dagli SVG del gioco è un passo successivo (fatta per gli sprite
  nell'[ADR 0029](0029-sprite-dagli-svg.md)).

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera fino al letto:

| Macchina | Quadri | Passi | Quadri contati dal CIA | Riga più tarda del lavoro, dopo lo schermo |
|---|---|---|---|---|
| A1200 di serie, 68EC020 a 14 MHz | 854 | 1 024 | 854 | 219 su 313 |
| A1200 con 68030 a 50 MHz | 854 | 1 024 | 854 | 51 su 313 |

I quadri del programma e quelli del CIA coincidono: nessun quadro perso, la giornata dura 17 s
come sul Mac. Su entrambe le macchine il dinoshark arriva al letto con 11 cibi mangiati, e il
programma restituisce lo schermo al sistema ed esce con codice 0.

## Conseguenze

- Si vede Dinoshark su un Amiga: `make beach` lo mostra in una finestra di Copperline,
  `make beach-shot` salva una schermata e un'animazione in `amiga/build/beach`.
- Sull'A1200 di serie il quadro più pesante usa circa due terzi del tempo di un quadro: c'è posto,
  ma non per tutto. Le prossime aggiunte, come la parallasse e i bob, vanno misurate così.
- Il lavoro che finisce dopo l'inizio dello schermo non si vede, perché sprite e scorrimento si
  aggiornano per primi, appena il pennello esce dallo schermo.
- I programmi Amiga non sono ancora in CI: serve la catena di HiraHira.
