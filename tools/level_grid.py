"""Compone un livello a caratteri da terreno, piattaforme e oggetti, controllando che ogni animaletto
che cammina abbia la terra sotto i piedi. Uso: python3 tools/level_grid.py bosco|neve > assets/levels/<nome>.txt"""

import sys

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


LEVELS = {
    "bosco": build(
        pits=[(14, 16, "bridge"), (31, 33, "pit"), (50, 52, "bridge")],
        platforms=[
            (5, 6, 8, "#"), (4, 11, 13, "#"), (3, 17, 20, "#"), (3, 21, 26, "="), (3, 27, 29, "#"),
            (5, 22, 25, "#"), (4, 36, 39, "#"), (2, 41, 44, "#"), (5, 45, 47, "#"),
            (3, 53, 55, "#"), (3, 56, 60, "="), (3, 61, 63, "#"), (5, 64, 66, "#"),
        ],
        things=[
            (6, 1, "S"), (6, 4, "f"), (4, 7, "m"), (6, 9, "R"), (3, 12, "r"), (6, 15, "t"),
            (2, 18, "f"), (2, 23, "D"), (2, 28, "r"), (4, 24, "L"), (6, 20, "R"), (6, 27, "m"),
            (4, 32, "D"), (6, 35, "t"), (3, 37, "R"), (1, 42, "m"), (6, 40, "f"), (4, 46, "r"),
            (6, 44, "L"), (5, 51, "D"), (2, 54, "t"), (1, 58, "D"), (2, 62, "R"), (6, 57, "f"),
            (4, 65, "m"), (6, 61, "R"), (6, 67, "r"), (6, 70, "B"),
        ],
    ),
    "neve": build(
        pits=[(11, 12, "pit"), (24, 27, "bridge"), (40, 42, "pit"), (57, 59, "bridge")],
        platforms=[
            (5, 4, 6, "#"), (5, 14, 17, "#"), (4, 19, 21, "#"), (3, 23, 28, "="), (3, 29, 31, "#"),
            (5, 33, 36, "#"), (4, 44, 47, "#"), (2, 49, 52, "#"), (3, 54, 56, "#"), (5, 62, 65, "#"),
        ],
        things=[
            (6, 1, "S"), (4, 5, "o"), (6, 8, "P"), (6, 10, "n"), (4, 15, "P"), (3, 20, "z"),
            (5, 12, "D"), (2, 25, "D"), (2, 30, "n"), (6, 22, "o"), (6, 29, "P"), (4, 34, "z"),
            (6, 37, "P"), (5, 41, "D"), (3, 45, "P"), (1, 50, "n"), (6, 47, "o"), (2, 55, "z"),
            (6, 52, "P"), (5, 58, "D"), (4, 63, "P"), (6, 61, "o"), (6, 66, "n"), (6, 68, "z"),
            (6, 70, "B"),
        ],
    ),
}

if __name__ == "__main__":
    sys.stdout.write(LEVELS[sys.argv[1]])
