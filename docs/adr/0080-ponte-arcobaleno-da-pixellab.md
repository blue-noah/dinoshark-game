# 80. Il ponte arcobaleno e le nuvolette, da PixelLab

## Stato

Accettata.

## Contesto

Il ponte arcobaleno era un SVG, e l'Amiga e l'MSX ne usavano una riduzione automatica: fasce di spessore diverso e
una nuvoletta poco leggibile. Era l'ultimo disegno della spiaggia fatto così.

## Decisione

**La nuvoletta è di PixelLab, scelta tra 64; le fasce le disegna uno script**
(`amiga/art/pixellab/bridge/bridge.py`), perché devono essere dritte e unirsi senza giunture: il bordo crema, sei
fasce piene da tre righe e poche stelline.

**Il vettoriale è ridisegnato sullo stesso modello** (`tools/bridge_art.py`), con sfumature e più dettaglio. Una
casella è 128 unità, quattro per ogni punto.

**Sulle buche dell'Amiga le fasce le colora il copper.** Il blu e l'arancione del ponte sono tra i colori che lì
cambiano a ogni riga per l'acqua ([ADR 0070](0070-acqua-con-il-copper-amiga.md)). Il ponte sulle buche ha quindi
un disegno suo: tutte le fasce hanno un colore solo, che cambia riga per riga, e la nuvoletta ha il contorno del colore
della terra. Quando lo schermo sale le fasce si riscrivono nello stesso quadro, o si vedrebbero staccate dal ponte.

## Conseguenze

- `artgen` non legge più SVG: tutti i disegni dell'Amiga vengono da `amiga/art`.
- L'MSX prende il ponte dall'Amiga e non cambia velocità.
- Giornate intere nell'emulatore Amiga, insieme al riflesso sul mare: nessun quadro perso. Sull'A1200 di serie il
  quadro più pesante passa dall'89% al 90% nel gioco facile e dal 91% al 93% nel difficile; sul 68030 resta al 26%.
  Senza ponti sulle buche le fasce non si riscrivono.
- Nelle righe della terra il colore 12 è dei ponti: un disegno nuovo della terra non può usarlo.
- Non è provato su un Amiga né su un V9968 veri.
