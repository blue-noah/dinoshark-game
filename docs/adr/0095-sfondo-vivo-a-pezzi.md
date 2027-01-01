# 95. Alberi, erba e fumo a pezzi: nello sfondo si muovono rami e foglie

## Stato

Accettata. Sostituisce il modo di muovere gli alberi dell'[ADR 0018](0018-volume-e-scenario.md); estende
l'[ADR 0052](0052-spiaggia-vettoriale-dal-quadro.md) e l'[ADR 0056](0056-bosco-e-neve-vettoriali.md).

## Contesto

Ogni albero del gioco desktop e web era un tronco con sopra la chioma, un disegno solo che ruotava avanti e
indietro. Sembrava un cartone appeso a un filo: un albero vero si muove dalle foglie, non dal centro. Erba,
fiori, fumo del camino e riflessi del laghetto erano fermi, dipinti nei piani.

## Decisione

- **Ogni disegno è smontato in pezzi con il loro perno** (`tools/rig.py`), e un pezzo può stare attaccato a un
  altro. Una palma ha otto fronde in quattro tratti, così l'onda corre dal centro alla punta, e qualche
  fogliolina staccata che trema. La quercia ha tre rami che portano le nuvole di foglie, e foglie sole sul
  bordo. L'abete ha un pezzo per ramo.
- **Un vento solo, che attraversa il piano**: una raffica ogni 9 secondi va da sinistra a destra e piega una
  pianta dopo l'altra. Tra una raffica e l'altra resta un dondolio piccolo. Le raffiche si ripetono con il
  piano, così le sue copie combaciano.
- **Lo stesso meccanismo muove anche il resto** (`living.rs`): erba, fiori, erba secca, ciuffi del primo piano,
  sciarpa dei pupazzi, barchetta, fumo del camino, riflessi del laghetto, neve che cade dai rami, stella degli
  abeti. Di nuovo ci sono i gabbiani al mare, le farfalle nel bosco di giorno e le lucciole di notte. Anche
  palme e felci della schermata iniziale sono fatte così.
- **I pezzi di un disegno stanno su un foglio solo**, così la scheda grafica li disegna insieme.
- **Niente numeri da copiare**: `tools/living_art.py` scrive i fogli in `assets/art/living/` e la tabella dei
  pezzi, dei perni e dei posti in `living/drawn.rs`. Alberi e ombre usano gli stessi numeri.

Scartato: deformare il disegno intero con uno shader. Muove i pixel, non le foglie, e sembra acqua.

## Misure

Build web, Chrome su un Mac, finestra da 2940 × 1390 punti: 60 quadri al secondo nella schermata iniziale e
sulla spiaggia, nessun quadro oltre 20 ms in 10 secondi. Gli undici fogli pesano 1.487 KiB, di cui 472 per la
schermata iniziale; per ogni posto se ne scaricano da 312 a 353.

Da provare ancora su un telefono.

## Conseguenze

- Spostare un albero si fa solo in `tools/`, poi si rilanciano `living_art.py` e lo script dei piani.
- Amiga e MSX non cambiano.
