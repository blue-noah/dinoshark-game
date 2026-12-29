# 32. La pixel art dell'Amiga: 24 punti per casella, sprite larghi 32

## Stato

Accettata. La misura della casella è sostituita da [0039](0039-caselle-da-32-con-sunny-land.md), la
larghezza degli sprite da [0040](0040-sprite-larghi-64.md).

## Contesto

Sull'Amiga i disegni del gioco, ridotti dagli SVG ([ADR 0029](0029-sprite-dagli-svg.md),
[0030](0030-scenario-dagli-svg.md)), erano a 16 punti per casella e non si leggevano bene:
- il contorno degli SVG, largo 5 unità su 128 per casella, diventava largo 0,6 punti e si sfaldava;
- il granchio perdeva gli occhi e il riccio diventava una macchia;
- il dinoshark era largo 21 punti.

C'era anche una differenza di inquadratura. Il gioco mostra 10 caselle in altezza (`VIEW_HEIGHT`),
mentre lo schermo PAL dell'Amiga, 256 righe a 16 punti per casella, ne mostrava 16: tutto era il 60%
più piccolo che nel gioco.

Il confronto fra 16, 24 e 32 punti per casella, con la stessa riduzione, ha dato questi risultati:
- **16 punti:** i dettagli si perdono.
- **24 punti:** il contorno resta largo un punto e tornano occhi, guance, pinne, sciarpe e corna.
- **32 punti:** si vede ancora un po' di più, ma un livello alto 9 caselle chiede 288 righe, più
  delle 256 dello schermo, e bisognerebbe scorrere anche in verticale.

## Decisione

- **24 punti per casella** (`TILE`). Si vedono 10,7 caselle in altezza, come le 10 del gioco. I
  livelli, tutti alti 9 caselle, occupano 216 righe e sopra resta più di una casella di cielo. Le
  misure sono quelle del gioco:

  | Disegno | Misura |
  |---|---|
  | dinoshark | 32 × 24 |
  | animaletti | 24 × 24 |
  | cibi | 16 × 16 (0,7 caselle) |
  | letto | 38 × 24 (1,6 caselle) |

- **Gli sprite dell'AGA larghi 32 punti** (`FMODE` = `$0004`). L'hardware li legge a parole
  lunghe: ogni parola di controllo è seguita da una parola vuota, e ogni riga ha 32 bit per il bit
  basso del colore e 32 per l'alto. Il dinoshark entra intero in una coppia agganciata, gli sprite 0
  e 1. Prima ne usava due, affiancate.
- **Due banchi di colori per gli sprite** (`BPLCON4` = `$0054`):

  | Sprite | Colori |
  |---|---|
  | dispari e coppie agganciate | da 64 a 79 |
  | pari | da 80 a 95 |

  Il dinoshark usa 65–71. Gli sprite 2, 4, 5, 6 e 7 hanno ognuno i suoi tre colori. Lo sprite 3 resta
  spento, perché i suoi colori sono quelli del dinoshark. Si vedono così fino a cinque animaletti di
  qualunque tipo; prima erano quattro, al massimo di due tipi. Nei livelli del gioco uno schermo ne
  contiene al massimo quattro o cinque.
- **Lo scenario in due versioni.** Una casella da 24 punti comincia all'inizio di una parola dei
  bitplane se è pari, a metà se è dispari. Il compilatore prepara le parole di ogni disegno per le
  due posizioni.
- **I cibi mangiati si tolgono con la loro maschera**, non cancellando la casella: una casella da
  24 punti divide le sue parole con quella accanto.
- **I dati degli sprite si copiano in memoria Chip solo quando cambiano**; altrimenti si riscrivono
  le sole parole di controllo.

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera del pilota:

| Macchina | Preparazione | Quadri | Riga più tarda del lavoro | Prima (ADR 0030) |
|---|---|---|---|---|
| A1200 di serie | 71 quadri (1,4 s) | 854, nessuno perso | 168 su 313 | 35 quadri, riga 125 |
| A1200 con 68030 | 16 quadri | 854, nessuno perso | 28 su 313 | 7 quadri, riga 21 |

- **Preparazione:** raddoppia, perché i punti dello scenario sono 2,25 volte di più.
- **Programma:** passa da 60 a 121 KB, perché le parole dello scenario sono pronte in due versioni.
- **Memoria Chip:** i bitplane passano da 224 a 330 KB.

## Conseguenze

- Sull'Amiga i disegni del gioco si leggono: il dinoshark ha occhio, guancia, pancia e pinna; gli
  animaletti hanno occhi, corna e sciarpe.
- Un animaletto in uno sprite da solo ha tre colori: alcuni perdono un dettaglio, come l'occhio del
  riccio demoniaco. Per averne di più servirebbero due sprite agganciati per animaletto, e se ne
  vedrebbero solo tre.
- La riduzione resta automatica. Il passo successivo, se serve, è ritoccare a mano i disegni ridotti:
  contorni senza doppi punti negli angoli e niente punti isolati.
