# 37. Gli animaletti dell'Amiga disegnati a mano

## Stato

Accettata. Sostituita da [0041](0041-animaletti-di-sunny-land.md): gli animaletti vengono da Sunny Land.

## Contesto

Sull'Amiga ogni animaletto è uno sprite da solo: tre colori più il trasparente. `artgen` li
riduceva dagli SVG del gioco e teneva i tre colori più vicini a quelli dichiarati
([ADR 0032](0032-pixel-art-24-punti.md)). Con tre colori la riduzione perdeva proprio ciò che dice
chi è l'animaletto, contro la [guida alla pixel art](../guida-pixel-art.md) (sezione 12):

- il pinguino non aveva occhi, e il becco era un punto solo;
- la chiocciola calma perdeva la spirale del guscio;
- le chele del granchio e la faccia del folletto erano grumi;
- il contorno a volte era il colore di mezzo e non il più scuro, e c'erano punti soli.

## Decisione

- **I dieci animaletti, calmi e demoniaci, sono disegnati a mano** in `artgen/src/critters.rs`,
  partendo dalla riduzione e dagli SVG come schizzo (guida, sezione 14). Guardano a destra e
  poggiano sull'ultima riga.
- **I tre colori hanno sempre lo stesso compito:**

  | Colore | Compito |
  |---|---|
  | 1 | il contorno, il più scuro: chiude la figura e fa occhi, bocca e linee interne |
  | 2 | il corpo: non tocca mai il fuori |
  | 3 | i dettagli: occhi, riflessi, sciarpe, aureole, zanne |

  Il colore dei dettagli tocca il fuori, senza contorno, solo dove brilla o è piccolo: l'aureola del
  folletto, il becco e i piedi dei pinguini.
- **Ogni demone si riconosce dal suo calmo** per i colori e per un segno: occhi aggrottati, zanne,
  corna, ali di pipistrello, aculei più lunghi.
- **Un modulo di controlli, `artgen/src/lint.rs`,** trova i punti soli e i punti senza contorno.
  I test degli animaletti lo usano: solo i dettagli possono stare soli, solo i dettagli permessi
  toccano il fuori, e il contorno è il colore più scuro.
- La riduzione a tre colori (`keep_closest`) non serve più e si toglie.

## Conseguenze

- Gli animaletti si leggono a 1× e in grigio: occhi, spirale, sciarpa e aureola si vedono.
- I tempi non cambiano: la riga più tarda resta 277 sull'A1200 senza espansioni e 52 con il
  68030, perché cambia solo il disegno.
- Se il gioco cambia gli SVG degli animaletti, l'Amiga non li segue più: si ridisegnano in
  `critters.rs`.
- I controlli di `lint.rs` si possono usare anche per gli altri disegni fatti a mano.
