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
- **Contorni netti, e un passo solo di antialias.** `art/pixellab/title/title.py` parte dalle lettere
  di PixelLab, le rende lisce e calcola contorno e smusso a otto volte la risoluzione; poi ogni punto
  prende un colore solo. Di misto c'è un passo, tra l'interno delle lettere e il contorno. Con
  l'antialias ovunque, fondale compreso, la schermata sembrava sfocata accanto al resto del gioco.
- **Niente HAM8.** Ogni punto dipende da quello alla sua sinistra: con i colori che cambiano la riga
  si sporcherebbe.
- **Dinoshark, granchio, barca e scintille sono sprite**, quattro coppie agganciate.
- **Le parole sono in inglese**, START e EASY, NORMAL, HARD: il gioco è per tutto il mondo.
- **Si parte da EASY**, con il fuoco, la barra o su. Destra e sinistra cambiano la difficoltà.
- **Il livello si prepara dietro la schermata,** a pezzi, nel tempo che avanza di ogni quadro. Poi il
  copper passa da una lista all'altra: lo schermo non diventa mai nero. La schermata restituisce la sua
  memoria quando si vede il livello. Cambiando difficoltà il livello si ridipinge.
- **Se si preme START prima che il livello sia pronto,** i colori si fermano e il dinoshark, dopo il
  salto, aspetta respirando.
- **Senza parole sulla riga di comando parte la schermata.** `gioca` la salta, `prova` fa giocare il
  pilota, `schermata` la mostra per venti secondi; `facile` e `difficile` valgono per le prime due.

## Misure

Copperline, venti secondi di schermata. La riga più tarda è su 313.

| | 68030 con 4 MB di Fast | A1200 di serie |
| --- | --- | --- |
| Quadri persi su 1000 | 0 | 7, mentre si prepara il livello |
| Riga più tarda, senza contare il livello | 48 | 174 |
| Schermata visibile dopo, in quadri | 13 | 46 |
| Livello pronto al quadro | 42 | 298 |

Da START al gioco, sull'A1200 di serie: 36 quadri, quanto il salto, se il livello è pronto; 158 premendo
appena compare la schermata; 111 cambiando difficoltà subito prima.

Sullo schermo ci sono circa 800 colori insieme, contati su una schermata dell'emulatore.

Riscrivere tutti i colori a ogni quadro costava 28 ms sull'A1200 di serie: adesso delle lettere si
toccano solo le righe con il riflesso, e lì mare e START si aggiornano un quadro ciascuno.

Il disegno pesa 86 KB nel programma. Sull'A1200 di serie, che ha solo Chip, durante il gioco ne restano
303 KB invece di 416. I quadri persi nella giornata del pilota restano zero; la riga più tarda è 290,
con il suono (ADR 0064). Con la schermata e il livello insieme ne restano 120 KB.

## Conseguenze

- Lo schermo è nero solo all'avvio, meno di un secondo sull'A1200 di serie.
- Il disegno si può comprimere o liberare quando si comincia a giocare, se servirà Chip.
