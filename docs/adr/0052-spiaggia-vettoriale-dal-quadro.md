# 52. Lo sfondo della spiaggia ridisegnato dal quadro, in vettoriale

## Stato

Accettata. Sostituisce per la spiaggia i disegni dell'[ADR 0010](0010-luce-e-parallasse.md);
parallasse, luce della giornata e onde restano quelle.

## Contesto

Dinoshark, animaletti, cibi e letto del gioco desktop e web sono ridisegnati dagli sprite. Lo sfondo
era ancora fatto di forme semplici e molto sfocate. L'Amiga ha già un quadro di PixelLab
([ADR 0050](0050-spiaggia-con-pixellab.md)).

## Decisione

- **Stesso metodo**: `tools/beach_layers.py` scrive gli undici SVG ricalcando composizione e colori
  del quadro. I disegni stanno in `tools/beach/`: cielo, mare, sabbia, palme.
- **Si ripetono senza giunture**: i profili sono somme di onde con periodo intero, e quello che esce
  da un bordo rientra dall'altro.
- **La schiuma sta sulla duna**, non sul mare: scorrono a velocità diverse, e così la riva resta
  attaccata alla sabbia. **La barchetta sta sul piano delle onde** e naviga piano verso destra.
- **Meno sfocatura, meno contrasto.** Palme, dune e onde sono nitide, a 128 punti per casella; mare,
  colline e nuvole vicine sono sfocate di 1, nuvole lontane e primo piano di 2. I personaggi si
  staccano perché solo loro hanno il contorno scuro: qui i bordi sono dello stesso colore della forma.
- **Luce neutra**: nuvole quasi bianche, niente tinta dell'ora nei disegni.
- **Bosco e neve non cambiano.** Usavano le nuvole e il primo piano della spiaggia: quei disegni ora
  stanno in `art/sky/` e `art/forest/`.

## Misure

Spiaggia 1, build web, Chrome su un Mac, primi 16 secondi:

| | Prima | Dopo |
| --- | --- | --- |
| Disegni e livelli per iniziare | 6.570 KiB | 7.539 KiB |
| Quadri oltre 50 ms | 5, l'ultimo a 0,5 s | 7, l'ultimo a 0,6 s |

Dopo il primo secondo il gioco resta a 60 quadri al secondo, anche correndo e saltando.

## Conseguenze

- Per iniziare si scarica il 15% in più. Di questi 969 KiB, 197 sono le nuvole e il primo piano di
  bosco e neve, prima in comune.
- I piani della spiaggia occupano circa 38 MiB di memoria grafica invece di 21.
- La terra della spiaggia è ancora quella bruna con l'erba verde vivo, più satura dello sfondo nuovo.
- Le palme poggiano negli stessi punti in `tools/beach/sand.py` (le ombre) e in `BEACH_GROVE`: se se
  ne sposta una, vanno cambiati entrambi.
