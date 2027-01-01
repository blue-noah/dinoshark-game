# /// script
# requires-python = ">=3.14"
# dependencies = []
# ///
"""Disegna il sole del gioco desktop e web, dal disegno a punti (ADR 0084 e 0086).

Uso: uv run tools/sun_art.py, che riscrive in assets/art i raggi, sun_rays.svg, e il viso, sun.svg e sun_wink.svg,
e in assets/art/score il sole intero che fa capolino dal cartello della sera (ADR 0089).
Il gioco moltiplica il disegno per la luce dell'ora: qui il disco è quasi bianco, e raggi e viso sono solo più
carichi di lui. Un punto di amiga/art/pixellab/sun/sun.png vale UNIT unità, con il sole al centro di 256.
"""

from math import cos, pi, sin
from pathlib import Path

ART = Path(__file__).parent.parent / "assets" / "art"
CENTRE, UNIT = 128, 4.4
DISC = 9.6 * UNIT
# Dodici raggi grandi e dodici piccoli in mezzo: fin dove arrivano, e quanto è larga la loro base in gradi.
LONG, SHORT = (14.2 * UNIT, 17), (12.6 * UNIT, 13)
INK = "#d9792b"


def at(radius: float, degrees: float) -> str:
    turn = degrees * pi / 180
    return f"{CENTRE + radius * sin(turn):.1f} {CENTRE - radius * cos(turn):.1f}"


def ray(degrees: float, reach: float, width: float) -> str:
    """Un raggio a goccia: i fianchi rientrano appena e la punta è tonda."""
    base, tip = DISC - 3, reach - 3
    left, right = degrees - width, degrees + width
    return (
        f"M{at(base, left)} Q{at(reach * 0.84, degrees - width * 0.42)} {at(tip, degrees - 2.4)} "
        f"Q{at(reach + 1, degrees)} {at(tip, degrees + 2.4)} "
        f"Q{at(reach * 0.84, degrees + width * 0.42)} {at(base, right)} Z"
    )


def rays(size: tuple[float, float], first: float) -> str:
    return " ".join(ray(first + 30 * turn, *size) for turn in range(12))


def point(x: float, y: float) -> str:
    """Un punto del viso, in punti del disegno dal centro del sole."""
    return f"{CENTRE + x * UNIT:.1f} {CENTRE + y * UNIT:.1f}"


def face(wink: bool) -> str:
    line = f'fill="none" stroke="{INK}" stroke-width="5.6" stroke-linecap="round"'
    eyes = "".join(
        f'<path d="M{point(side - 1.9, -1.3)} Q{point(side, -4.9)} {point(side + 1.9, -1.3)}" {line}/>'
        for side in ((-4,) if wink else (-4, 4))
    )
    if wink:
        eyes += f'<path d="M{point(2, -2.4)} Q{point(4, -1.6)} {point(6, -2.8)}" {line}/>'
    cheeks = "".join(
        f'<ellipse cx="{CENTRE + side * 6.3 * UNIT:.1f}" cy="{CENTRE + 1.5 * UNIT:.1f}" rx="6.4" ry="4.4" '
        'fill="#ff9d6b" opacity="0.6"/>'
        for side in (-1, 1)
    )
    smile = f'<path d="M{point(-3.4, 1.6)} Q{point(0, 6.2)} {point(3.4, 1.6)}" {line}/>'
    return cheeks + eyes + smile


HEAD = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">
  <!-- Generato da tools/sun_art.py: non modificarlo a mano. Il gioco lo colora secondo l'ora. -->
"""

TURNING = f"""{HEAD}  <defs>
    <radialGradient id="glow">
      <stop offset="0" stop-color="#fff6dc" stop-opacity="0.75"/>
      <stop offset="0.42" stop-color="#fff0cc" stop-opacity="0.36"/>
      <stop offset="0.7" stop-color="#ffedc4" stop-opacity="0.1"/>
      <stop offset="1" stop-color="#ffedc4" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="rays" gradientUnits="userSpaceOnUse" cx="128" cy="128" r="{LONG[0]:.1f}">
      <stop offset="0.66" stop-color="#ffb545"/>
      <stop offset="1" stop-color="#ffd26b"/>
    </radialGradient>
    <radialGradient id="back" gradientUnits="userSpaceOnUse" cx="128" cy="128" r="{SHORT[0]:.1f}">
      <stop offset="0.7" stop-color="#f79a35"/>
      <stop offset="1" stop-color="#ffbb55"/>
    </radialGradient>
  </defs>
  <circle cx="128" cy="128" r="128" fill="url(#glow)"/>
  <path d="{rays(SHORT, 15)}" fill="url(#back)"/>
  <path d="{rays(LONG, 0)}" fill="url(#rays)"/>
</svg>
"""


def inside(drawing: str) -> str:
    """Il disegno senza l'intestazione e la chiusura."""
    return drawing.removeprefix(HEAD).removesuffix("</svg>\n")


def peeping() -> str:
    """Il sole intero, senza alone, stretto nel riquadro."""
    rays_only = "".join(line for line in inside(TURNING).splitlines(True) if "url(#glow)" not in line)
    head = HEAD.replace("0 0 256 256", "64 64 128 128").replace(" Il gioco lo colora secondo l'ora.", "")
    return f"{head}{rays_only}{inside(disc(False))}</svg>\n"


def disc(wink: bool) -> str:
    return f"""{HEAD}  <defs>
    <radialGradient id="disc" gradientUnits="userSpaceOnUse" cx="116" cy="110" r="62">
      <stop offset="0" stop-color="#ffffff"/>
      <stop offset="0.6" stop-color="#fff7da"/>
      <stop offset="1" stop-color="#ffe3a0"/>
    </radialGradient>
  </defs>
  <circle cx="128" cy="128" r="{DISC:.1f}" fill="url(#disc)" stroke="#ffc65a" stroke-width="2.5"/>
  <path d="M{point(-7.3, -2.6)} Q{point(-5.9, -6.6)} {point(-1.9, -7.7)}" fill="none" stroke="#ffffff" stroke-width="4.6" stroke-linecap="round" opacity="0.9"/>
  {face(wink)}
</svg>
"""


for name, drawing in (("sun_rays", TURNING), ("sun", disc(False)), ("sun_wink", disc(True)), ("score/sun", peeping())):
    (ART / f"{name}.svg").write_text(drawing)
