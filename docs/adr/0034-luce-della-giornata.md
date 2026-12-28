# 34. La luce della giornata sull'Amiga e una tavolozza per fascia

## Stato

Accettata.

## Contesto

Nel gioco la luce cambia con la strada fatta verso il letto (`daylight.rs`): il mattino è rosa,
poi viene il giorno, il pomeriggio dorato, il tramonto arancione e infine la notte. La luce tinge
cielo, terreno, cibi, dinoshark e piani dello sfondo, e i piani lontani prendono il colore
dell'orizzonte.

Sull'Amiga invece il cielo era fisso, a mezzogiorno. Lo sfondo a fasce ([ADR 0033](0033-sfondo-a-fasce.md))
aveva 15 colori in tutto, condivisi da nuvole, isola, mare e dune.

## Decisione

- **`artgen` calcola la luce.** Usa i colori oklch del gioco, mescolati in Oklab come nel gioco. Ne
  ricava 41 momenti (`MOMENTS`): 33 passi dal mattino al tramonto, poi 8 di notte. Ogni momento ha
  quattro colori sRGB: il cielo in cima, a metà e all'orizzonte, e la luce. Il 68020 dell'A1200 non
  ha la virgola mobile, quindi sull'Amiga si fanno solo somme, mescolanze e moltiplicazioni intere.
  Le tabelle sono copiate da `daylight.rs`. `artgen` non dipende dal gioco, perché porterebbe con sé
  Bevy.
- **Il momento segue la strada verso il letto** (`day_progress` del core). Dopo il letto la notte
  scende in 75 quadri, metà del sonno, come nel gioco.
- **Le tinte:**

  | Cosa | Colore |
  |---|---|
  | scenario, dinoshark, animaletti | colore del disegno × luce |
  | fascia dello sfondo | colore del disegno × la luce mescolata con l'orizzonte, quanto la foschia della fascia (la media dei piani dei suoi punti) |
  | cielo | dalla cima a metà (riga 93), da metà all'orizzonte (riga 155), sotto resta quello dell'orizzonte |

  L'orizzonte, alla riga 155, è `HORIZON_Y` del gioco.
- **Il cielo si riscrive in ogni riga.** La lista del copper ora cambia il colore di fondo in tutte
  le 256 righe, così la sfumatura può cambiare con la luce senza cambiare la lista.
- **Ogni fascia ha i suoi 15 colori.** `artgen` riduce ogni fascia per conto suo. Il secondo
  playfield ha due tavolozze, che le fasce usano a turno:

  | Tavolozza | `PF2OF` | Colori |
  |---|---|---|
  | prima | 4 | 17–31 |
  | seconda | 5 | 33–47 |

  All'inizio di una fascia il copper cambia `PF2OF` in `BPLCON3`. Poi carica nell'altra tavolozza,
  che la fascia di prima non usa più, i colori della fascia dopo. La carica dura più di una riga e
  ritarda di poco i colori del cielo di quelle righe: non si vede.
- **La luce cambia un pezzo per quadro.** Un cambio di luce riscrive circa 340 colori, troppo per un
  quadro dell'A1200 di serie, che legge il programma dalla memoria Chip. Si fa in nove parti, una
  per quadro: quattro quarti di cielo, scenario e dinoshark, poi una fascia alla volta. Fra un
  momento e il successivo i colori cambiano di poco e il passaggio non si vede.

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera del pilota:

| Macchina | Preparazione | Quadri | Riga più tarda del lavoro | Prima (ADR 0033) |
|---|---|---|---|---|
| A1200 di serie | 60 quadri | 855, nessuno perso | 201 su 313 | 61 quadri, riga 158 |
| A1200 con 68030 | 15 quadri | 853, nessuno perso | 35 su 313 | 33 quadri, riga 28 |

- **Riga più tarda:** sale per i quadri che cambiano un quarto di cielo.
- **Tutta la luce in un quadro solo:** l'A1200 di serie perdeva un quadro a ogni cambio, 40 in una
  giornata.

## Conseguenze

- Sull'Amiga la giornata va dal mattino alla notte come nel gioco, con lo sfondo velato
  dall'orizzonte.
- Lo sfondo ha 60 colori invece di 15. Restano sfumature a gradini dove una fascia contiene piani
  diversi, come le nuvole vicine e l'isola.
- Le tabelle della luce sono copiate dal gioco: se il gioco le cambia, va cambiato anche `artgen`.
- Il sole del gioco non c'è ancora. Gli sprite sono tutti in uso, e lo sprite 3 condivide i colori
  del dinoshark.
