# 96. Spiaggia e bosco su Amiga: il posto cambia di notte, dal dischetto

## Stato

Accettata. Estende l'[ADR 0056](0056-bosco-e-neve-vettoriali.md) alla versione Amiga e segue la regola di misurarsi
prima con l'A1200 di serie ([ADR 0026](0026-amiga.md)).

## Contesto

Su computer e web ogni giornata porta in un posto nuovo; su Amiga si giocava sempre lo stesso livello di spiaggia.
Caricare uno sfondo tra una giornata e l'altra vorrebbe dire fermare il gioco ad aspettare il dischetto.

## Decisione

- **Le giornate si alternano**: spiaggia, bosco, spiaggia, con i cinque livelli di ognuno. Il salvataggio ricorda
  quante ne sono finite, così si riparte dal posto giusto; quelli di prima ripartono dalla spiaggia.
- **Lo sfondo di domani si legge di notte**, mentre si guarda il riepilogo. Serve la memoria per un secondo sfondo e
  una seconda lista del copper: si chiede all'avvio, prima dei cibi animati. Nel tempo che avanza in ogni quadro si
  espande lo sfondo, si pulisce il livello e si ridipinge, un pezzo per volta. Il livello si legge solo a riepilogo
  finito, quando non si muove più niente.
- **Se qualcosa manca si resta dove si è**: senza la seconda memoria, senza riepilogo o se il dischetto non si legge,
  domani è un'altra giornata nello stesso posto.
- **Le misure dei bitplane sono uguali per tutti i livelli**, quelle del più alto, e gli sprite di tutti e quattro gli
  animaletti stanno sempre in memoria: cambiano solo sfondo, colori e livello.
- **Ogni posto è descritto da un `Backcloth`**: fasce, colori, orizzonte, e se c'è il mare. Senza mare non ci sono
  riflessi né conchiglie sotto terra.
- **Qualche animaletto resta fuori** (`AWAY` in `place.rs`): gli sprite ne mostrano al più tre insieme, e quelli in più
  sparirebbero. La prova `leave_out` calcola i meno possibili, un'altra controlla ogni livello.
- **Le prove delle versioni Amiga e MSX girano in CI**: prima si lanciavano a mano, e una era rotta senza che nessuno
  lo vedesse.

Da fare poi: far disegnare allo stesso sprite due animaletti a altezze diverse, che ne lascerebbe fuori circa la metà.

## Misure

A1200 di serie in Copperline, dieci giornate del pilota automatico, a due a due (`prova 2`): nessun quadro perso,
lavoro medio dal 37 al 40% di un quadro, il più pesante 97%. Per leggere il livello e passare nel posto nuovo lo
schermo resta fermo 16 o 17 quadri in tutto, un terzo di secondo, a riepilogo finito. Restano 330 KB di Chip RAM, gli stessi dopo una giornata o dopo l'altra.
Con il 68030 e la Fast RAM il più pesante è il 54%. Dal dischetto, a velocità vera, tra il sonno e il
risveglio nel bosco passano circa 12 secondi, riepilogo compreso.
