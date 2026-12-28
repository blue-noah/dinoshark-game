# 31. Giocare sull'Amiga: il joystick nella porta 2

## Stato

Accettata.

## Contesto

La spiaggia sull'Amiga ([ADR 0028](0028-prima-immagine-amiga.md), [0029](0029-sprite-dagli-svg.md),
[0030](0030-scenario-dagli-svg.md)) mostrava il gioco vero, ma lo giocava un pilota automatico. Il
pilota serve ancora: misura ogni versione su una giornata intera, sempre uguale.

## Decisione

- **Il joystick nella porta 2 si legge dall'hardware**, una volta per quadro: le direzioni da
  `JOY1DAT`, il fuoco dal bit 7 della porta A del CIA-A.
- **Anche la tastiera fa da joystick**: le frecce, la barra per saltare, Esc per uscire. Il sistema
  lascia l'ultimo tasto nel registro seriale del CIA-A senza cancellarlo; il programma lo guarda di
  continuo mentre aspetta il quadro e ne segue le pressioni e i rilasci. Vede un tasto alla volta:
  due tasti cambiati nello stesso istante contano come il solo secondo.
- Sinistra e destra muovono, il fuoco, la barra o la direzione in su saltano, come nel gioco.
- **`gioca` sulla riga di comando** (letta con `GetArgStr()` di dos.library) toglie il pilota
  automatico: il dinoshark aspetta il giocatore. Senza, il pilota gioca finché nessuno tocca niente,
  e la giornata intera si misura da sola come prima.
- **`make play`** apre Copperline sull'A1200 di serie con `gioca`, con il suono e senza
  `--exit-on-return`: la finestra resta aperta finché non la si chiude. Copperline va lanciato fuori
  dalla sandbox dell'agente: dentro non apre finestre sullo schermo e gira alla massima velocità,
  così la giornata finisce prima che la si veda.
- Una giornata dura al massimo mezz'ora, invece di due minuti: chi gioca può prendersela comoda.

## Verifica

- Il joystick e la tastiera si provano con i comandi da script di Copperline (`--joy-after`,
  `--key-after`). A destra, un salto e poi Esc: il programma esce con codice 5 e riconosce che ha
  giocato una persona.
- Con `gioca` e nessun tasto, il dinoshark resta fermo finché non arriva Esc.
- Senza comandi il pilota gioca la giornata intera come prima: 854 quadri, al letto con 11 cibi.
- Una partita vera con le frecce del Mac il 28 dicembre 2026 è durata 4550 quadri (91 secondi),
  senza perderne nessuno, ed è finita al letto con 11 cibi. Il lavoro di un quadro è arrivato al
  massimo alla riga 109 su 313.

## Conseguenze

- Su Copperline, e su un A1200 vero con un joystick o la sola tastiera, la spiaggia si gioca.
- Il joystick ha un solo pulsante: il salto alto si ottiene tenendolo premuto, come nel gioco.
- Mancano ancora il suono, gli altri livelli e la mappa: si gioca solo la prima spiaggia.
