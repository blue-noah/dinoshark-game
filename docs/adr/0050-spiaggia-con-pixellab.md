# 50. Lo sfondo della spiaggia dell'Amiga da PixelLab

## Stato

Accettata. Dell'[ADR 0033](0033-sfondo-a-fasce.md) restano i due playfield e le fasce; cambia da
dove arrivano i disegni, e le fasce hanno altre righe. Sostituisce per la spiaggia le nuvole e le isole
ridotte a toni piatti dell'[ADR 0036](0036-nuvole-e-isole-a-toni-piatti.md).

## Contesto

Terra, personaggi, cibi e letto dell'Amiga sono pixel art. Lo sfondo era l'ultima cosa ricavata dagli
SVG, e accanto al resto si vedeva.

## Decisione

- **Il quadro lo genera PixelLab**, con una schermata del gioco come riferimento di stile, e lo divide
  in strati larghi 512 punti che si ripetono senza giunture.
- **Gli strati si ricompongono in quattro piani**, uno per fascia, con `art/pixellab/beach/planes.py`:
  nuvole alte, colline con il nuvolone e il faro, mare con la barca, dune.
- **Il cielo resta quello del copper**, che cambia dal mattino alla notte.
- **Niente palme.** Attraversano tre fasce che scorrono a velocità diverse e si spezzerebbero.
- **Dalla cima delle dune in giù il mare scorre con loro.** La cresta resta intera; il confine tra le
  due velocità cade su un tratto di mare senza riflessi e non si nota.

## Misure

Spiaggia 1, in Copperline:

| Macchina | Riga più tarda, su 312 | Quadri persi |
| --- | --- | --- |
| 68030 con 4 MB di Fast | 73 | 0 |
| A1200 di serie | 239 | 0 |

Lo sfondo è largo 512 punti invece di 768: 32 KB in meno nel programma e 32 KB in meno di Chip per i
bitplane.

## Conseguenze

- Il disegno si ripete più spesso, ogni 16 caselle.
- Il desktop e il web hanno ancora lo sfondo vettoriale di prima.
- Il bosco e la neve non ci sono ancora sull'Amiga; si possono fare allo stesso modo.
