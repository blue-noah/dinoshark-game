# 84. Il sole sorride, e il cielo cambia luce tutto insieme

## Stato

Accettata. Cambia il sole dell'[ADR 0071](0071-sole-luna-stelle-amiga.md) su Amiga e MSX2++.

## Contesto

Il sole era un cerchio con un alone pallido, mezzo sole e mezzo cielo: di giorno si confondeva con le nuvole, e non aveva
niente del resto dei disegni. Sull'Amiga ha due colori soli e 32 punti di lato, perché sta nei bitplane dello sfondo.

Guardando le proposte nel gioco si vedeva anche un altro difetto: sull'A1200 la luce nuova arrivava al cielo un quarto
alla volta, e per qualche quadro restava uno scalino orizzontale.

## Decisione

- **Un sole che sorride**, scelto tra 64 proposte di PixelLab provate nel gioco, parente di quello del riepilogo della
  sera. Il viso è ridisegnato a mano, più grande.
- **I raggi hanno un colore loro**, `rays`: ambra di giorno, arancione la sera, rosso al tramonto. Servono anche per
  occhi e sorriso, quindi i colori restano due.
- **Il cielo nuovo si prepara da parte**, un quarto per quadro, e poi si copia nella lista del copper tutto insieme.

## Conseguenze

- Amiga e MSX2++ leggono lo stesso disegno. Le versioni per computer e web ne hanno la versione
  vettoriale, disegnata da `tools/sun_art.py`.
- Sull'A1200 di serie il lavoro resta al 32% in media e al 71% nel quadro più pesante.
