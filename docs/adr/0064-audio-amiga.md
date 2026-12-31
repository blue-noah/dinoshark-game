# 64. Musica e suoni sull'Amiga

## Stato

Accettata.

## Contesto

Il gioco per computer calcola musica e suoni all'avvio ([ADR 0022](0022-suoni-sintetizzati.md)). Sull'A1200
di serie i campioni della sola musica, 12 secondi, prenderebbero più di 200 KB di Chip, e il processore ha
già poco tempo libero in ogni quadro.

## Decisione

- **Le stesse note, suonate dal vivo da Paula.** In Chip c'è una sola onda da carillon, in cinque
  lunghezze: 248 byte. A ogni quadro cambiano periodo e volume dei quattro canali.
- **Nella musica** la melodia sta a sinistra con la sua eco a destra; basso e accordi sugli altri due canali.
  I suoni prendono due canali alla volta, uno per lato, e si sentono al centro.
- **Note e spartito li prepara il compilatore.** Calcolati durante il gioco facevano perdere 2 quadri
  all'A1200 di serie.
- **Il DMA dei canali non si ferma mai:** un'onda nuova comincia alla fine del giro di quella di prima.
  Ogni canale parte già con un'onda: senza, leggerebbe per secondi memoria a caso.
- **M o V spengono e riaccendono il suono,** anche durante il gioco; nella schermata iniziale anche giù con
  il joystick. L'icona sta in alto a destra nella schermata iniziale, con accanto il disegno del tasto M. Durante il gioco non c'è: gli sprite
  servono tutti al dinoshark e agli animaletti.
- **La scelta si salva** con i conti, nella stessa riga del gioco per computer, a fine giornata o all'uscita.
  I salvataggi di prima valgono ancora, con il suono acceso.
- **Senza memoria per l'onda si gioca in silenzio.**

## Misure

Con Copperline, una giornata del pilota automatico: 0 quadri persi su entrambe le macchine. La riga più tarda
è 290 su 313 sull'A1200 di serie (259 in difficile) e 83 sul 68030. Le prime dieci note registrate sono
quelle dello spartito, su entrambe.

## Conseguenze

- Sull'A1200 di serie resta poco margine: prima di aggiungere altro lavoro in un quadro va liberato tempo.
- Mentre si scrive sul disco il suono tace.
