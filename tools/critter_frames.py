#!/usr/bin/env python3
"""Genera i fotogrammi degli animaletti in assets/art/critters/ (ADR 0046).

I disegni ricalcano gli sprite dell'Amiga (`amiga/art/pixellab/critters`, ADR 0044): un punto dello
sprite sono 4 unità, quindi un fotogramma da 48 × 40 punti è largo 192 unità e alto 160, con i piedi
in basso al centro. Rilanciarlo dopo aver cambiato un disegno: `python3 tools/critter_frames.py`.
"""

from pathlib import Path

from critters import crab, hedgehog, imp, penguin, snail
from critters.kit import STEPS

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "critters"
NOTE = "Generato da tools/critter_frames.py: non modificarlo a mano."
SPECIES = {"crab": crab, "hedgehog": hedgehog, "imp": imp, "penguin": penguin, "snail": snail}

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, species in SPECIES.items():
        for suffix, demonic in (("", False), ("_demon", True)):
            for index in range(STEPS):
                (OUT / f"{name}{suffix}_{index}.svg").write_text(species.frame(index, demonic).svg(NOTE))
    print(f"{2 * STEPS * len(SPECIES)} disegni in {OUT}")
