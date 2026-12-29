# 53. La terra ridisegnata da Sunny Land, e il mare al tramonto

## Stato

Accettata. Sostituisce per il gioco desktop e web i disegni della terra dell'[ADR 0018](0018-volume-e-scenario.md);
le sedici combinazioni di lati liberi, le due varianti e gli urti restano quelli.

## Contesto

Accanto alla spiaggia nuova ([ADR 0052](0052-spiaggia-vettoriale-dal-quadro.md)) la terra, bruna e
liscia con una fascia verde vivo, era rimasta indietro. Sull'Amiga la terra viene da Sunny Land
([ADR 0039](0039-caselle-da-32-con-sunny-land.md)) e funziona molto bene.

Al tramonto poi il mare diventava verde oliva: la luce moltiplica i colori, e il verde acqua per
l'arancione non può dare altro. E il nuvolone poteva coprire il sole proprio mentre scendeva.

## Decisione

- **La terra ricalca Sunny Land.** `tools/ground_tiles.py` disegna l'erba chiara che gocciola, una
  crosta di sassi in luce lungo i lati liberi e, dentro, la terra scura con i sassi che affondano.
  Il bosco e la neve hanno la stessa forma con i loro colori; la neve scende in gocce tonde.
- **Si cammina sul chiaro**: il bordo di sopra è netto, la striscia più chiara del disegno sta sotto i
  piedi e la terra più scura la stacca dallo sfondo.
- **Niente giunture**: i sassi e le gocce d'erba a cavallo tra due caselle sono gli stessi in tutte.
- **Le luci sono nel disegno**, da in alto a sinistra: niente volume calcolato.
- **Si carica la terra del posto**, e di notte anche quella del posto di domani (`ground.rs`), come i
  cibi. Prima si caricavano tutti e tre i posti all'avvio.
- **Il mare al tramonto ha un velo suo**, `sea_sunset.svg`: oro sotto l'orizzonte, poi rosa e viola.
  Compare con `daylight::sunset` e di notte se ne va. Le onde e la barchetta gli stanno davanti.
- **Al tramonto le nuvole vicine salgono** di 1,7 caselle e lasciano libero il sole. Solo nella
  spiaggia.
- Il riflesso del sole ha strisce più larghe e più fitte.

## Misure

Spiaggia 1, build web, Chrome su un Mac, primi 16 secondi:

| | Prima | Dopo |
| --- | --- | --- |
| Disegni e livelli per iniziare | 7.539 KiB, 266 file | 7.774 KiB, 203 file |
| Quadri oltre 50 ms | 7, l'ultimo a 0,7 s | 7, l'ultimo a 0,7 s |

La terra di un posto pesa circa 990 KiB invece di 160. La memoria grafica della terra, calcolata, è di
8 MiB per posto: 8 di giorno e 16 di notte, prima 24 fissi. Il velo del tramonto ne occupa 3.

## Conseguenze

- I livelli non hanno mai terra accanto a un gradino: se un giorno ne avessero, la crosta di sassi si
  fermerebbe di netto contro la casella interna.
- Le palme e le dune al tramonto prendono ancora la luce moltiplicata: le foglie virano all'oliva.
