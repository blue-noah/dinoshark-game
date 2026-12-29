# 10. La luce segue la strada, lo sfondo è a piani

## Stato

Accettata. L'esempio `postcard` è sostituito da `screenshot` ([0011](0011-animazioni.md)). La fila dei cibi nel cielo è sostituita dal riepilogo della sera ([0055](0055-riepilogo-della-sera.md)).

## Contesto

La giornata del dinoshark deve finire al tramonto senza un orologio: una bambina di cinque anni non deve sentirsi inseguita dal tempo. Lo sfondo deve dare profondità e atmosfera, come nei platform a parallasse, restando disegnato a mano in SVG.

## Decisione

- Il core misura la giornata come frazione della strada dalla partenza al letto, solo in avanti: `Simulation::day_progress`. Fermarsi o tornare indietro non fa passare il tempo.
- Lo shell trasforma la giornata in colori con funzioni pure (`daylight`): cielo a tre fasce, colore della luce, sole, mescolati in Oklab tra fotogrammi chiave. La notte è un secondo asse, il buio, che cresce dopo il letto.
- Lo sfondo è una pila di piani SVG larghi 2048 unità (64 per casella) che si ripetono in orizzontale; ogni piano scorre con un suo fattore e prende la luce del momento, velata dal colore dell'orizzonte quanto più è lontano.
- Terreno, cibi e dinoshark prendono la luce attenuata; i piatti della cresta no, perché sono i colori da riconoscere.
- Di notte i cibi mangiati compaiono uno alla volta nel cielo: il riepilogo è fatto di figure, senza parole.
- L'esempio `postcard` compone la scena con le stesse funzioni del gioco e la salva in PNG, senza finestra né GPU: serve a guardare i disegni a ogni ora del giorno.

## Conseguenze

- Il tempo è deterministico e testabile: dipende solo dalla posizione.
- Un nuovo mondo è una nuova pila di piani e nuovi fotogrammi chiave, senza codice nuovo per lo scorrimento.
- Gli SVG dei piani devono combaciare ai bordi sinistro e destro; un test controlla che la loro misura sia quella dichiarata.
