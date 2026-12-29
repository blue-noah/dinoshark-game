# 57. Il riepilogo della sera sull'Amiga, e i conti su disco

## Stato

Accettata. Porta sull'Amiga l'[ADR 0055](0055-riepilogo-della-sera.md).

## Contesto

Sull'Amiga la partita finiva tre secondi dopo il letto: niente riepilogo, niente giornata dopo, niente
da ricordare. L'A1200 di serie ha solo Chip, e in un quadro ha poche righe libere: il riepilogo non può
costare quadri persi.

## Decisione

- **Un secondo schermo al posto del livello.** Il riepilogo ha i suoi quattro bitplane da 320 × 256
  punti, 56 KB di Chip. Si dipingono un pezzo per quadro mentre il dinoshark si addormenta, quando non
  li vede nessuno; poi il copper li punta al posto di quelli del livello. Dietro resta lo sfondo di
  notte.
- **I colori sono quelli dello scenario**, senza la luce della notte. I cibi sono quelli del livello,
  fermi; gli animaletti buoni sono sprite e si muovono. Senza niente da contare c'è il dinoshark.
- **Cifre, cartelli, sole, cesto, cuore e stella** sono pixel art fatta a mano, in
  `beach/src/art/board.rs`.
- **C'è posto per 18 cibi diversi e tre specie**, le coppie di sprite libere. Il livello di oggi ne ha
  meno, e una prova lo controlla. Gli altri contano solo nei totali.
- **Il fuoco** (o su, o la barra) mostra subito tutto, un pezzo per quadro, poi fa proseguire. Conta
  solo una pressione nuova, non prima di due secondi e mezzo dal letto, e non nei sette decimi dopo che
  si vede tutto. Senza pressioni si va avanti dopo quattro secondi.
- **Dopo viene un'altra giornata**, nello stesso livello: dietro ai cartelli fa l'alba e tornano i
  cibi. Il pilota automatico da solo si ferma invece dopo una giornata, come prima.
- **L'arena restituisce la memoria in qualunque ordine la si liberi.** Prima tornava indietro solo
  l'ultimo blocco, e ogni giornata ne avrebbe consumata altra. Costa 8 byte a blocco.

**I conti stanno in `dinoshark.save`, accanto al programma** (`PROGDIR:`), con il testo di `Tally` e la
stessa prima riga del gioco.

- Si leggono prima di prendere lo schermo, e si scrivono ogni sera quando si vede tutto. Il disco ha
  bisogno degli altri processi: per quel momento si toglie `Forbid`, e poi si riavvia la nostra lista
  del copper, se qualcuno l'ha cambiata.
- Si scrive un file nuovo, che poi prende il posto del vecchio. Se la corrente manca a metà, uno dei due
  è intero.
- Le domande del sistema ("inserire il disco") sono spente (`pr_WindowPtr`): se il disco manca o è
  protetto il salvataggio fallisce, e i conti restano in memoria per tutta la partita.
- Il pilota automatico non salva.

**Senza 56 KB di Chip liberi** il riepilogo non c'è: si dorme tre secondi, e i conti si tengono lo
stesso.

## Misure

Copperline, il primo livello giocato dal pilota. La riga più tarda è su 313; i quadri persi adesso il
programma li conta uno per uno.

| | 68030, prima | 68030, dopo | A1200 di serie, prima | A1200 di serie, dopo |
| --- | --- | --- | --- | --- |
| Quadri persi | 0 | 0 | 0 | 0 |
| Riga più tarda | 73 | 74 | 244 | 255 |
| Riga più tarda del riepilogo | – | 61 | – | 120 |
| Chip rimasta | 1 434 704 | 1 377 360 | 570 720 | 477 664 |

La sera in cui si salva, il riepilogo sta fermo per un quadro sul 68030 e tre sull'A1200 di serie, con
la cartella del Mac al posto del disco. Un dischetto vero ci mette di più.

## Conseguenze

- La riga più tarda dell'A1200 di serie cambia di una ventina (245–262) da una compilazione all'altra, anche a
  parità di gioco: il margine è una cinquantina di righe.
- Il file dei conti non ha i mondi: sull'Amiga ce n'è uno solo. La prima riga è la stessa del gioco,
  quindi le righe di `Progress` si potranno aggiungere.
- Non è provato su un Amiga vero, su un dischetto né con una Kickstart originale: solo in Copperline
  con la ROM AROS.
