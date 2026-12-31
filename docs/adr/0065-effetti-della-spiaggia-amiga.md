# 65. Gli effetti della spiaggia sull'Amiga: mangiare, cadere in acqua, andare a letto

## Stato

Accettata. Completa il primo livello della spiaggia dell'Amiga. Aggiorna la serie degli sprite
dell'[ADR 0041](0041-animaletti-di-sunny-land.md) e i cibi dell'[ADR 0047](0047-cibi-animati-con-pixellab.md).

## Contesto

Su computer e web il cibo vola in bocca, una bolla salva chi cade, chi viene spinto lampeggia e il
dinoshark va a dormire. Sull'Amiga il cibo spariva di colpo e la giornata finiva davanti al letto.
Sull'A1200 di serie il quadro più pesante arrivava alla riga 286 su 313: prima serviva tempo.

## Decisione

- **Prima il tempo.** Cancellare un cibo prendeva 82 righe sull'A1200 di serie: ora ogni riga della
  casella è una scrittura sola da 32 bit. La luce del giorno, che ne prende 50, salta i quadri con due
  passi di gioco.
- **Il cibo si mangia a morsi**, tre, dalla parte del dinoshark: una maschera sui bitplane, senza disegni
  in più. Attorno alla bocca scoppiano sei stelline del colore del cibo, colorate al volo da un disegno
  solo. Tra i colori degli sprite il verde non c'è: i cibi verdi le hanno giallo chiaro.
- **Chi cade in una buca** alza una corona di spruzzi, sparisce sott'acqua e torna in una bolla che poi
  scoppia. Dopo una spinta il dinoshark lampeggia. I tempi sono quelli del gioco.
- **La nanna:** salta nel letto, la cuffia gli cade in testa e sogna. Gli sprite stanno sempre davanti ai
  bitplane, quindi la coperta non può coprirlo: al suo disegno mancano i punti che lei copre.
- **Un effetto prende una coppia di sprite solo se è libera.** Gli animaletti vengono prima, se no uno
  sparirebbe per un attimo.
- **Nel programma ogni sprite c'è solo girato a destra.** Quello a sinistra si ricava mentre si riempie
  la Chip: 114 KB in meno, e all'avvio 10 quadri in più sull'A1200 di serie.
- **I disegni li fa `art/effects/effects.py`**, che salva solo le parole non vuote: 6 KB.

## Misure

Copperline, `spiaggia-1` giocata dal pilota: nessun quadro perso.

| | 68030 | A1200 di serie |
|---|---|---|
| Riga più tarda, prima e dopo | 83, 61 | 286, 237 |
| Riga più tarda in difficile | 61 | 250 |
| Chip libera in partita, prima e dopo | 1338 KB, 1313 KB | 227 KB, 298 KB |
| Chip libera con la schermata iniziale, prima e dopo | | 60 KB, 131 KB |

## Conseguenze

- Il riepilogo arriva un secondo dopo: tre, invece di due, per vedere il dinoshark che dorme.
- Gli stessi effetti valgono per il bosco e la neve; gli spruzzi solo dove c'è acqua.
- I disegni di tutti i mondi stanno ancora nel programma: il prossimo passo è leggere dal disco solo
  quelli che servono.
