# 19. Ambientazioni a turno

## Stato

Accettata; i cibi per posto sono rivisti dall'ADR 0021

## Contesto

Un livello solo, sempre sulla spiaggia, stanca presto. Ogni mondo colorato dura cinque giornate: servono posti diversi da attraversare senza cambiare le regole del gioco.

## Decisione

- **Tre ambientazioni a turno: spiaggia, bosco, neve.** La giornata n si svolge nel posto `n mod 3`, ricavato dalle giornate completate: nessuno stato in più da salvare. Ogni posto ha i suoi livelli (cinque, ADR 0023), alti quanto gli altri, così sfondi e telecamera restano gli stessi.
- **Un posto è dati, non codice.** `Place` sceglie la pila di piani dello sfondo, la terra (16 caselle per posto, dallo stesso generatore con colori diversi), gli alberi che ondeggiano e il tempo che fa. Quando cambia il posto, sfondo, alberi e meteo si ricostruiscono da soli.
- **Il meteo è una funzione del tempo.** Foglie e fiocchi sono figli della telecamera e la loro posizione dipende solo da indice e secondi: nessuna simulazione, nessuno stato, e coprono anche gli schermi ultra-larghi.
- **Ogni posto ha i suoi cibi**, e ogni cibo cresce in un posto solo: la frutta e la verdura dell'estate al mare (anguria, ciliegia, pomodoro, peperone, albicocca), quella del bosco e dell'orto nel bosco (fragoline, mela come sugli alberi, ravanello, carota), agrumi e zucche sulla neve. Con i mondi di tutti i colori questa regola è cambiata: vedi ADR 0021.
- **I boschi lontani hanno un margine sopra le punte degli alberi**: il disegno è più alto delle colline ma poggia nello stesso punto, così abeti e chiome non vengono tagliati dal bordo.
- **Un animaletto nuovo per posto**: il riccio nel bosco e il pinguino sulla neve, con le stesse regole degli altri.
- Gli sfondi nuovi nascono da `tools/worlds.py` (dall'[ADR 0056](0056-bosco-e-neve-vettoriali.md) da `tools/woods_layers.py`) e i livelli da `tools/level_grid.py`, che controlla che chi cammina abbia terra sotto i piedi.

## Conseguenze

- Un posto nuovo è un livello, qualche SVG generato e una riga in `Place`.
- Il livello della spiaggia resta il prototipo usato dall'interfaccia per agenti.
