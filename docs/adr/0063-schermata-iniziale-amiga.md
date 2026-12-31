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
- **La luce si muove, i colori no.** Una luce attraversa le fasce dell'arcobaleno, il titolo e START; i
  riflessi del mare lampeggiano e sul prato si accendono i fili d'erba al vento. Facendo girare i colori
  l'arcobaleno perdeva il suo ordine, e non sembrava più un arcobaleno.
- **I cambi cadono dove non si vedono:** nel margine prima della riga; le quattro lettere di sinistra
  a metà della riga prima, quando il pennello le ha già passate.
- **Tutto a punti netti, senza antialias.** Il fondale è quello di PixelLab, punto per punto. Le lettere
  hanno scheletro, misure e colori di quelle per computer (ADR 0062), ridisegnate alla risoluzione
  dell'Amiga: alone, contorno unico, spessore e filo di luce.
- **Le lettere ondeggiano di due punti, e si disegnano solo le differenze.** L'interno lo colora il copper:
  spostando una lettera cambiano solo i bordi. `letters.bin` ha, per ogni lettera e ogni passo, le parole
  da cambiare con uno xor, che vale per salire e per scendere. A ogni quadro si sposta al massimo una
  lettera, dall'alto in basso, davanti al pennello. Quadri interi già pronti, a 20 KB l'uno, non
  entravano nella Chip dell'A1200 di serie; il blitter avrebbe ridisegnato anche ciò che non cambia.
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
| Quadri persi su 1000 | 0 | 6, mentre si prepara il livello |
| Riga più tarda | 77 | 293 |
| Schermata visibile dopo, in quadri | 13 | 45 |
| Livello pronto al quadro | 46 | 467 |
| Lettera spostata entro la riga | 29 | 118 |

Da START al gioco, sull'A1200 di serie: 36 quadri, quanto il salto, se il livello è pronto; 166 premendo
appena compare la schermata; 116 cambiando difficoltà subito prima.

Sullo schermo ci sono circa 450 colori insieme, contati su una schermata dell'emulatore.

Riscrivere tutti i colori a ogni quadro costava 28 ms sull'A1200 di serie: adesso delle lettere si
toccano solo le righe con il riflesso, e lì mare e START si aggiornano un quadro ciascuno.

Il disegno pesa 86 KB nel programma, i passi delle lettere 56. Sull'A1200 di serie, che ha solo Chip, durante il gioco ne restano
227 KB invece di 416, suono compreso. I quadri persi nella giornata del pilota restano zero; la riga più tarda è 290,
con il suono (ADR 0064). Con la schermata e il livello insieme ne restano 60 KB.

## Conseguenze

- Lo schermo è nero solo all'avvio, meno di un secondo sull'A1200 di serie.
- Il disegno si può comprimere o liberare quando si comincia a giocare, se servirà Chip.
