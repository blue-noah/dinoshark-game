# 72. Su Amiga ogni quadro si mostra tutto insieme

## Stato

Accettata. Precisa l'[ADR 0068](0068-movimento-regolare-amiga.md).

## Contesto

Sprite, scorrimento e colori si calcolavano e si scrivevano man mano, dalla prima riga sotto lo schermo.
Il chipset però legge gli indirizzi degli sprite all'inizio del quadro e le loro posizioni alla riga 25 del
pennello. Con l'acqua (0070) e il cielo (0071) il lavoro si è allungato: sull'A1200 di serie le posizioni
arrivavano dopo che il chipset le aveva lette, qualche volta sì e qualche volta no. Dinoshark e animaletti
tremavano rispetto al livello, e una coppia di sprite poteva mostrare metà di un quadro e metà dell'altro.

## Decisione

- Il quadro si calcola **alla fine di quello prima** (`Day::plan`): scorrimento, sprite e cielo, in una
  `Picture`. Non arriva più tardi di prima: mostra lo stesso punto della giornata.
- Appena il pennello è sotto lo schermo, `Day::show` lo scrive: prima gli sprite, poi lo scorrimento, poi
  il cielo.
- Il copper **aspetta la riga 18** prima di leggere la lista, così sull'A1200 di serie c'è il tempo.
- Dopo vengono i cibi, prima che il pennello ci arrivi, poi i colori e il gioco.
- I lavori lunghi non capitano insieme: se il cielo si ridisegna il morso aspetta un quadro, e se c'è un
  morso aspetta la luce del giorno.

## Conseguenze

- Misurato con Copperline in una giornata del pilota: sprite e scorrimento sono pronti prima che il copper
  li legga in tutti i quadri, sull'A1200 di serie e sul 68030. Prima, sull'A1200 di serie, mai.
- Il lavoro in più da qui in avanti può far perdere un quadro, ma non può più far tremare gli sprite.
- Chi aggiunge qualcosa che deve muoversi con lo schermo lo mette in `Picture`, non lo scrive durante il
  quadro.
