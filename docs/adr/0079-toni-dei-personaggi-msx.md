# 79. Su MSX2++ i personaggi e i cibi hanno più toni

## Stato

Accettata.

## Contesto

Gli sprite del V9968 hanno 15 colori per gruppo, e i gruppi sono 16. La versione per MSX2++ prendeva i disegni
dell'Amiga con i loro due gruppi: uno per il dinoshark e tutti gli animaletti, uno per i cibi, il letto e la terra.
Ogni figura aveva quindi poche tinte piatte: 7 colori il dinoshark, 5 la melanzana.

## Decisione

**I toni li aggiunge il generatore** (`msx/artgen/src/tones.rs`), senza ridisegnare: ogni tinta piatta diventa una
scala di tre o cinque toni, con la luce in alto a sinistra, calda, e l'ombra fredda. Le forme, i contorni e le
animazioni sono quelli scelti, e l'Amiga non cambia.

**Niente dithering:** su figure così piccole i punti sembrano sporco.

**I gruppi di colori** dopo lo sfondo, che ha i primi nove:

| Gruppo | Di chi è |
| --- | --- |
| 9 | il dinoshark |
| 10 e 11 | i cibi del livello: il generatore li divide da sé, dove si perde meno |
| 12 | le scritte, che la luce non tinge |
| 13 | il sole, la luna e gli animaletti demoniaci, nei 13 posti che restavano liberi |
| 14 | lo scenario e il letto |
| 15 | gli animaletti buoni |

## Conseguenze

- Gli sprite sono gli stessi, nello stesso numero, e il gioco ha la stessa velocità.
- Con altri cibi o altri animaletti i colori si rifanno da soli, ma più sono e meno toni ha ognuno.
- Lo sfondo non può superare 115 colori: adesso ne ha 111.
