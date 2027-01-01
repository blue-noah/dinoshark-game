# 78. Toni sfumati su Amiga: dithering nello sfondo, copper nella terra

## Stato

Accettata.

## Contesto

Il cielo dell'Amiga cambia colore a ogni riga, ma sotto restavano tinte piatte: il mare a fasce nette, le
nuvole e le colline senza volume, la terra di un colore solo. Ogni fascia dello sfondo ha 15 colori, e il livello
ha i suoi 15 tutti occupati. Su MSX2++ i toni mescolati sono piaciuti, e si è visto dove servono anche qui.

## Decisione

**Dall'alto in basso sfuma il copper, dentro le forme il dithering.** Insieme funzionano, ma ogni colore che il
copper cambia costa tempo a ogni riga, e il dithering non costa niente.

**Nello sfondo i punti si mescolano** (`artgen/src/dither.rs`), in un quadrato di 4 × 4: le nuvole hanno luce sul
bordo in alto e ombra in basso, le colline si perdono nella foschia, il mare passa da una fascia all'altra, la
sabbia si scalda sotto la cresta. Onde, riflessi e contorni restano.

**I toni nuovi prendono i posti sprecati.** Un colore con meno di 20 punti occupava un posto intero della
tavolozza: ora quei punti prendono il colore più vicino. I posti del sole, della luna e delle stelle
([ADR 0071](0071-sole-luna-stelle-amiga.md)) non si toccano.

**La terra si scurisce con il copper**, nelle righe dell'acqua delle buche ([ADR 0070](0070-acqua-con-il-copper-amiga.md)):
un colore in più per riga. Comincia dal colore delle piattaforme, che stanno più su, e si riscrive solo quando
cambiano la luce o l'altezza dello schermo. Il dithering lì non va: i colori più vicini sono troppo diversi.

**I personaggi, i cibi e le scritte restano com'erano:** sono piccoli, e i punti mescolati sembrerebbero sporco.

## Conseguenze

- Quanto costa, in una giornata giocata da sola nell'emulatore. Nessun quadro perso, né prima né dopo.

| | lavoro medio | quadro più pesante |
| --- | --- | --- |
| A1200 di serie, facile | 35% → 36% | 81% → 84% |
| A1200 di serie, difficile | 34% → 35% | 79% → 82% |
| 68030, facile | 6% → 6% | 19% → 19% |

- La parte della lista con l'acqua ora gira sempre, anche senza buche sullo schermo.
- Non è provato su un Amiga vero.
