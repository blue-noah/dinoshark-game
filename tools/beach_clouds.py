"""Genera assets/art/sky/clouds_near.svg, le nuvole di bosco e neve: cumuli morbidi con la pancia
piatta in ombra. Quelle della spiaggia sono in tools/beach_layers.py.

Ogni nuvola è un mucchio di sbuffi. Tre strati per sbuffo: l'ombra lilla sotto, il corpo chiaro
spostato in alto, un riflesso bianco in alto a sinistra; la base è tagliata piatta e tutto è
sfumato dal gioco, come gli altri piani lontani. Il disegno si ripete in orizzontale: niente tocca i bordi.
"""

import sys
from pathlib import Path

WIDTH, HEIGHT = 2048, 224

# (base, sbuffi (x, y, raggio)) per nuvola.
CLOUDS = [
    (204, [(226, 176, 34), (280, 150, 52), (350, 116, 70), (428, 142, 56), (490, 172, 36),
           (318, 170, 46), (400, 178, 40)]),
    (206, [(864, 186, 24), (904, 166, 38), (952, 180, 28), (884, 192, 22)]),
    (208, [(1442, 178, 32), (1500, 148, 52), (1570, 124, 64), (1644, 152, 50), (1702, 180, 30),
           (1540, 176, 42), (1612, 180, 40)]),
    (120, [(1150, 104, 18), (1178, 92, 26), (1210, 104, 18)]),
]


def cloud(index: int, base: int, puffs: list[tuple[int, int, int]]) -> str:
    top = min(y - r for _, y, r in puffs)
    left = min(x - r for x, _, r in puffs) - 8
    right = max(x + r for x, _, r in puffs) + 8
    shade = "".join(f'<circle cx="{x}" cy="{y}" r="{r}"/>' for x, y, r in puffs)
    body = "".join(
        f'<circle cx="{x}" cy="{y - r * 0.14:.1f}" r="{r * 0.92:.1f}"/>' for x, y, r in puffs
    )
    light = "".join(
        f'<circle cx="{x - r * 0.2:.1f}" cy="{y - r * 0.32:.1f}" r="{r * 0.7:.1f}"/>'
        for x, y, r in puffs
        if r >= 50
    )
    return f"""  <linearGradient id="body{index}" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="{top}" y2="{base}">
    <stop offset="0" stop-color="#ffffff"/><stop offset="0.6" stop-color="#f7f3fc"/><stop offset="1" stop-color="#e2daf1"/>
  </linearGradient>
  <clipPath id="base{index}"><rect x="{left}" y="0" width="{right - left}" height="{base}"/></clipPath>
  <g clip-path="url(#base{index})">
    <g fill="#c8bee0">{shade}</g>
    <g fill="url(#body{index})">{body}</g>
    <g fill="url(#light)">{light}</g>
  </g>
"""


def main() -> None:
    out = Path(sys.argv[1])
    parts = "".join(cloud(i, base, puffs) for i, (base, puffs) in enumerate(CLOUDS))
    out.write_text(
        f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {HEIGHT}">
  <!-- Cumuli morbidi sopra l'orizzonte: generato da tools/beach_clouds.py. Niente tocca i bordi. -->
  <radialGradient id="light"><stop offset="0" stop-color="#ffffff" stop-opacity="0.9"/><stop offset="1" stop-color="#ffffff" stop-opacity="0"/></radialGradient>
{parts}</svg>
"""
    )


if __name__ == "__main__":
    main()
