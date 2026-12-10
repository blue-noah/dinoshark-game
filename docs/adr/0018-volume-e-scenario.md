# 18. Volume, cornice e scenario vivo

## Stato

Accettata

## Contesto

I disegni vettoriali piatti, le caselle quadrate e lo sfondo fermo facevano sembrare il gioco grezzo. Serve più profondità senza ridisegnare tutto e senza rallentare il caricamento su iPhone.

## Decisione

- **Volume calcolato dalla sagoma.** Mentre carica un disegno, il gioco sfuma la trasparenza e la usa come rilievo, illuminato da in alto a sinistra: i bordi verso la luce si schiariscono, quelli opposti si scuriscono. Vale per dinoshark, animaletti, cibi, letto, ponti e terra; gli SVG restano quelli disegnati.
- **Terra a incastro.** Ogni casella sceglie tra 16 disegni secondo quali lati sono liberi: lì ha il bordo e gli angoli arrotondati, e l'erba ricade sui lati. I disegni nascono da `tools/ground_tiles.py`.
- **Profondità di campo.** I piani lontani si caricano a metà risoluzione e sfumati, di più quanto più sono lontani: costa meno di prima.
- **Scenario vivo.** Il mare si gonfia su più piani che scorrono in versi opposti; le palme sono disegni a parte tra due dune e le chiome ondeggiano. Ombre morbide sul terreno sotto chi sta in aria.
- **Cornice.** Un bordo con gli angoli arrotondati intorno al gioco, anche a schermo intero; i comandi touch restano dentro.

## Conseguenze

- Un disegno nuovo prende volume e ombra da solo.
- Le caselle di terra non si disegnano più a mano: si cambia il generatore.
