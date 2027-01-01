#!/usr/bin/env python3
"""Genera quello che nello sfondo vive: alberi, erba, fiori, fumo, farfalle, gabbiani (ADR 0095).

Ogni disegno è smontato in pezzi (`tools/rig.py`) su pochi fogli, in assets/art/living/. Dove stanno i
pezzi, come si muovono e dove crescono gli alberi lo scrive in
crates/dinoshark_game/src/living/drawn.rs, da solo: niente numeri da copiare. Rilanciarlo dopo aver
cambiato un disegno o un profilo: `python3 tools/living_art.py`.
"""

from functools import partial
from pathlib import Path

from beach import palms, sand, sea
from rig import Rig, real
from title import scenery
from woods import forest, snow, things

ROOT = Path(__file__).resolve().parent.parent
ART = ROOT / "assets" / "art" / "living"
TABLES = ROOT / "crates" / "dinoshark_game" / "src" / "living" / "drawn.rs"
NOTE = "Generato da tools/living_art.py: non modificarlo a mano."

# I fogli: il nome e i disegni che contiene.
SHEETS = {
    "palm": [palms.living_palm],
    "beach": [sand.living, sea.living],
    "beach_front": [sand.living_front],
    "oak": [forest.living_oak],
    "forest": [forest.living, partial(things.living, name="FOREST")],
    "forest_front": [forest.living_front],
    "fir": [snow.living_fir],
    "snow": [snow.living, partial(things.living, name="SNOW")],
    "snow_front": [snow.living_front],
    "title_palm": [scenery.palm],
    "title_fern": [scenery.fern],
}


def cycle(name, count, spots):
    """Le forme di un ciuffo, a turno, una ogni due girata: (nome, x, y, grandezza, girato)."""
    return [(f"{name}_{index % count}", x, y, size, index % 2 == 1) for index, (x, y, size) in enumerate(spots)]


CHIMNEY, POND = things.CHIMNEY, things.POND


def cabin(name):
    """Il fumo della casetta e i riflessi del laghetto."""
    return [(f"{name}_SMOKE", *CHIMNEY, 1.0, False), (f"{name}_LAKE", *POND, 1.0, False)]


# Per ogni posto, i gruppi: il piano a cui stanno attaccati, il foglio, quanto è profondo il piano sotto
# lo zero delle sue misure, e che cosa c'è.
GROVES = {
    "BEACH": [
        (6, "beach", 208, [("BOAT", *sea.BOAT, 1.0, False), ("GULLS_0", 420, -62, 1.0, False),
                           ("GULLS_1", 1500, -88, 0.8, True)]),
        (7, "palm", 576, [("PALM", x, y, size, index % 4 == 2) for index, (x, y, size) in enumerate(sand.PALMS)]),
        (7, "beach", 576, cycle("SAND_GRASS", 3, [(x, sand.BACK(x) + 16, size / 34) for x, size in sand.BACK_GRASS])),
        (8, "beach", 576, cycle("SAND_GRASS", 3, [(x, sand.FRONT(x) + 7, size / 34) for x, size in sand.FRONT_GRASS])),
        (9, "beach_front", 96, cycle("NEAR_GRASS", 2, [(x, 98, size / 80) for x, size, lean in sand.NEAR_GRASS])),
    ],
    "FOREST": [
        (4, "forest", 448, cabin("FOREST")),
        (5, "oak", 576, [("OAK", x, forest.BACK(x) + 6, size, index % 2 == 1) for index, (x, size) in enumerate(forest.OAKS)]),
        (5, "forest", 576, cycle("TUFT", 3, [(x, forest.BACK(x) + 10, size / 28) for x, size in forest.BACK_TUFTS])
         + [(f"FIREFLIES_{index % 2}", x, forest.BACK(x) + 10, 0.8, False) for index, x in enumerate((480, 1000, 1520, 1980))]),
        (6, "forest", 576, cycle("TUFT", 3, [(x, forest.FRONT(x) + 8, size / 28) for x, size in forest.FRONT_TUFTS])
         + [(f"FLOWER_{index % 4}", x, y + r * 2.8, r / 4.3, False) for index, (x, y, r) in enumerate(forest.flowers()) if index % 3 == 0]
         + [(f"FIREFLIES_{index % 2}", x, forest.FRONT(x) + 20, 1.0, False) for index, x in enumerate((230, 760, 1260, 1700))]
         + [("BUTTERFLY_0", 520, 352, 1.0, False), ("BUTTERFLY_1", 880, 340, 0.85, False),
            ("BUTTERFLY_1", 1420, 350, 1.0, True), ("BUTTERFLY_0", 1900, 344, 0.9, True)]),
        (7, "forest_front", 96, cycle("NEAR_TUFT", 2, [(x, 98, size / 76) for x, size, lean in forest.NEAR_TUFTS])),
    ],
    "SNOW": [
        (4, "snow", 448, cabin("SNOW")),
        (5, "fir", 576, [("FIR", x, snow.BACK(x) + 8, size, index in (1, 2)) for index, (x, size) in enumerate(snow.FIRS)]),
        (5, "snow", 576, cycle("STRAW", 3, [(x, snow.BACK(x) + 12, size / 22) for x, size in snow.BACK_STRAW])
         + [("SCARF", x, snow.BACK(x) + 13, size / 24, False) for x, size in snow.SNOWMEN]),
        (6, "snow", 576, cycle("STRAW", 3, [(x, snow.FRONT(x) + 16, size / 22) for x, size in snow.FRONT_STRAW])),
        (7, "snow_front", 96, [("NEAR_BOUGHS", x, 96, size, index % 2 == 1) for index, (x, size) in enumerate(snow.NEAR_BOUGHS)]),
    ],
}


def groves():
    """Le tabelle dei gruppi."""
    for place, groups in GROVES.items():
        yield f"pub const {place}: &[Grove] = &["
        for layer, sheet, depth, plants in groups:
            yield f'Grove {{ layer: {layer}, sheet: "art/living/{sheet}.svg", plants: &['
            for name, x, y, scale, flipped in plants:
                # Dal centro del bordo in basso del piano.
                yield (f"Plant {{ pieces: {name}, at: Vec2::new({real(x - 1024)}, {real(depth - y)}), "
                       f"scale: {real(scale)}, flipped: {str(flipped).lower()} }},")
            yield "] },"
        yield "];"


if __name__ == "__main__":
    ART.mkdir(parents=True, exist_ok=True)
    TABLES.parent.mkdir(parents=True, exist_ok=True)
    out = [f"//! I pezzi di quello che vive nello sfondo, e dove sta. Generato da `tools/living_art.py`: non modificarlo a mano.", "", "use bevy::math::Vec2;", "",
           "use super::{Grove, Hour, Piece, Plant, Stir};", ""]
    pieces = 0
    for name, draws in SHEETS.items():
        rig = Rig(NOTE)
        for draw in draws:
            draw(rig)
        (ART / f"{name}.svg").write_text(rig.svg())
        pieces += len(rig.pieces)
        out.append(rig.rust())
    TABLES.write_text("\n".join([*out, *groves()]) + "\n")
    print(f"{len(SHEETS)} fogli in {ART}, {pieces} pezzi in {TABLES}")
