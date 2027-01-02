# 98. Su Amiga i dati sul dischetto sono compressi, e si scompattano al loro posto

## Stato

Accettata. Estende l'[ADR 0066](0066-dati-dal-disco-amiga.md).

## Contesto

Con lo sfondo del bosco il dischetto era pieno: restavano 6 KB degli 880, e la neve deve ancora arrivare. Il dischetto è
anche la cosa più lenta che ci sia: legge circa 20 KB al secondo, e un livello ne chiedeva 168.

## Decisione

- **Ogni sezione di `dinoshark.dat` è compressa da sola**, nel formato dei blocchi LZ4 (`lz.rs`). In cima al file un
  indice dice dove sta ognuna. Comprime il computer con cui si compila, senza librerie nuove.
- **Nessuna memoria in più**: la sezione si legge in fondo allo spazio dove andranno i dati e si scompatta dall'inizio.
  Chi scrive non raggiunge mai chi legge, perché la parte finale che non guadagna niente resta com'è, già al suo posto.
- **Un pezzo alla volta**, 256 byte, nel tempo che avanza in ogni quadro, come il resto del lavoro dietro alla schermata
  iniziale e al riepilogo della sera.
- **Un file rovinato non fa danni**: chi scompatta non esce mai dal suo spazio, e dice che non si può leggere.

Scartati: deflate, che arriverebbe a 149 KB invece di 194 ma lavora bit per bit, troppo lento per un 68020 in Chip; un
programma compresso che si scompatta da solo, perché all'avvio servirebbe il doppio della memoria.

## Misure

Copperline, A1200 di serie, dischetto a velocità vera, tempi dall'accensione guardando un'immagine al secondo.

| | Prima | Dopo |
|---|---|---|
| `dinoshark.dat` | 514 KB | 200 KB |
| Dischetto occupato | 99% | 61% |
| Schermata iniziale | 30–31 s | 28–29 s |
| Si gioca, premendo START appena si può | 50 s | 40 s |

In dieci giornate del pilota automatico si perde al più un quadro ogni due, di notte, mentre il sistema legge il disco
dietro al riepilogo.
