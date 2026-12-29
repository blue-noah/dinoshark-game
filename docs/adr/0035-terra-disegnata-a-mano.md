# 35. La terra dell'Amiga disegnata a mano, con una tavolozza scelta a mano

## Stato

Accettata. Sostituita da [0039](0039-caselle-da-32-con-sunny-land.md): la terra viene da Sunny Land.

## Contesto

Le caselle di terra dell'Amiga erano ridotte dagli SVG del gioco ([ADR 0030](0030-scenario-dagli-svg.md)).
A 24 punti la riduzione violava molte regole della [guida alla pixel art](../guida-pixel-art.md):

- l'erba era una fascia dritta, a righe orizzontali (banding);
- la terra era di un colore solo, con trattini quasi soli;
- in grigio l'erba e la terra avevano quasi lo stesso valore.

Anche i 15 colori dello scenario li sceglieva la riduzione, dalla media dei disegni. Così nessun
colore aveva un compito preciso, e le rampe non avevano un cambio di tinta.

## Decisione

- **Una tavolozza scelta a mano** per lo scenario (`artgen/src/ground.rs`, `PALETTE`), a rampe con
  il cambio di tinta, come dice la guida (sezione 5):

  | Colori | Rampa |
  |---|---|
  | 1 | contorno, prugna scuro |
  | 2–5 | terra, dall'ombra alla luce dei sassi e della sabbia |
  | 6–8 | erba, dall'ombra alla luce |
  | 9–e | rosa, rosso, arancione, giallo, blu, viola: i colori dei cibi |
  | f | crema, la luce più chiara |

  Il ponte, il letto e i cibi vengono ancora dagli SVG, ridotti su questa tavolozza.
- **La terra è disegnata a mano** in `artgen`:
  - due texture di 24 × 24 con sassi illuminati dall'alto, che si ripetono senza cuciture;
  - bordi composti per ognuna delle 16 combinazioni di lati liberi:
    - in alto l'erba, con la luce in cima e le gocce scure sulla terra;
    - in basso la terra in ombra;
    - ai lati solo il contorno, senza pillow shading;
    - gli angoli tondi, a tratti 2, 1, 1.
- **I ciuffi d'erba sporgono** sei righe nella casella sopra. Le caselle sono alte 30 righe e si
  stampano sei righe più su. Quando si mangia un cibo, la terra sotto si ridipinge, così i ciuffi
  coperti dal cibo tornano.
- **Due varianti** per casella, scelte dalla posizione con `(7x + 13y) mod 5 < 2`. La scelta non fa
  un motivo regolare.
- **I cibi hanno contorno e ombra** (sostituito dall'[ADR 0047](0047-cibi-animati-con-pixellab.md)):
  - un punto di contorno prugna tutt'intorno, solo in orizzontale e in verticale, così negli angoli
    non ci sono punti doppi;
  - le ultime due righe di ogni colonna, un tono più giù nella loro rampa.

  I cibi passano da 16 a 18 punti.
- **I test di `artgen` controllano la guida:** nessun punto solo di contorno o d'erba, e ogni ombra
  è più scura del suo colore.

## Conseguenze

- La terra si legge come pixel art fatta a mano. In grigio erba, terra e sfondo restano distinti.
- La riga più tarda dell'A1200 senza espansioni passa da 213 a 277 su 313 nel quadro in cui si
  mangia un cibo, perché si ridipinge la casella sotto. Non si perde nessun quadro.
- Se il gioco cambia i suoi SVG della terra, l'Amiga non li segue più: la terra dell'Amiga si
  disegna in `ground.rs`.
- I colori dello scenario sono fissi. Un colore nuovo per un cibo deve stare nella tavolozza.
