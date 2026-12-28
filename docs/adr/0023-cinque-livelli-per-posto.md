# 23. Cinque livelli per posto

## Stato

Accettata

## Contesto

Ogni posto aveva un solo livello: dopo tre giornate la bambina rivedeva sempre le stesse piattaforme. Servono livelli nuovi, sempre giocabili, e senza dover provare a mano ogni salto.

## Decisione

- **Cinque livelli per posto, quindici in tutto**, in `assets/levels/<posto>-<numero>.txt`. Ogni posto li fa a turno, uno ogni volta che ci si torna: in quindici giornate si vedono tutti, poi si ricomincia. Se un livello manca, si gioca il primo del posto.
- **Composti dal generatore, fissati da un seme.** `tools/level_grid.py` compone un livello da tratti piani, buche strette, scalinate e ponti arcobaleno sospesi, con cibi sparsi e animaletti distanziati; chi cammina ha sempre la terra sotto i piedi. Il seme è scritto nel generatore: lo stesso seme dà sempre lo stesso livello, che si può guardare e ritoccare come gli altri. I primi livelli restano quelli disegnati a mano.
- **Un test dimostra che ogni livello si può finire.** `tests/playable.rs` cerca, con la simulazione vera, una sequenza di mosse da giocatore che porta al letto, e una per ogni cibo: provando prima le mosse che avvicinano alla meta e visitando una volta sola gli stati quasi uguali, trova la strada in pochi secondi per tutti i livelli. Se un livello nuovo ha un letto o un cibo irraggiungibile, il test fallisce.
- Il test di proprietà sul movimento gira su tutti i livelli.

## Conseguenze

- Un livello nuovo è un seme o un disegno, e il test dice subito se si può finire.
- La ricerca dimostra che un livello si può finire, non che è facile: la difficoltà resta da guardare giocando.
