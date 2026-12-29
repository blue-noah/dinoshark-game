# 38. Il dinoshark dell'Amiga disegnato a mano

## Stato

Sostituita dall'[ADR 0042](0042-dinoshark-con-pixellab.md).

## Contesto

Il dinoshark dell'Amiga si riduceva dagli otto SVG delle pose del gioco
([ADR 0032](0032-pixel-art-24-punti.md)). A 32 × 24 punti la riduzione dava un disegno diverso per
ogni posa, anche dove il corpo non si muove, contro la [guida alla pixel art](../guida-pixel-art.md)
(sezioni 12 e 13):

- l'occhio era piccolo e storto, con il contorno doppio;
- un punto solo sporgeva in cima alla testa, e la branchia lasciava un punto bianco;
- nel passo le zampe erano grumi che cambiavano forma da un quadro all'altro;
- il corpo tremava tra le pose, perché ogni riduzione arrotondava in modo suo.

## Decisione

- **Un corpo solo, ripulito a mano** in `artgen/src/dinoshark.rs` (`BODY`), con i sette colori di
  prima: l'occhio rotondo di 7 punti con la pupilla e il riflesso, la guancia, la bocca, la pinna e
  una branchia.
- **Le zampe si disegnano per ogni posa** (`POSES`), larghe 4 punti con il piede piatto:
  - le lontane nel colore d'ombra, dietro il corpo; le vicine nel colore del corpo, davanti;
  - vanno a coppie in diagonale, e nel passo le due coppie si scambiano;
  - una zampa che va avanti o indietro è una diagonale a tratti di un punto.
- **Il corpo sale e scende** con la posa: un punto giù nel respiro, uno su nei quadri di passaggio
  del passo e nella caduta, due nel salto, con le zampe raccolte.
- **I test usano i controlli di `lint.rs`** ([ADR 0037](0037-animaletti-disegnati-a-mano.md)):
  nessun punto solo, contorno tutt'intorno, i piedi a terra tranne che nel salto, le pose tutte
  diverse.

## Conseguenze

- Nel passo si muovono solo le zampe e il corpo di un punto: l'animazione non trema più.
- I tempi non cambiano: 277 righe sull'A1200 senza espansioni, 52 con il 68030.
- Se il gioco cambia gli SVG del dinoshark, l'Amiga non li segue più: si ridisegna in
  `dinoshark.rs`.
