# Il dinoshark da PixelLab

Generato il 29 dicembre 2026 con [PixelLab](https://www.pixellab.ai) (ADR 0042).

| File | Che cos'è |
| --- | --- |
| `dinoshark.png` | Il foglio usato da `make art`: 12 pose da 48 × 32, ripulite a mano |
| `original-stand.png` | La proposta scelta, com'è uscita: 48 × 48 |
| `original-walk.png` | Gli 8 quadri della camminata, come sono usciti |
| `original-jump.png` | I 4 quadri del salto, come sono usciti: il primo è il salto, l'ultimo la caduta |

L'ordine delle pose nel foglio è quello di `POSES` in `amiga/artgen/src/dinoshark.rs`. I colori sono
solo quelli di `PALETTE` in `amiga/artgen/src/creatures.rs`: un colore diverso ferma `make art`.
