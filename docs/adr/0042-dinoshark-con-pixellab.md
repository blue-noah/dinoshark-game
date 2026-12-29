# 42. Il dinoshark dell'Amiga da PixelLab

## Stato

Accettata. Sostituisce il dinoshark disegnato a mano dell'[ADR 0038](0038-dinoshark-disegnato-a-mano.md).

## Contesto

Nei colori condivisi con gli animaletti di Sunny Land ([ADR 0041](0041-animaletti-di-sunny-land.md))
il dinoshark disegnato a mano era pallido, più piccolo e meno curato di tutto il resto. Nelle
librerie di disegni liberi non c'è un piccolo squalo che cammina su quattro zampe.

## Decisione

- **Il dinoshark si genera con [PixelLab](https://www.pixellab.ai)**, da una descrizione a parole,
  con l'opossum e la rana di Sunny Land come riferimento di stile e i 15 colori degli sprite come
  tavolozza. Né il vecchio disegno dell'Amiga né l'SVG del gioco sono stati usati.
- **Tra 16 proposte** è stata scelta la prima; da quella PixelLab ha animato la camminata (8 quadri)
  e il salto (4 quadri, se ne usano due).
- **I disegni si ripuliscono** secondo la [guida](../guida-pixel-art.md): solo i colori della
  tavolozza, contorno chiuso, nessun punto solo tranne i riflessi dell'occhio e la narice, la stessa
  testa in tutti i passi. Il respiro è la posa ferma abbassata di un punto.
- **Un foglio solo**, `amiga/art/pixellab/dinoshark.png`, con 12 pose da 48 × 32: si legge come i
  fogli degli animaletti. Accanto restano gli originali.
- **Il ciclo dei passi** ha otto quadri invece di quattro, sulla stessa strada.

## Conseguenze

- Il dinoshark ha lo stesso stile della terra e degli animaletti.
- La sagoma è larga circa 42 punti, ma il corpo che urta resta di 24: contro un muro il muso e la
  coda sporgono di circa 9 punti per parte.
- I tempi non cambiano: riga 290 di 312 sull'A1200 di serie, 48 con il 68030.
- Secondo i termini di PixelLab le immagini generate sono di chi le genera e si possono usare anche a
  scopo commerciale, senza obbligo di credito; lo diamo lo stesso in [`CREDITS.md`](../../CREDITS.md).
