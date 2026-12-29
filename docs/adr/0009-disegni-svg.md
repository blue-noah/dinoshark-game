# 9. Disegni SVG convertiti al caricamento

## Stato

Accettata. Sul web la conversione avviene durante la build ([ADR 0049](0049-disegni-web-gia-convertiti.md)).

## Contesto

I disegni del gioco sono SVG in stile cartone piatto, scritti a mano: personaggi, cibi, terreno. Bevy disegna immagini, non SVG. Gli stessi disegni servono al desktop e al browser, a qualunque dimensione dello schermo.

## Decisione

- I disegni stanno in `assets/art` come SVG, con 128 unità per casella.
- Lo shell li carica con un asset loader che li converte in immagine con resvg (solo tracciati: niente testo, font o immagini incorporate), a 2 pixel per unità.
- I pezzi che il gioco anima o colora sono disegni separati: la cresta ha una placca bianca che il gioco tinge del colore acceso.
- Un test carica tutti i disegni e fallisce se uno non è un SVG valido.

## Conseguenze

- Nel repository c'è solo il disegno originale: si modifica un SVG e il gioco lo mostra al riavvio.
- resvg è in Rust puro: la conversione funziona uguale su desktop e in WebAssembly.
- La conversione costa un po' di tempo all'avvio; con pochi disegni piccoli non si nota.
