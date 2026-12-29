# 40. Gli sprite dell'Amiga larghi 64 punti

## Stato

Accettata. Sostituisce la larghezza degli sprite dell'[ADR 0032](0032-pixel-art-24-punti.md).

## Contesto

Con le caselle da 32 punti ([ADR 0039](0039-caselle-da-32-con-sunny-land.md)) un personaggio alto
circa una casella è largo più di 32 punti: il dinoshark, lungo, arriva a 43 punti o più. Gli sprite
dell'AGA si leggono a 16, 32 o 64 bit per riga, e la larghezza segue: con 32 punti il dinoshark non
ci sta.

## Decisione

- **`FMODE` = `$000F`**: i bitplane letti a 64 bit come prima, e gli sprite letti a 64 bit (`SPR32`
  e `SPAGEM`), larghi 64 punti.
- **I dati di uno sprite** (`sprite.rs`) diventano: la parola di posizione e quella di controllo,
  ognuna seguita da tre parole vuote; per ogni riga i 64 bit bassi e i 64 alti del colore; otto
  parole a zero in fondo. Il blocco resta allineato a 8 byte, come lo dà `AllocMem`.
- **I disegni di adesso**, larghi 32 e 24 punti, stanno a sinistra nello sprite e si girano sulla
  loro larghezza; il dinoshark si centra sulla larghezza del suo disegno.

## Conseguenze

- Il dinoshark e gli animaletti si possono ridisegnare fino a 64 punti di larghezza, con gli stessi
  colori di prima: 3 per sprite, 15 per la coppia agganciata del dinoshark.
- Le righe degli sprite in Chip raddoppiano: si copiano solo quando cambia il disegno, e i tempi
  restano 280 righe sull'A1200 senza espansioni e passano da 59 a 61 con il 68030.
- Gli otto sprite restano visibili con la lettura dei bitplane da `DDFSTRT` = `$18`: Copperline
  mostra il dinoshark e gli animaletti come prima.
