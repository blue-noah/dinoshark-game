# 30. Le caselle e i cibi dell'Amiga dagli SVG del gioco, in 64 colori

## Stato

Accettata.

## Contesto

Dopo gli sprite ([ADR 0029](0029-sprite-dagli-svg.md)), sull'Amiga restavano fatti a mano le
caselle e i cibi: una terra, un'erba, un ponte, un letto e una mela uguale per tutti i cibi, in
quattro bitplane da 16 colori. Nel gioco invece ogni mondo ha 16 caselle di terra, scelte da quali
lati sono liberi, il ponte arcobaleno ha i suoi capi, il letto è largo 1,6 caselle e i cibi sono 31,
ognuno con il suo disegno. Solo i cibi dichiarano 95 colori.

## Decisione

- **Sei bitplane, 64 colori veri.** Con `KILLEHB` in `BPLCON2` l'AGA non fa l'Extra Half-Brite e
  mostra 64 colori. Gli sprite passano al banco da 64 a 79 (`BPLCON4` = `$0044`), sopra i
  bitplane: il dinoshark usa 65–71, gli animaletti 73–75 e 77–79. Il copper sceglie il banco dei
  colori sopra il 31 con i bit alti di `BPLCON3`.
- **`artgen` riduce lo scenario**: le 16 caselle di terra della spiaggia, il ponte e il suo capo, il
  letto (26 × 16 punti) e i 31 cibi (11 × 11, 0,7 caselle come nel gioco). Ogni disegno prende i
  colori del suo SVG come per gli sprite; poi i colori di tutti i disegni si fondono fino a 63,
  togliendo ogni volta quello che costa meno passare al più vicino, contando i suoi punti. Lo 0
  resta il cielo.
- **La casella di terra si sceglie come nel gioco**: dai lati liberi, sopra, a destra, sotto e a
  sinistra. Fuori dal livello, ai lati, il mondo continua e sotto c'è altra terra. Il ponte ha la
  nuvola ai capi, girata alla fine; il letto è centrato sulla sua casella; i cibi al centro della
  loro.
- **Le parole dei bitplane le calcola il compilatore.** Una `const fn` trasforma ogni disegno a
  caratteri in parole pronte, una maschera e sei piani per ogni parola da 16 punti, già spostate
  dove cadono nei bitplane. Sull'Amiga disegnare una casella è copiare 16 parole per piano. Lo
  stesso vale per i dati degli sprite.

## Perché il compilatore

Disegnare il livello punto per punto all'avvio costava 339 quadri, quasi 7 secondi, sull'A1200 di
serie: circa 100 µs per punto per 42 700 punti. Lì codice, pila e dati stanno tutti in memoria
Chip, lenta, e ogni punto costava una sessantina di istruzioni. Una tabella per i simboli ha
portato a 150 quadri; spegnere prima lo schermo del sistema, che ruba cicli al bus, non ha cambiato
quasi nulla. Con le parole pronte il livello si prepara in 35 quadri.

## Misure

Copperline 1.4.0 con la ROM AROS, il 28 dicembre 2026, la giornata intera fino al letto:

| Macchina | Preparazione | Quadri | Riga più tarda del lavoro | Prima (ADR 0029) |
|---|---|---|---|---|
| A1200 di serie | 35 quadri (0,7 s) | 854, nessuno perso | 125 su 313 | 102 |
| A1200 con 68030 | 7 quadri | 854, nessuno perso | 21 su 313 | 20 |

Sull'A1200 di serie il quadro più pesante cresce un po': sei bitplane lasciano al processore meno
cicli della memoria Chip mentre lo schermo si disegna. Il programma passa da 43 a 60 KB, i
bitplane in Chip da 150 a 224 KB.

## Conseguenze

- Sull'Amiga la spiaggia è quella del gioco: caselle, ponte, letto e cibi.
- Mancano la parallasse del fondo (dune, mare, isole, nuvole) e il volume con cui il gioco
  illumina i bordi dei disegni.
- I 63 colori sono condivisi da tutto lo scenario della spiaggia: un mondo nuovo, con le sue
  caselle, ne vorrà una tavolozza sua, da cambiare con il copper.
