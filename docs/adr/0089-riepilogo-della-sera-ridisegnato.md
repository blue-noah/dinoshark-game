# 89. Il riepilogo della sera nello stile degli altri disegni

## Stato

Accettata. Completa gli ADR [0055](0055-riepilogo-della-sera.md) e [0057](0057-riepilogo-della-sera-amiga.md).

## Contesto

Dopo il sole, la luna e gli effetti, nel riepilogo restavano i disegni di prima: un sole diverso da quello del cielo,
un cesto e un cuore fatti a mano. Accanto ai cibi e agli animaletti di PixelLab si vedeva.

## Decisione

- **Il cesto e il cuore vengono da PixelLab**, con i cibi e l'angioletto del gioco come riferimento: 64 proposte per il
  cesto e 16 per il cuore, scelte da chi ha chiesto il gioco. Il cuore ride e ha l'aureola degli animaletti tornati
  buoni: dice da solo che cosa conta quel numero.
- **Il sole del cartello è quello del cielo**, e fa capolino fin sotto il sorriso.
- **Su Amiga** il cuore occupa tutte le 32 righe utili del cartello; per starci l'aureola si avvicina di due punti.
  `recap.py`, accanto ai disegni originali, scrive le righe in `board.rs`.
- **Su MSX** cambiano il cesto e il cuore, anche quello che sale da un animaletto quando torna buono.
- **Su computer e web** gli stessi disegni, in vettoriale: `tools/scoreboard.py` per cesto e cuore, `tools/sun_art.py`
  per il sole. Il cuore passa dal rosa al rosso. Si vedono anche nella mappa.

## Conseguenze

- Sull'A1200 di serie il quadro più pesante passa da 73% a 75%, perché il cuore è più alto; il lavoro medio resta 35% e
  non si perde nessun quadro.
