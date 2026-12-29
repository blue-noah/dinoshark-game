"""Genera assets/art/ground/<mondo>/ground_NN.svg: le 16 caselle di terra di ogni mondo, una per ogni
combinazione di lati liberi (cielo o vuoto) attorno alla casella.

NN è la maschera dei lati liberi: 1 sopra, 2 a destra, 4 sotto, 8 a sinistra. Ogni casella ha due
varianti, con i sassolini in punti diversi: ground_NN.svg e ground_NN_b.svg. Il gioco le alterna in
modo irregolare, perché non si veda la ripetizione (docs/guida-pixel-art.md, sezione 11). I lati liberi hanno
il contorno e, dove due lati liberi si incontrano, l'angolo arrotondato; i lati chiusi escono dal
disegno, così le caselle vicine si uniscono senza giunture. Sopra il cielo cresce l'erba, o si
posa la neve, che ricade un po' sui lati liberi.
"""

import sys
from pathlib import Path

TOP, RIGHT, BOTTOM, LEFT = 1, 2, 4, 8
SIZE = 128
OUTSIDE = 24
INSET = 3
RADIUS = 30
GRASS_BASE = 30
GRASS_DIP = 12
GRASS_DRIP = 14
SCALLOP = 16

PALETTES = {
    "beach": dict(
        dirt="#b07a4f", dirt_line="#6e4426", pebble="#9a6640", pebble_light="#c4925f",
        grass="#6cc04a", grass_line="#3f8a32", grass_light="#9be07a", sun="#ffe2b0", shade="#4a2c18",
    ),
    "forest": dict(
        dirt="#8c5b3b", dirt_line="#4e2f1c", pebble="#74472b", pebble_light="#a8744e",
        grass="#4ea94a", grass_line="#2b6a33", grass_light="#8ad472", sun="#fff0c2", shade="#2e1a0e",
    ),
    "snow": dict(
        dirt="#8ea2c0", dirt_line="#4b5b7a", pebble="#7a8dab", pebble_light="#b8c9df",
        grass="#f6fbff", grass_line="#9fb8d6", grass_light="#ffffff", sun="#ffffff", shade="#24304a",
        # La neve è più spessa dell'erba e scende a onde più larghe.
        shape=(40, 16, 20, 26),
    ),
}


def box(mask: int) -> tuple[float, float, float, float]:
    x0 = INSET if mask & LEFT else -OUTSIDE
    x1 = SIZE - INSET if mask & RIGHT else SIZE + OUTSIDE
    y0 = INSET if mask & TOP else -OUTSIDE
    y1 = SIZE - INSET if mask & BOTTOM else SIZE + OUTSIDE
    return x0, y0, x1, y1


def radii(mask: int) -> tuple[float, float, float, float]:
    """Raggi degli angoli in alto a sinistra, in alto a destra, in basso a destra, in basso a sinistra."""
    corner = lambda a, b: RADIUS if mask & a and mask & b else 0
    return corner(TOP, LEFT), corner(TOP, RIGHT), corner(BOTTOM, RIGHT), corner(BOTTOM, LEFT)


def arc(r: float, x: float, y: float) -> str:
    return f" A{r} {r} 0 0 1 {x:g} {y:g}" if r else f" L{x:g} {y:g}"


def rounded(x0, y0, x1, y1, tl, tr, br, bl) -> str:
    return (
        f"M{x0 + tl:g} {y0:g} H{x1 - tr:g}" + arc(tr, x1, y0 + tr)
        + f" V{y1 - br:g}" + arc(br, x1 - br, y1)
        + f" H{x0 + bl:g}" + arc(bl, x0, y1 - bl)
        + f" V{y0 + tl:g}" + arc(tl, x0 + tl, y0) + " Z"
    )


def grass(mask: int) -> str:
    x0, y0, x1, _ = box(mask)
    tl, tr, _, _ = radii(mask)
    right_end = GRASS_BASE + (GRASS_DRIP if mask & RIGHT else 0)
    left_end = GRASS_BASE + (GRASS_DRIP if mask & LEFT else 0)
    path = f"M{x0:g} {y0 + tl:g}" + arc(tl, x0 + tl, y0) + f" H{x1 - tr:g}" + arc(tr, x1, y0 + tr)
    path += f" V{right_end:g}"
    marks = [x for x in range(-2 * SCALLOP, SIZE + 3 * SCALLOP, SCALLOP) if x0 < x < x1]
    marks.reverse()
    path += f" Q{marks[0] + (x1 - marks[0]) / 2:g} {right_end + GRASS_DIP / 2:g} {marks[0]:g} {GRASS_BASE:g}"
    for a, b in zip(marks, marks[1:]):
        path += f" Q{(a + b) / 2:g} {GRASS_BASE + GRASS_DIP:g} {b:g} {GRASS_BASE:g}"
    path += f" Q{(marks[-1] + x0) / 2:g} {left_end + GRASS_DIP / 2:g} {x0:g} {left_end:g} Z"
    return path


# I sassolini di ogni variante: sotto l'erba, e in più quelli dove l'erba non c'è.
SPOTS = [
    ([(30, 74, 11, 7), (92, 98, 9, 6), (64, 52, 6, 4), (104, 64, 5, 3), (40, 110, 8, 5)],
     [(36, 24, 10, 6), (96, 18, 6, 4)]),
    ([(78, 70, 10, 6), (24, 96, 7, 5), (110, 108, 8, 5), (48, 56, 5, 3), (66, 114, 4, 3)],
     [(20, 30, 6, 4), (72, 20, 9, 6), (114, 36, 4, 3)]),
]


def pebbles(mask: int, colors: dict, variant: int = 0) -> str:
    under_grass, elsewhere = SPOTS[variant]
    spots = list(under_grass)
    if not mask & TOP:
        spots += elsewhere
    out = []
    for x, y, rx, ry in spots:
        out.append(f'<ellipse cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{colors["pebble"]}"/>')
        out.append(f'<ellipse cx="{x - rx / 3:g}" cy="{y - ry / 3:g}" rx="{rx / 3:g}" ry="{ry / 4:g}" fill="{colors["pebble_light"]}"/>')
    return "\n    ".join(out)


def tile(mask: int, colors: dict, variant: int = 0) -> str:
    x0, y0, x1, y1 = box(mask)
    body = rounded(x0, y0, x1, y1, *radii(mask))
    parts = [
        f'<path d="{body}" fill="{colors["dirt"]}"/>',
        pebbles(mask, colors, variant),
    ]
    if mask & TOP:
        parts.append('<rect x="-30" y="0" width="188" height="90" fill="url(#sun)" clip-path="url(#body)"/>')
    if mask & BOTTOM:
        parts.append('<rect x="-30" y="70" width="188" height="58" fill="url(#shade)" clip-path="url(#body)"/>')
    parts.append(f'<path d="{body}" fill="none" stroke="{colors["dirt_line"]}" stroke-width="6"/>')
    if mask & TOP:
        tl, tr = radii(mask)[:2]
        parts.append(f'<path d="{grass(mask)}" fill="{colors["grass"]}" stroke="{colors["grass_line"]}" stroke-width="5" stroke-linejoin="round"/>')
        parts.append(
            f'<path d="M{x0 + tl + 4:g} {y0 + 7:g} H{x1 - tr - 4:g}" stroke="{colors["grass_light"]}" stroke-width="4" stroke-linecap="round"/>'
        )
    inner = "\n    ".join(parts)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}">
  <!-- Terra con i lati liberi {mask:04b} (sinistra, sotto, destra, sopra): generato da tools/ground_tiles.py. -->
  <defs>
    <clipPath id="tile"><rect width="{SIZE}" height="{SIZE}"/></clipPath>
    <clipPath id="body"><path d="{body}"/></clipPath>
    <linearGradient id="sun" x1="0" x2="0" y1="0" y2="1">
      <stop offset="0.3" stop-color="{colors["sun"]}" stop-opacity="0.45"/><stop offset="1" stop-color="{colors["sun"]}" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="shade" x1="0" x2="0" y1="0" y2="1">
      <stop offset="0" stop-color="{colors["shade"]}" stop-opacity="0"/><stop offset="1" stop-color="{colors["shade"]}" stop-opacity="0.3"/>
    </linearGradient>
  </defs>
  <g clip-path="url(#tile)">
    {inner}
  </g>
</svg>
"""


def main() -> None:
    for place, colors in PALETTES.items():
        out = Path(sys.argv[1]) / place
        out.mkdir(parents=True, exist_ok=True)
        global GRASS_BASE, GRASS_DIP, GRASS_DRIP, SCALLOP
        GRASS_BASE, GRASS_DIP, GRASS_DRIP, SCALLOP = colors.get("shape", (30, 12, 14, 16))
        for mask in range(16):
            for variant, suffix in enumerate(["", "_b"]):
                (out / f"ground_{mask:02}{suffix}.svg").write_text(tile(mask, colors, variant))


if __name__ == "__main__":
    main()
