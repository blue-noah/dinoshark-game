# /// script
# requires-python = ">=3.14"
# dependencies = []
# ///
"""Disegna il ponte arcobaleno del gioco desktop e web, dal disegno a punti (ADR 0080).

Uso: uv run tools/bridge_art.py, che riscrive assets/art/bridge.svg e bridge_end.svg.
Una casella è 128 unità, 4 per ogni punto di amiga/art/pixellab/bridge/bridge.png.
"""

from pathlib import Path

ART = Path(__file__).parent.parent / "assets" / "art"
OUTLINE = "#2b2c4a"
# Ogni fascia: la luce in alto, la tinta e l'ombra in basso.
BANDS = (
    ("red", "#ff7a7f", "#e8404f", "#c8283c"),
    ("orange", "#ffb063", "#fa8a33", "#e56a1f"),
    ("yellow", "#ffec8a", "#ffd23f", "#f5b52c"),
    ("green", "#9be36c", "#5cc043", "#3fa23a"),
    ("blue", "#7fb2ff", "#4a80ea", "#345fc4"),
    ("violet", "#c489f0", "#9a4fd0", "#7a34ae"),
)
EDGE, BAND = 16, 12
BOTTOM = EDGE + BAND * len(BANDS)
# I ciuffi della nuvoletta: centro e raggio. L'ultima fila sta davanti.
PUFFS = ((31, 72, 21), (71, 61, 24), (99, 76, 20), (23, 89, 15), (66, 90, 20), (104, 91, 15))


def star(x: float, y: float, size: float) -> str:
    near = size * 0.15
    return (
        f'<path d="M{x} {y - size} Q{x + near} {y - near} {x + size} {y} Q{x + near} {y + near} {x} {y + size} '
        f'Q{x - near} {y + near} {x - size} {y} Q{x - near} {y - near} {x} {y - size} Z"/>'
    )


def bands() -> tuple[str, str]:
    """Le sfumature e le fasce: tutto orizzontale, così le caselle si uniscono senza giunture."""
    defs = [
        '<linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff"/>'
        '<stop offset="1" stop-color="#ffeccb"/></linearGradient>',
        '<linearGradient id="glow" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff6d6" '
        'stop-opacity="0.55"/><stop offset="1" stop-color="#fff6d6" stop-opacity="0"/></linearGradient>',
    ]
    body = [
        f'<rect y="{BOTTOM}" width="128" height="22" fill="url(#glow)"/>',
        f'<rect width="128" height="{EDGE}" fill="url(#edge)"/>',
    ]
    for index, (name, light, colour, shade) in enumerate(BANDS):
        defs.append(
            f'<linearGradient id="{name}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{light}"/>'
            f'<stop offset="0.35" stop-color="{colour}"/><stop offset="0.7" stop-color="{colour}"/>'
            f'<stop offset="1" stop-color="{shade}"/></linearGradient>'
        )
        body.append(
            f'<rect y="{EDGE + BAND * index}" width="128" height="{BAND}" fill="url(#{name})"/>'
        )
    body.append(f'<rect y="{BOTTOM}" width="128" height="4" fill="#fff2d8"/>')
    stars = star(34, 34, 7) + star(94, 58, 7) + star(62, 82, 4)
    body.append(f'<g fill="#ffffff" opacity="0.9">{stars}</g>')
    return "\n    ".join(defs), "\n  ".join(body)


def cloud() -> tuple[str, str]:
    circles = "".join(f'<circle cx="{x}" cy="{y}" r="{r}"/>' for x, y, r in PUFFS)
    defs = (
        '<linearGradient id="puff" gradientUnits="userSpaceOnUse" x1="0" y1="40" x2="0" y2="108">'
        '<stop offset="0" stop-color="#ffffff"/><stop offset="0.55" stop-color="#fff6ea"/>'
        '<stop offset="1" stop-color="#ffdbe6"/></linearGradient>\n    '
        f'<clipPath id="inside">{circles}</clipPath>'
    )
    # L'ombra rosa è quello che resta sotto ai ciuffi alzati di qualche unità.
    lifted = "".join(f'<circle cx="{x}" cy="{y - 8}" r="{r}"/>' for x, y, r in PUFFS)
    body = f"""<g fill="{OUTLINE}" stroke="{OUTLINE}" stroke-width="9">{circles}</g>
  <g fill="url(#puff)">{circles}</g>
  <g clip-path="url(#inside)">
    <rect y="66" width="128" height="50" fill="#f590ba"/>
    <g fill="url(#puff)">{lifted}<rect x="20" y="72" width="88" height="12"/></g>
    <g fill="none" stroke="#f7a8c6" stroke-width="3.6" stroke-linecap="round">
      <path d="M49 62 Q50 76 62 80"/><path d="M93 66 Q89 78 79 82"/>
    </g>
    <g fill="none" stroke="#ffffff" stroke-width="4" stroke-linecap="round">
      <path d="M57 50 Q63 42 72 42"/><path d="M17 66 Q21 57 29 56"/>
    </g>
  </g>"""
    return defs, body


def svg(comment: str, defs: str, body: str) -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <!-- Generato da tools/bridge_art.py: non modificarlo a mano. {comment} -->
  <defs>
    {defs}
  </defs>
  {body}
</svg>
"""


def main() -> None:
    defs, body = bands()
    tile = svg("Un pezzo di ponte arcobaleno: si ripete in orizzontale.", defs, body)
    (ART / "bridge.svg").write_text(tile, encoding="utf-8")
    more, puffs = cloud()
    end = svg(
        "Il capo sinistro, con la nuvoletta; il destro è lo stesso disegno girato.",
        f"{defs}\n    {more}",
        f"{body}\n  {puffs}",
    )
    (ART / "bridge_end.svg").write_text(end, encoding="utf-8")


if __name__ == "__main__":
    main()
