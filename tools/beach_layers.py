#!/usr/bin/env python3
"""Genera lo sfondo della spiaggia in assets/art/beach/ (ADR 0052) e le nuvole di tutti i posti in
assets/art/sky/ (ADR 0056).

I piani ricalcano il quadro dell'Amiga (`amiga/art/pixellab/beach`, ADR 0050): 64 unità per casella,
2048 di larghezza, e dopo il bordo destro ricominciano dal sinistro. La luce è neutra: la tinta della
giornata la mette il gioco. Rilanciarlo dopo aver cambiato un disegno: `python3 tools/beach_layers.py`.
"""

from pathlib import Path

from beach import palms, sand, sea, sky

OUT = Path(__file__).resolve().parent.parent / "assets" / "art"
NOTE = "Generato da tools/beach_layers.py: non modificarlo a mano."
DRAWINGS = {
    "sky/clouds_far": sky.clouds_far,
    "sky/clouds_near": sky.clouds_near,
    "beach/islands": sky.islands,
    "beach/sea": sea.sea,
    "beach/sea_sunset": sea.sea_sunset,
    "beach/sea_glints": sea.sea_glints,
    "beach/sea_waves": sea.sea_waves,
    "beach/dunes_back": sand.dunes_back,
    "beach/dunes": sand.dunes,
    "beach/front": sand.front,
    "beach/palm_trunk": palms.trunk,
    "beach/palm_crown": palms.crown,
}

if __name__ == "__main__":
    for name, draw in DRAWINGS.items():
        (OUT / f"{name}.svg").write_text(draw(NOTE).svg())
    print(f"{len(DRAWINGS)} disegni in {OUT}")
