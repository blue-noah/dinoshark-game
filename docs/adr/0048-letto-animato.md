# 48. Il letto animato, da PixelLab e poi in vettoriale

## Stato

Accettata. Aggiorna il letto e la coperta dell'[ADR 0011](0011-animazioni.md), e per l'Amiga il letto
ridotto dall'SVG dell'[ADR 0035](0035-terra-disegnata-a-mano.md).

## Contesto

Il letto è la meta di ogni livello, ma era piccolo, fermo e più semplice di tutto il resto,
ridisegnato con PixelLab ([ADR 0042](0042-dinoshark-con-pixellab.md),
[0044](0044-animaletti-con-pixellab.md), [0047](0047-cibi-animati-con-pixellab.md)).

## Decisione

- **Un letto con la luna sulla testiera**, scelto tra 16 proposte: dice "buonanotte" anche a chi non
  sa leggere. È 48 × 48 punti, una casella e mezza, nei colori dello scenario.
- **Otto quadri, un respiro**: la coperta si gonfia, il cuscino si alza, la luna brilla.
- **Sull'Amiga** si muove sulla macchina di riferimento, come i cibi. Comincia a un byte giusto e si
  scrivono solo i byte che qualche quadro usa: niente letture e la terra vicina resta com'è. Arrivato
  al letto il dinoshark si ferma, invece di continuare a correre.
- **Nel gioco desktop e web** il disegno ricalca lo sprite, un punto sono 4 unità, con sfumature,
  legno venato e la luna che dorme. Lo genera `tools/bed_frames.py`. Le luci sono nel disegno, quindi
  niente volume calcolato.
- **Di notte** la coperta e la pediera sono disegni a parte davanti al dinoshark, che si gira verso il
  cuscino e ci appoggia il muso. La coperta respira con lui.
- **Due livelli cambiano di una casella**: in `spiaggia-1` il letto era sull'ultima colonna e lo
  schermo lo tagliava; in `spiaggia-2` una piattaforma copriva la luna. Un test controlla che in ogni
  livello il letto abbia il suo posto.

## Conseguenze

- Il letto è lo stesso su Amiga, desktop e web.
- Dieci immagini da 192 × 192 unità al posto di due più piccole: circa 5,6 MiB di memoria grafica,
  calcolati dalle dimensioni.
- Sull'A1200 di serie restano 506 KB di Chip e nessun quadro perso; il letto lì è fermo.
