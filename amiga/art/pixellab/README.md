# Il dinoshark, gli animaletti, i cibi e il letto da PixelLab

Generato il 29 dicembre 2026 con [PixelLab](https://www.pixellab.ai) (ADR 0042 e 0044).

| File | Che cos'è |
| --- | --- |
| `dinoshark.png` | Il foglio usato da `make art`: 12 pose da 48 × 32, ripulite a mano |
| `original-stand.png` | La proposta scelta, com'è uscita: 48 × 48 |
| `original-walk.png` | Gli 8 quadri della camminata, come sono usciti |
| `original-jump.png` | I 4 quadri del salto, come sono usciti: il primo è il salto, l'ultimo la caduta |

L'ordine delle pose nel foglio è quello di `POSES` in `amiga/artgen/src/dinoshark.rs`. I colori sono
solo quelli di `PALETTE` in `amiga/artgen/src/creatures.rs`: un colore diverso ferma `make art`.

## Gli animaletti

In `critters/`, i fogli usati da `make art`: `crab`, `hedgehog`, `imp`, `penguin` e `snail`, normali e
con `_demon`. Ognuno ha 8 quadri da 48 × 40. Il folletto normale è l'angioletto. I file `original-*`
sono i quadri come sono usciti, 48 × 48; `original-candidates.png` ha le 16 proposte, di cui sono
state scelte le prime dieci.

## I cibi

In `foods/`, un foglio per cibo con il nome di `Food::name` (ADR 0047): 8 quadri da 32 × 32, nei colori
dello scenario, `ground::PALETTE` di `artgen`. I file `original-*` sono i quadri come sono usciti; del
limone un quadro è stato ripulito di un trattino.

## Il letto

In `bed/` (ADR 0048): `bed.png`, 8 quadri da 48 × 48 nei colori dello scenario, con la pediera ferma e
senza punti staccati; `original-bed.png`, i quadri come sono usciti; `original-candidate.png`, la
proposta scelta tra 16.

## Il ponte arcobaleno

In `bridge/` (ADR 0080): `bridge.png`, quattro caselle da 32 × 32 nei colori dello scenario, il ponte e il capo con
la nuvoletta, poi gli stessi per le buche. Lo disegna `bridge.py`, che pulisce la nuvoletta scelta,
`original-cloud.png`. `original-candidates.png` ha le 64 nuvolette proposte, `original-bridges.png` i ponti.

## La spiaggia

In `beach/`, lo sfondo (ADR 0050). `original-picture.png` è il quadro come è uscito, `original-layer-*`
gli strati in cui PixelLab l'ha diviso, senza il cielo. `planes.py` li ricompone nei quattro piani che
legge `artgen`.

## Il bosco e la neve

In `forest/` e `snow/`, i quadri da cui sono ridisegnati gli sfondi del gioco desktop e web (ADR 0056):
`original-picture.png` è il quadro come è uscito, `original-layer-*` gli strati della neve. Il quadro del
bosco PixelLab non è riuscito a dividerlo. Per l'Amiga lo divide `forest/planes.py` in quattro piani che si
ripetono, `clouds.png`, `hills.png`, `woods.png` e `meadow.png`: toglie le due querce, che attraversavano tre
piani, e dove il quadro si ricuce usa i tratti ridipinti da PixelLab il 2 gennaio 2027, `original-joint-*.png`.
Il gioco per Amiga li alterna alla spiaggia, una giornata per uno (ADR 0096).

## La schermata iniziale

In `title/` (ADR 0063): `logo.png`, `backdrop.png` e `start.png` sono come sono usciti, il 31 dicembre
2026. Dei tre `title.py` usa solo il fondale, e disegna da sé le lettere: ne fa i bitplane e le tabelle in `beach/src/art/`; `picture.png` è l'anteprima.

## Il sole, la luna e gli effetti

In `sun/` (ADR 0084), `moon/` ed `effects/` (ADR 0085) e `recap/` (ADR 0089), ognuno con il suo README.
