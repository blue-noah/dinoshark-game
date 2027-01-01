# 74. Su Amiga una pagina di impostazioni dice che cosa si muove e quanto costa

## Stato

Accettata. Precisa gli ADR [0045](0045-macchina-di-riferimento-68030.md) e
[0064](0064-audio-amiga.md).

## Contesto

Il gioco sceglie da solo gli abbellimenti secondo la macchina: la frutta si muove solo con un 68030 e 4 MB
di Fast. Chi gioca non vede che cosa è acceso né perché, e non può provare a cambiarlo.

## Decisione

- **S** apre la pagina, dalla schermata iniziale e in partita, e il gioco intanto è fermo. S, Esc o BACK la
  chiudono. Nella schermata iniziale c'è il tasto con un ingranaggio.
- In cima dice il processore e la Fast trovati. Si accendono e si spengono frutta e letto animati, onde nelle
  buche, sole luna e stelle, nuvole. Dove non si sceglie decide la macchina, e c'è scritto AUTO;
  BEST FOR THIS AMIGA torna ad AUTO dappertutto.
- In partita mostra il lavoro medio e massimo di un quadro e i quadri persi. Il conto ricomincia quando la
  pagina si chiude, così si confronta una scelta con l'altra.
- Le scelte si salvano con i conti, solo quelle fatte: un salvataggio di prima si legge ancora.
- È uno schermo a sé, con tre bitplane e una lista del copper sua: 33 KB di Chip, presi quando si apre. La usa
  un adulto, e per questo ha delle parole.

## Conseguenze

- La frutta animata si può accendere anche sull'A1200 di serie. I disegni si leggono dal disco prima di
  giocare: accesa in partita, comincia dalla volta dopo (NEXT START).
- Con le onde ferme i colori dell'acqua si riscrivono solo se cambiano la luce o l'altezza dello schermo.
