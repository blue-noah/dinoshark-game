#!/usr/bin/env python3
"""Genera gli sfondi di bosco e neve in assets/art/forest/ e assets/art/snow/ (ADR 0056).

I piani ricalcano i quadri di `amiga/art/pixellab/forest` e `amiga/art/pixellab/snow`, con gli stessi
attrezzi e le stesse regole della spiaggia (tools/beach_layers.py). Alberi, erba e fumo sono a parte, perché si
muovono: `tools/living_art.py`. Stampa dove stanno il perno del mulino e la finestra della casetta, da
copiare in ornament.rs. Rilanciarlo dopo aver cambiato un disegno: `python3 tools/woods_layers.py`.
"""

from pathlib import Path

from woods import forest, snow, things

ART = Path(__file__).resolve().parent.parent / "assets" / "art"
NOTE = "Generato da tools/woods_layers.py: non modificarlo a mano."
DRAWINGS = {
    "forest/mountains": forest.mountains,
    "forest/hills": forest.hills,
    "forest/mill_sails": things.mill_sails,
    "forest/treeline": forest.treeline,
    "forest/meadow_back": forest.meadow_back,
    "forest/meadow": forest.meadow,
    "forest/front": forest.front,
    "sky/window_glow": things.window_glow,
    "snow/peaks": snow.peaks,
    "snow/slopes": snow.slopes,
    "snow/pines_far": snow.pines_far,
    "snow/snow_back": snow.snow_back,
    "snow/snow_front": snow.snow_front,
    "snow/front": snow.front,
}

if __name__ == "__main__":
    for name, draw in DRAWINGS.items():
        (ART / f"{name}.svg").write_text(draw(NOTE).svg())
    print(f"{len(DRAWINGS)} disegni in {ART}")
    print("mulino:", (forest.MILL[0], forest.MILL[1] - 34), "finestra:", things.WINDOW)
