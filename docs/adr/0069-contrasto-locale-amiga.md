# 69. Sull'Amiga un filo di contrasto stacca i piani

## Stato

Accettata. Ritocca i disegni dell'[ADR 0039](0039-caselle-da-32-con-sunny-land.md), dell'[ADR 0042](0042-dinoshark-con-pixellab.md)
e dell'[ADR 0050](0050-spiaggia-con-pixellab.md).

## Contesto

Con 320 × 256 punti e 15 colori per fascia, sabbia e mare, colline ed erba finivano una sull'altra con
colori vicini. L'occhio dà più peso ai bordi che alle zone piene: un po' di contrasto in più solo lì fa
sembrare l'immagine più definita, senza altri colori né altro lavoro per la macchina.

## Decisione

- **Riva:** un punto di crema sulla cresta della sabbia e due di mare più scuro accanto.
- **Colline:** il bordo di quella vicina è più scuro, quello di quella dietro più chiaro.
- **Erba:** la prima riga del terreno è il verde un tono più scuro, un contorno colorato.
- **Dinoshark:** le branchie sono blu, non del colore del contorno.
- **I ritocchi stanno nei sorgenti:** `planes.py` per lo sfondo, `ground.rs` di `artgen` per l'erba, il
  foglio `dinoshark.png` per le branchie. `make art` li rifà.

## Alternative scartate

- **Schiarire da programma tutte le linee interne dei personaggi:** toccava anche bocche, contorni degli
  occhi e stacchi tra le parti, che devono restare decisi.
- **Luce e anti-alias dentro i personaggi, da programma:** a questa misura sembrano macchie.

## Conseguenze

- Al tramonto il bordo delle colline si vede poco; la riva si vede sempre.
- Le due creme delle conchiglie sulla spiaggia sono diventate una, per restare in 15 colori.
