# 61. L'acqua nelle buche dell'Amiga, e i ponti per il gioco più facile

## Stato

Accettata. La scelta della difficoltà nel gioco è ancora da fare.

## Contesto

Sull'Amiga le buche erano trasparenti: dietro si vedeva la sabbia delle dune, che sembrava terreno su
cui camminare. E per i bambini più piccoli serve un gioco in cui nelle buche non si cade.

## Decisione

- **Le buche della spiaggia sono piene d'acqua:** schiuma in cima, blu con i riflessi, buio sul fondo.
  Il blu è quello dello scenario e non si confonde con il mare verde. Si disegna una volta sola con il
  livello, prima dei ponti, che ci passano sopra.
- **Il core sa dove sono le buche** (`Level::pits`): colonne vicine senza terra sul fondo, con la cima
  alla pari con la sponda più bassa.
- **Nel gioco più facile ogni buca è chiusa da un ponte arcobaleno** (`Level::bridge_pits`), alla pari
  con le sponde. È una trasformazione del livello, non altri quindici file: vale per tutti i livelli,
  anche quelli che verranno, e per tutte le versioni del gioco.
- **Sull'Amiga per ora si prova da riga di comando**, con la parola `facile`.

## Misure

Copperline, `spiaggia-1` giocata dal pilota: nessun quadro perso e la riga più tarda è come prima,
73 sul 68030 e 242 sull'A1200 di serie, su 313. Sull'A1200 di serie restano 416 KB di Chip, 23 in meno.

## Conseguenze

- Una prova controlla che con i ponti ogni livello si possa finire e che nessuna buca resti aperta.
- Bosco e neve avranno la loro acqua, o altro, quando arriveranno sull'Amiga.
- Su desktop e web le buche restano come sono.
