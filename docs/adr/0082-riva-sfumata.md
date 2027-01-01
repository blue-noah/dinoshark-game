# 82. La riva della spiaggia è un passaggio, non un contorno

## Stato

Accettata. Cambia, per la sola riva, l'[ADR 0069](0069-contrasto-locale-amiga.md).

## Contesto

Su Amiga e su MSX2++ la spiaggia era seghettata. La cresta della sabbia scende di un punto ogni tanto, e da
vicino è una scala. La riga bianca e la fascia scura messe lungo la riva per staccarla dal mare ricalcavano ogni
gradino, così si vedeva tre volte. Nel quadro di partenza la riva era sfumata, ma dividendolo in piani si era persa.

## Decisione

- **La cresta si liscia** con una media dei punti vicini, e la linea che ne esce cade in mezzo ai punti.
- **Ogni punto prende un tono secondo quanto dista dalla linea vera:** cinque toni tra l'acqua e la sabbia, il
  più chiaro è la schiuma. Un gradino diventa un cambio di tono leggero.
- Lo fa `planes.py`, quando prepara i piani: Amiga e MSX2++ leggono lo stesso disegno.

## Conseguenze

- Nessun costo mentre si gioca: sull'A1200 di serie il lavoro resta al 40% in media e al 90% nel quadro più
  pesante.
- I toni nuovi stanno nei 15 colori della fascia.
- La riva si stacca dal mare con la schiuma, non più con un bordo scuro.
