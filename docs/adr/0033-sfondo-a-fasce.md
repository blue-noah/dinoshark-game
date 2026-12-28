# 33. Lo sfondo dell'Amiga: due playfield e fasce che scorrono

## Stato

Accettata.

## Contesto

Sull'Amiga, dietro il livello, c'era solo il cielo, una sfumatura del copper. Il gioco invece
mostra la spiaggia a piani (`parallax.rs`):

| Piano | Quanto scorre rispetto al terreno |
|---|---|
| nuvole lontane | 0,04, più il vento |
| isole | 0,1 |
| nuvole vicine | 0,16, più il vento |
| mare, riflessi e onde | 0,22 |
| dune | 0,5 |

Senza questi piani lo schermo dell'Amiga sembrava vuoto e poco rifinito.

I bitplane del livello erano sei, con 63 colori, e si leggevano a 16 bit alla volta.

## Decisione

- **I bitplane si leggono a 64 bit alla volta** (`FMODE` = `$0007`). La lettura va a blocchi da
  64 punti: sei blocchi a riga, uno prima del bordo sinistro. Lo scorrimento fine va da 0 a 63
  punti. I bitplane del livello cominciano con un margine di 64 punti e ogni loro riga è fatta di
  blocchi interi di 8 byte. Restano così liberi molti più cicli della memoria Chip per il
  processore e il copper.
- **Due playfield da quattro bitplane** (`BPLCON0` = `$0611`):

  | Playfield | Bitplane | Colori | Contenuto |
  |---|---|---|---|
  | primo | dispari | 1–15 | il livello |
  | secondo | pari | 17–31 (`PF2OF` = 4) | lo sfondo |

  Lo zero di ogni playfield è trasparente, e sotto tutti e due resta il cielo del copper. Gli
  sprite stanno davanti a tutti e due. Lo scenario passa da 63 a 15 colori: il confronto fra le due
  versioni ha mostrato poca differenza.
- **Lo sfondo lo prepara `artgen` dagli SVG dei piani del gioco.** I piani si rasterizzano a 24
  punti per casella e si sovrappongono dal più lontano, con la foschia della distanza. L'immagine è
  larga 768 punti, come le 32 caselle dei piani del gioco, e si ripete. Si riduce a 15 colori con i
  k-medi e si scrive come quattro bitplane in `background.bin`.
- **Ogni riga dello schermo scorre come il piano che ci si vede di più.** Le righe vicine dello
  stesso piano fanno una fascia, e due fasce che scorrono allo stesso modo diventano una. Le fasce
  sono quattro:

  | Fascia | Dalla riga | Scorre |
  |---|---|---|
  | nuvole lontane | 0 | 0,04, più il vento |
  | nuvole vicine e isole | 78 | 0,1 |
  | mare | 155 | 0,22 |
  | dune | 192 | 0,5 |

  Le nuvole vicine stanno nelle stesse righe delle isole e scorrono con loro, senza vento.
- **Il copper fa scorrere ogni fascia.** Nella riga prima di una fascia cambia `BPL2MOD`. Il
  puntatore dello sfondo salta così, alla fine della riga, al byte da cui legge la fascia. Nella
  prima riga della fascia `BPLCON1` prende il suo ritardo, e il modulo torna quello di sempre. Il
  ritardo del livello resta lo stesso in tutte le righe. Si scrivono due registri per fascia, invece
  degli otto dei puntatori.

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera del pilota:

| Macchina | Preparazione | Quadri | Riga più tarda del lavoro | Prima (ADR 0032) |
|---|---|---|---|---|
| A1200 di serie | 61 quadri (1,2 s) | 854, nessuno perso | 158 su 313 | 71 quadri, riga 168 |
| A1200 con 68030 | 33 quadri | 853, nessuno perso | 28 su 313 | 16 quadri, riga 28 |

- **La lettura a 64 bit da sola** porta la riga più tarda dell'A1200 di serie da 168 a 145. Lo
  sfondo la riporta a 158.
- **Programma:** passa da 121 a 200 KB: `background.bin` è grande 96 KB.
- **Memoria Chip:** i bitplane passano da 330 a 380 KB. Il livello occupa 232 KB in quattro
  bitplane, lo sfondo 152 KB.

## Conseguenze

- Dietro il livello ci sono la spiaggia del gioco e il suo effetto di profondità.
- Lo scenario ha 15 colori invece di 63. Le sfumature dei bordi si perdono un po', ma i disegni si
  leggono ancora.
- Una riga ha una velocità sola: dove due piani si sovrappongono nelle stesse righe, scorrono
  insieme.
- Lo sfondo ha una tavolozza sola, uguale per tutte le fasce. Con più colori per fascia, cambiati dal
  copper, si guadagnerebbero sfumature, al costo di altre istruzioni del copper.
- La luce del giorno e del tramonto non cambia ancora i colori dello sfondo.
