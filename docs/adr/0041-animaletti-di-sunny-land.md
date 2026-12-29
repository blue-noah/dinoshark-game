# 41. Gli animaletti dell'Amiga da Sunny Land, in coppie di sprite agganciati

## Stato

Accettata. Sostituisce gli animaletti disegnati a mano dell'[ADR 0037](0037-animaletti-disegnati-a-mano.md).
I disegni sono sostituiti dall'[ADR 0044](0044-animaletti-con-pixellab.md).

## Contesto

Con la terra di Sunny Land ([ADR 0039](0039-caselle-da-32-con-sunny-land.md)) gli animaletti a tre
colori sembravano di un altro gioco. Sunny Land ha tre creature, con le loro animazioni: l'opossum
che corre, la rana che salta e l'aquila che vola. Non sono le nostre specie, ma per ora la specie
non conta.

Le tre creature, insieme, usano 15 colori: il contorno, il viola scuro e il bianco sono di tutte.
Sono proprio i colori di una coppia di sprite agganciati, e sull'AGA tutte le coppie agganciate
usano gli stessi 15 colori. Ridurle a 3 colori per sprite le avrebbe rese piatte; farle con il
blitter, come BOB, le avrebbe messe nei 15 colori della terra, che con loro ne hanno in comune due
soli, e sarebbe costato troppo all'A1200 di serie.

## Decisione

- **Le creature si copiano dai fogli di Sunny Land**, alla loro misura: l'opossum 36 × 28, la rana
  35 × 32, l'aquila 40 × 41 (`artgen/src/creatures.rs`). Un colore fuori dai 15 è un errore di
  `make art`.
- **Ogni specie del gioco prende una creatura** secondo come si muove: il folletto vola e diventa
  l'aquila; il granchio e il riccio corrono come l'opossum; la lumaca e il pinguino sono la rana.
- **La versione demoniaca** scambia alcuni colori della creatura con altri dei 15: l'opossum
  diventa viola con la coda gialla, la rana viola, l'aquila blu e rosa.
- **Le animazioni:** l'opossum cambia quadro ogni 4 punti di strada; la rana salta e l'aquila
  batte le ali, un quadro ogni 6 quadri dello schermo.
- **Tutti gli sprite sono coppie agganciate** con quei 15 colori: il dinoshark nella prima, fino a
  tre animaletti nelle altre. Il dinoshark, finché non arriva quello nuovo, porta i suoi sette
  colori nei più vicini dei 15 (`dinoshark::IN_SPRITES`).
- **Tutti i quadri stanno in Chip dall'avvio** (`beach/src/bank.rs`), con una serie per ogni coppia,
  perché due animaletti nello stesso quadro possono stare in posti diversi. A ogni quadro dello
  schermo il copper punta gli sprite sul quadro da mostrare e si riscrivono solo le parole di
  controllo: niente si copia durante il gioco.

## Conseguenze

- Gli animaletti hanno il dettaglio e i colori di Sunny Land, e si muovono.
- Si vedono insieme al massimo tre animaletti: nella maggior parte dei livelli bastano; in
  bosco-2, bosco-4, bosco-5 e spiaggia-3 in qualche punto ne servirebbero quattro, e il quarto non
  si vede.
- I quadri in Chip occupano circa 190 KB.
- Ricopiare i quadri a ogni cambio portava l'A1200 di serie alla riga 311 di 312; con i quadri già
  in Chip il lavoro finisce alla riga 292. Con il 68030 scende da 61 a 48. La preparazione passa da
  76 a 90 quadri sull'A1200 di serie.
- Il dinoshark, nei colori di Sunny Land, è più pallido: va ridisegnato.
