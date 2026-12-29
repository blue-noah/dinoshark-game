#!/usr/bin/env python3
"""Genera i fotogrammi dei cibi in assets/art/food/ (ADR 0051).

I disegni ricalcano gli sprite dell'Amiga (`amiga/art/pixellab/foods`, ADR 0047): un punto dello
sprite sono 4 unità, quindi 32 × 32 punti sono 128 × 128 unità. Il fotogramma 0 è il cibo a riposo,
quello che si vede anche fermo. Rilanciarlo dopo aver cambiato un disegno:
`python3 tools/food_frames.py`.
"""

from pathlib import Path

from foods import citrus, garden, tree
from foods.kit import STEPS, Food

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "food"
NOTE = "Generato da tools/food_frames.py: non modificarlo a mano."
FOODS = tree.FOODS | citrus.FOODS | garden.FOODS


def frame(name, index):
    """Il fotogramma `index` del cibo `name`."""
    drawing = Food()
    FOODS[name](drawing, index)
    return drawing.svg(NOTE)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for food in FOODS:
        for step in range(STEPS):
            (OUT / f"{food}_{step}.svg").write_text(frame(food, step))
    print(f"{STEPS * len(FOODS)} disegni in {OUT}")
