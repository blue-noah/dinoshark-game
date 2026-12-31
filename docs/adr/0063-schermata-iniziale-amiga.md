# 63. La schermata iniziale dell'Amiga: 256 colori, e il copper per averne di più

## Stato

Accettata. Porta sull'Amiga la schermata dell'ADR 0062. Musica, suoni e l'icona per spegnerli sono
ancora da fare.

## Contesto

È una schermata sola, senza scorrimento: può usare tutto quello che un A1200 ha, molto più del gioco.
Deve però girare anche su quello di serie, e lasciare spazio all'audio.

## Decisione

- **Otto bitplane, un playfield, e il copper che cambia i colori a ogni riga.** I posti da 0 a 31 sono
  vivi: cielo, interno delle nove lettere, toni del mare e START hanno un colore diverso per riga.
- **I colori girano.** Arcobaleno, riflessi del mare e prato hanno i punti fermi e la tavolozza che
  scorre; sulle lettere e su START passa un riflesso.
- **I cambi cadono dove non si vedono:** nel margine prima della riga; le quattro lettere di sinistra
  a metà della riga prima, quando il pennello le ha già passate.
- **L'antialias sta nel disegno.** `art/pixellab/title/title.py` parte dalle lettere di PixelLab, le
  rende lisce e calcola contorno, smusso e bordi a otto volte la risoluzione. I punti misti usano 142
  colori fermi. I bordi non seguono il riflesso, ma tra loro e l'interno c'è lo smusso, che è fermo
  anche lui.
- **Niente HAM8.** Ogni punto dipende da quello alla sua sinistra: con i colori che cambiano la riga
  si sporcherebbe.
- **Dinoshark, granchio, barca e scintille sono sprite**, quattro coppie agganciate.
- **Le parole sono in inglese**, START e EASY, NORMAL, HARD: il gioco è per tutto il mondo.
- **Si parte da EASY**, con il fuoco, la barra o su. Destra e sinistra cambiano la difficoltà.
- **Senza parole sulla riga di comando parte la schermata.** `gioca` la salta, `prova` fa giocare il
  pilota, `schermata` la mostra per venti secondi; `facile` e `difficile` valgono per le prime due.

## Misure

Copperline, venti secondi di schermata. La riga più tarda è su 313.

| | 68030 con 4 MB di Fast | A1200 di serie |
| --- | --- | --- |
| Quadri persi | 0 | 0 |
| Riga più tarda | 94 | 163 |
| Preparazione, in quadri | 7 | 37 |

Sullo schermo ci sono circa 800 colori insieme, contati su una schermata dell'emulatore.

Riscrivere tutti i colori a ogni quadro costava 28 ms sull'A1200 di serie: adesso delle lettere si
toccano solo le righe con il riflesso, e lì mare e START si aggiornano un quadro ciascuno.

Il disegno pesa 86 KB nel programma. Sull'A1200 di serie, che ha solo Chip, durante il gioco ne restano
303 KB invece di 416. I quadri persi nella giornata del pilota restano zero; la riga più tarda è 271
in normale e 248 in difficile.

## Conseguenze

- Tra la schermata e il gioco lo schermo è nero per il tempo di preparare il livello.
- Il disegno si può comprimere o liberare quando si comincia a giocare, se servirà Chip.
