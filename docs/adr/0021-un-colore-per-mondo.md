# 21. Un colore per mondo

## Stato

Accettata

## Contesto

I mondi sono sei, uno per colore della cresta, più quello arcobaleno, ma finora tutti offrivano gli stessi cibi rossi e arancioni del posto del giorno. Il colore del mondo non contava nel gioco: dava solo il colore alla placca che si accende alla fine.

## Decisione

- **In un mondo crescono solo i cibi del suo colore.** Nel mondo giallo il dinoshark trova solo cibi gialli, in spiaggia, nel bosco e sulla neve. Nel mondo arcobaleno ci sono tutti, un colore dopo l'altro come nell'arcobaleno. Così una bambina capisce da sola che il mondo e la placca sono di quel colore, senza regole da spiegare e senza un modo di sbagliare.
- **Trentuno cibi in sei colori.** Ai rossi e agli arancioni si aggiungono gialli (banana, ananas, limone, pannocchia, pera), verdi (kiwi, broccolo, piselli, mela verde, cetriolo, lime), blu (mirtilli, prugna) e viola (uva, melanzana, fico, more, cavolo viola), più il melograno tra i rossi. I blu sono pochi perché in natura sono pochi.
- **Ogni posto ha almeno un cibo per colore**, e un cibo può crescere in più posti: la stagione del posto resta riconoscibile (cetriolo e lime al mare, piselli e more nel bosco, cavolo viola e melograno sulla neve), ma nessun mondo resta senza cibi. `Place::foods(colore)` li elenca; i test controllano che ogni coppia di posto e colore abbia almeno un cibo, tutti di quel colore, e che ogni cibo cresca da qualche parte.
- **Il livello dice dove, il mondo dice quale.** Nei livelli disegnati a caratteri il cibo è un solo simbolo, `*`; `Level::serve` lo apparecchia con il menu del posto nel mondo in corso, a turno nell'ordine in cui i cibi sono disegnati. Un livello letto da solo, come quelli degli agenti e dei test, offre tutti i cibi a turno.

## Conseguenze

- Un livello nuovo non deve scegliere i cibi: funziona in tutti i mondi.
- La vista a caratteri degli agenti mostra `*` per ogni cibo; il nome del cibo mangiato resta nell'evento `ate`.
- Ogni cibo nuovo è un disegno in `assets/art/food` e una riga in `Place::foods`.
