"""Compone i livelli a caratteri da terreno, piattaforme e oggetti, controllando che ogni animaletto
che cammina abbia la terra sotto i piedi (ADR 0023). I primi livelli del bosco e della neve sono
disegnati a mano qui sotto; gli altri sono composti da `compose` a partire da un seme, sempre lo
stesso, e il test `playable` del core controlla che si possano finire.

Uso: python3 tools/level_grid.py <nome> > assets/levels/<nome>.txt
     python3 tools/level_grid.py --all   (riscrive tutti i livelli generati)"""

import random
import sys
from pathlib import Path

W, H = 72, 9


def build(pits, platforms, things):
    grid = [["."] * W for _ in range(H)]
    for r in (7, 8):
        for x in range(W):
            grid[r][x] = "#"
    for x0, x1, kind in pits:
        for x in range(x0, x1 + 1):
            grid[7][x] = "=" if kind == "bridge" else "."
            grid[8][x] = "."
    for r, x0, x1, c in platforms:
        for x in range(x0, x1 + 1):
            grid[r][x] = c
    for r, x, c in things:
        assert grid[r][x] == ".", (r, x, c, grid[r][x])
        grid[r][x] = c
        if c in "GLRP":
            assert grid[r + 1][x] in "#", f"{c} in ({r}, {x}) non ha terra sotto"
    return "\n".join("".join(row) for row in grid) + "\n"


# Gli animaletti che camminano in ogni posto; il diavoletto D vola dappertutto.
WALKERS = {"spiaggia": "GL", "bosco": "RL", "neve": "P"}


def spaced(rng, columns, count, gap):
    """Fino a `count` colonne a caso tra `columns`, ognuna ad almeno `gap` dalle altre: niente
    animaletti ammucchiati."""
    chosen = []
    for column in rng.sample(columns, len(columns)):
        if all(abs(column - other) >= gap for other in chosen):
            chosen.append(column)
        if len(chosen) == count:
            break
    return sorted(chosen)


def compose(place, seed):
    """Un livello del posto, sempre uguale per lo stesso seme: tratti piani, buche strette,
    scalinate e ponti in alto, con cibi e animaletti sparsi come nei livelli disegnati a mano."""
    rng = random.Random(f"{place}-{seed}")
    pits, platforms, things = [], [], [(6, 1, "S"), (6, 70, "B")]
    taken = set()  # colonne del terreno già usate da buche o piattaforme basse
    x = 5
    while x < 62:
        kind = rng.choice(["flat", "pit", "stairs", "stairs", "bridge"])
        if kind == "flat":
            width = rng.randint(4, 7)
            things.append((6, x + 1, "*"))
            things.append((6 - rng.randint(0, 2), x + width - 1, "*"))
        elif kind == "pit":
            width = rng.randint(2, 3)
            pits.append((x + 1, x + width, rng.choice(["pit", "bridge"])))
            taken.update(range(x, x + width + 2))
            things.append((5 - rng.randint(0, 1), x + 1 + width // 2, "*"))
            width += 2
        elif kind == "stairs":
            # Uno scalino a due righe dal terreno e uno più alto, sfalsati.
            first = rng.randint(3, 4)
            platforms.append((5, x, x + first - 1, "#"))
            things.append((4, x + first // 2, "*"))
            things.append((6, x + first, "*"))
            second = rng.randint(3, 4)
            start = x + first + rng.randint(1, 2)
            platforms.append((4 - rng.randint(0, 1), start, start + second - 1, "#"))
            things.append((1, start + second // 2, "*"))
            width = start + second - x
        else:
            # Un ponte arcobaleno sospeso tra due pilastri raggiungibili.
            span = rng.randint(4, 6)
            platforms.append((5, x, x + 2, "#"))
            platforms.append((3, x + 3, x + 3 + span - 1, "="))
            platforms.append((5, x + 3 + span, x + 5 + span, "#"))
            things.append((2, x + 3 + span // 2, "*"))
            things.append((4, x + 1, "*"))
            things.append((6, x + 4 + span // 2, "*"))
            width = span + 6
        x += width + rng.randint(1, 3)
    # Gli animaletti: chi cammina sta sul terreno, lontano dalle buche e dalla partenza.
    walkers = WALKERS[place]
    ground = [column for column in range(8, 66) if column not in taken]
    for column in spaced(rng, ground, 7, 4):
        things.append((6, column, rng.choice(walkers)))
    for column in spaced(rng, list(range(12, 64)), 3, 8):
        things.append((rng.randint(1, 4), column, "D"))
    grid = [["."] * W for _ in range(H)]
    for r, x0, x1, c in platforms:
        for column in range(x0, x1 + 1):
            grid[r][column] = c
    things = [(r, column, c) for r, column, c in things if grid[r][column] == "."]
    # Una sola cosa per casella: la prima vince.
    unique = {}
    for r, column, c in things:
        unique.setdefault((r, column), c)
    return build(pits, platforms, [(r, column, c) for (r, column), c in unique.items()])


LEVELS = {
    "bosco-1": build(
        pits=[(14, 16, "bridge"), (31, 33, "pit"), (50, 52, "bridge")],
        platforms=[
            (5, 6, 8, "#"), (4, 11, 13, "#"), (3, 17, 20, "#"), (3, 21, 26, "="), (3, 27, 29, "#"),
            (5, 22, 25, "#"), (4, 36, 39, "#"), (2, 41, 44, "#"), (5, 45, 47, "#"),
            (3, 53, 55, "#"), (3, 56, 60, "="), (3, 61, 63, "#"), (5, 64, 66, "#"),
        ],
        things=[
            (6, 1, "S"), (6, 4, "*"), (4, 7, "*"), (6, 9, "R"), (3, 12, "*"), (6, 15, "*"),
            (2, 18, "*"), (2, 23, "D"), (2, 28, "*"), (4, 24, "L"), (6, 20, "R"), (6, 27, "*"),
            (4, 32, "D"), (6, 35, "*"), (3, 37, "R"), (1, 42, "*"), (6, 40, "*"), (4, 46, "*"),
            (6, 44, "L"), (5, 51, "D"), (2, 54, "*"), (1, 58, "D"), (2, 62, "R"), (6, 57, "*"),
            (4, 65, "*"), (6, 61, "R"), (6, 67, "*"), (6, 70, "B"),
        ],
    ),
    "neve-1": build(
        pits=[(11, 12, "pit"), (24, 27, "bridge"), (40, 42, "pit"), (57, 59, "bridge")],
        platforms=[
            (5, 4, 6, "#"), (5, 14, 17, "#"), (4, 19, 21, "#"), (3, 23, 28, "="), (3, 29, 31, "#"),
            (5, 33, 36, "#"), (4, 44, 47, "#"), (2, 49, 52, "#"), (3, 54, 56, "#"), (5, 62, 65, "#"),
        ],
        things=[
            (6, 1, "S"), (4, 5, "*"), (6, 8, "P"), (6, 10, "*"), (4, 15, "P"), (3, 20, "*"),
            (5, 12, "D"), (2, 25, "D"), (2, 30, "*"), (6, 22, "*"), (6, 29, "P"), (4, 34, "*"),
            (6, 37, "P"), (5, 41, "D"), (3, 45, "P"), (1, 50, "*"), (6, 47, "*"), (2, 55, "*"),
            (6, 52, "P"), (5, 58, "D"), (4, 63, "P"), (6, 61, "*"), (6, 66, "*"), (6, 68, "*"),
            (6, 70, "B"),
        ],
    ),
}

# I semi scelti: livelli vari, che il test `playable` sa finire.
SEEDS = {
    "spiaggia": {2: 1, 3: 2, 4: 3, 5: 4},
    "bosco": {2: 1, 3: 2, 4: 3, 5: 4},
    "neve": {2: 1, 3: 2, 4: 3, 5: 4},
}
for place, seeds in SEEDS.items():
    for number, seed in seeds.items():
        LEVELS[f"{place}-{number}"] = compose(place, seed)

if __name__ == "__main__":
    if sys.argv[1] == "--all":
        directory = Path(__file__).resolve().parent.parent / "assets" / "levels"
        for name, text in LEVELS.items():
            (directory / f"{name}.txt").write_text(text)
    else:
        sys.stdout.write(LEVELS[sys.argv[1]])
