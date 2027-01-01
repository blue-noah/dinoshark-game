# 77. Più colori su MSX2++: toni sfumati al posto delle tinte piatte

## Stato

Accettata.

## Contesto

Il V9968 mostra 256 colori insieme, scelti tra 32 768. La prima versione per MSX2++
([ADR 0076](0076-msx2-con-il-v9968.md)) prendeva i disegni dell'Amiga così com'erano, e dei 256 posti gli schermi
ne mostravano 95; adesso sono 135. Gli stessi elementi, sulle due macchine:

| | Amiga | MSX2++ prima | MSX2++ adesso |
| --- | --- | --- | --- |
| cielo, secondo l'ora | 91–153, uno a riga con il copper | 13–25, a strisce | 10–19, mescolati |
| nuvole, isole, mare e dune | 51 | 37 | circa 60 |
| terra sotto l'erba | 1 | 1 | 6 |
| blu dell'acqua delle buche | uno a riga | 4 | 10 |

Il cielo era quindi più povero che sull'Amiga, e si vedevano le strisce. Il VDP non può imitare il copper a ogni
riga: lo Z80 non farebbe altro.

## Decisione

**Le tinte piatte diventano sfumature, i contorni e i particolari restano.** Il generatore
(`msx/artgen/src/scenery.rs`) dà alle nuvole la luce in alto e l'ombra in basso, perde le colline nella foschia,
scurisce il mare verso riva e la terra verso il basso, e riprende per le buche i colori dell'Amiga.

**Tra un tono e il prossimo i punti si mescolano** in un quadrato di 4 × 4 (`shade.rs`). Il motivo si ripete
ogni 4 punti, e le caselle sono da 32: quelle uguali restano uguali, e sono sempre 64, quante ne tiene la pagina.

**Pochi toni, distanti.** A 5 bit per canale due toni troppo vicini arrotondano ognuno a modo suo e la sfumatura
vira al viola. Il cielo ne ha 20 al posto di 32, e mescolati sembrano di più.

**La foschia è nella tavolozza**, non nel disegno: le colline e il mare prendono il colore dell'orizzonte
dell'ora che è.

## Conseguenze

- Il gioco non fa niente in più: stessi punti, stesse copie, la stessa tavolozza di 768 byte.
- Dei posti dello sfondo ne restano liberi abbastanza per tre gruppi di sprite, per dare più colori ai
  personaggi e ai cibi.
- I riflessi dell'acqua stanno fermi, al contrario dell'Amiga.
