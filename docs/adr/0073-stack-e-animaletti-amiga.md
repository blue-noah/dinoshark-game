# 73. Su Amiga lo stack è nostro e si vedono gli animaletti più vicini

## Stato

Accettata. Precisa gli ADR [0041](0041-animaletti-di-sunny-land.md) e
[0072](0072-quadro-intero-amiga.md).

## Contesto

Gli sprite bastano per tre animaletti. Si prendevano i primi tre in ordine di livello: uno quasi tutto
fuori dallo schermo poteva togliere il posto a uno in piena vista, che ricompariva spostandosi di poco.
Chi usciva dall'alto, o cadeva in fondo, spariva di colpo.

Cercando la causa è venuto fuori che il programma usava 16 240 byte di stack sui 16 384 chiesti a chi lo
lancia. Con pochi byte in più scriveva sopra altra memoria, senza dirlo. Su un Amiga vero lo stack dipende
da come si avvia il programma: spesso è di 4 KB.

## Decisione

- Se gli animaletti in vista sono più di tre si mostrano **i più vicini al dinoshark**. Chi è già uscito
  dall'alto o dal basso non conta.
- Uno sprite che comincia troppo in alto parte da una riga più giù: le parole di controllo coprono per un
  quadro la riga prima, che non si vede. In basso lo sprite finisce con lo schermo.
- All'avvio il programma prende **48 KB di stack suoi**, con `StackSwap` di exec.library, e li restituisce
  alla fine. Nelle righe finali scrive quanti ne ha usati.

## Conseguenze

- In partite a caso nel livello facile gli animaletti in vista sono quattro nello 0,5% dei quadri: il
  quarto, il più lontano, resta fuori in piena vista nello 0,3%. Per mostrarlo bisognerebbe riusare uno
  sprite a due altezze diverse.
- Il gioco parte anche con 4 KB di stack. Sull'A1200 di serie costa 48 KB di Chip, su circa 400 liberi.
