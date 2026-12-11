"""Genera gli sfondi del bosco e della neve in assets/art/forest e assets/art/snow, e i disegni del
meteo (foglia e fiocco di neve).

Ogni piano è largo 2048 unità e si ripete in orizzontale: i profili sono somme di onde con un numero
intero di periodi sulla larghezza, e ciò che sporge da un bordo viene ripetuto dall'altro.
Stampa dove poggiano gli alberi sul piano di dietro, da copiare in trees.rs.
"""

import math
import random
import sys
from pathlib import Path

WIDTH = 2048


def profile(base: float, waves: list[tuple[int, float, float]]):
    """Un profilo che si ripete: `waves` sono (periodi sulla larghezza, ampiezza, fase)."""

    def y(x: float) -> float:
        return base + sum(a * math.sin(2 * math.pi * k * x / WIDTH + p) for k, a, p in waves)

    return y


def ridge(y, bottom: float, step: int = 8) -> str:
    points = " ".join(f"L{x} {y(x):.1f}" for x in range(0, WIDTH + 1, step))
    return f"M0 {bottom} {points} L{WIDTH} {bottom} Z"


def wrapped(x: float, margin: float):
    """Le copie di una cosa in `x` che servono perché il piano si ripeta senza tagli."""
    out = [x]
    if x < margin:
        out.append(x + WIDTH)
    if x > WIDTH - margin:
        out.append(x - WIDTH)
    return out


def svg(height: int, comment: str, defs: str, body: str) -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}">
  <!-- {comment} Generato da tools/worlds.py. -->
  <defs>
{defs}
  </defs>
{body}
</svg>
"""


def gradient(name: str, top: str, bottom: str) -> str:
    return (
        f'    <linearGradient id="{name}" x1="0" x2="0" y1="0" y2="1">'
        f'<stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>'
    )


# --- il bosco -----------------------------------------------------------------------------------


def peaky(base: float, peaks: list[tuple[float, float, float]]):
    """Un profilo a cime: `peaks` sono (centro, altezza, mezza larghezza), ripetute ai bordi."""

    def y(x: float) -> float:
        top = 0.0
        for cx, h, half in peaks:
            for c in (cx - WIDTH, cx, cx + WIDTH):
                d = abs(x - c) / half
                if d < 1:
                    # spalle morbide e punta arrotondata
                    top = max(top, h * (1 - d) ** 1.4 * (1 - 0.15 * math.exp(-((d * 12) ** 2))))
        return base - top

    return y


def snow_caps(y, peaks: list[tuple[float, float, float]], base: float) -> str:
    caps = []
    for cx, h, half in peaks:
        line = base - h * 0.62
        for c in wrapped(cx, half):
            pts = [(x, y(x)) for x in range(int(c - half), int(c + half) + 1, 4) if y(x) < line]
            if not pts:
                continue
            edge = " ".join(f"L{x} {min(py, line + 7 * math.sin(x / 7)):.1f}" for x, py in pts)
            caps.append(f'<path d="M{pts[0][0]} {line:.1f} {edge} L{pts[-1][0]} {line:.1f} Z"/>')
    return "".join(caps)


def mountains(snowy: bool) -> str:
    if snowy:
        far_peaks = [(150, 150, 260), (620, 120, 220), (1050, 170, 300), (1500, 110, 200), (1880, 140, 260)]
        near_peaks = [(380, 120, 220), (840, 90, 180), (1300, 130, 240), (1720, 100, 200)]
        far, near = peaky(200, far_peaks), peaky(224, near_peaks)
        defs = "\n".join([gradient("far", "#aebfe2", "#d6e0f2"), gradient("near", "#8ea6d4", "#c5d4ee")])
        body = [
            f'  <path d="{ridge(far, 240)}" fill="url(#far)"/>',
            f'  <g fill="#f4f8ff" opacity="0.9">{snow_caps(far, far_peaks, 200)}</g>',
            f'  <path d="{ridge(near, 240)}" fill="url(#near)"/>',
            f'  <g fill="#ffffff">{snow_caps(near, near_peaks, 224)}</g>',
        ]
        return svg(240, "Cime innevate lontane nella foschia; i bordi combaciano.", defs, "\n".join(body))
    far = profile(120, [(2, 34, 0.4), (5, 26, 1.9), (9, 12, 0.3)])
    near = profile(150, [(3, 40, 2.2), (7, 18, 0.9), (13, 7, 1.3)])
    defs = "\n".join([gradient("far", "#b7c4e4", "#d6dff0"), gradient("near", "#93a8d2", "#c3d1ea")])
    body = [f'  <path d="{ridge(far, 240)}" fill="url(#far)"/>', f'  <path d="{ridge(near, 240)}" fill="url(#near)"/>']
    return svg(240, "Montagne lontane nella foschia; i bordi combaciano.", defs, "\n".join(body))


def hills() -> str:
    y = profile(64, [(2, 18, 0.7), (4, 14, 2.4), (9, 6, 0.1)])
    rnd = random.Random(7)
    trees = []
    for _ in range(70):
        x = rnd.uniform(0, WIDTH)
        r = rnd.uniform(7, 13)
        for cx in wrapped(x, r):
            trees.append(f'<circle cx="{cx:.0f}" cy="{y(x) + rnd.uniform(4, 30):.0f}" r="{r:.1f}"/>')
    defs = gradient("hill", "#9fd08f", "#7fb87a")
    body = f'  <path d="{ridge(y, 384)}" fill="url(#hill)"/>\n  <g fill="#6aa86a" opacity="0.7">{"".join(trees)}</g>'
    return svg(384, "Colline verdi con boschetti, all'orizzonte.", defs, body)


# I boschi lontani sono più alti delle colline: le chiome e le punte degli abeti hanno un margine sopra
# di sé, così non vengono tagliate dal bordo del disegno.
WOODS_HEIGHT = 448
WOODS_MARGIN = WOODS_HEIGHT - 384


def treeline() -> str:
    y = profile(46 + WOODS_MARGIN, [(3, 8, 1.1), (6, 5, 0.2)])
    rnd = random.Random(11)
    back, front, light = [], [], []
    x = 0.0
    while x < WIDTH:
        r = rnd.uniform(22, 36)
        top = y(x) - r * 0.4
        for cx in wrapped(x, r):
            back.append(f'<circle cx="{cx:.0f}" cy="{top:.0f}" r="{r:.0f}"/>')
            light.append(f'<circle cx="{cx - r * 0.3:.0f}" cy="{top - r * 0.35:.0f}" r="{r * 0.45:.0f}"/>')
        x += r * 1.3
    x = 30.0
    while x < WIDTH:
        r = rnd.uniform(18, 28)
        for cx in wrapped(x, r):
            front.append(f'<circle cx="{cx:.0f}" cy="{y(x) + 22:.0f}" r="{r:.0f}"/>')
        x += r * 1.5
    defs = gradient("wood", "#4c9a5c", "#2f7046")
    body = (
        f'  <path d="{ridge(y, WOODS_HEIGHT)}" fill="url(#wood)"/>\n'
        f'  <g fill="#4c9a5c">{"".join(back)}</g>\n'
        f'  <g fill="#6cb874" opacity="0.6">{"".join(light)}</g>\n'
        f'  <g fill="#3f8a50">{"".join(front)}</g>'
    )
    return svg(WOODS_HEIGHT, "Il bosco fitto lontano: chiome tonde una dietro l'altra.", defs, body)


def meadow_back():
    y = profile(316, [(2, 12, 0.3), (5, 9, 2.0), (11, 3, 0.7)])
    defs = gradient("meadow-back", "#86cb6c", "#5ea653")
    body = f'  <path d="{ridge(y, 576)}" fill="url(#meadow-back)"/>'
    return svg(576, "Il prato dietro gli alberi; il profilo combacia ai bordi.", defs, body), y


def flowers(rnd: random.Random, y, count: int, depth: tuple[float, float]) -> str:
    out = []
    for _ in range(count):
        x = rnd.uniform(0, WIDTH)
        fy = y(x) + rnd.uniform(*depth)
        color = rnd.choice(["#ffffff", "#ffe066", "#ff9ec4", "#c9a7ff"])
        for cx in wrapped(x, 8):
            out.append(
                f'<g transform="translate({cx:.0f} {fy:.0f})"><path d="M0 0 V10" stroke="#3f8a32" stroke-width="2"/>'
                + "".join(
                    f'<circle cx="{4 * math.cos(a):.1f}" cy="{4 * math.sin(a):.1f}" r="3.2" fill="{color}"/>'
                    for a in (0, 1.257, 2.513, 3.77, 5.027)
                )
                + '<circle r="2.2" fill="#f2a516"/></g>'
            )
    return "".join(out)


def mushroom(x: float, y: float, s: float) -> str:
    return (
        f'<g transform="translate({x:.0f} {y:.0f}) scale({s:.2f})">'
        '<path d="M-6 0 C-6 -12 -5 -18 -4 -20 L4 -20 C5 -18 6 -12 6 0 Z" fill="#fbf1dc" stroke="#7a5438" stroke-width="2.5"/>'
        '<path d="M-20 -18 C-20 -36 20 -36 20 -18 Z" fill="#e5484d" stroke="#7a2a2a" stroke-width="2.5" stroke-linejoin="round"/>'
        '<circle cx="-9" cy="-25" r="3.5" fill="#fff"/><circle cx="5" cy="-29" r="3" fill="#fff"/><circle cx="11" cy="-21" r="2.5" fill="#fff"/>'
        "</g>"
    )


def meadow() -> str:
    y = profile(356, [(3, 10, 1.4), (7, 6, 0.5)])
    rnd = random.Random(5)
    grass = []
    for _ in range(26):
        x = rnd.uniform(0, WIDTH)
        for cx in wrapped(x, 30):
            grass.append(f'<use href="#tuft" transform="translate({cx:.0f} {y(x) + 4:.0f}) scale({rnd.uniform(0.6, 1.0):.2f})"/>')
    shrooms = []
    for x in (420, 1130, 1610):
        shrooms.append(mushroom(x, y(x) + 10, 1.0))
        shrooms.append(mushroom(x + 26, y(x + 26) + 14, 0.6))
    defs = "\n".join(
        [
            gradient("meadow", "#74c060", "#4f9a48"),
            '    <g id="tuft"><path d="M0 0 C-4 -20 -14 -34 -24 -40 M0 0 C0 -24 4 -40 10 -50 M0 0 C6 -18 18 -28 28 -32" '
            'fill="none" stroke="#3f8a32" stroke-width="5" stroke-linecap="round"/></g>',
        ]
    )
    body = (
        f'  <path d="{ridge(y, 576)}" fill="url(#meadow)"/>\n'
        f'  <g>{"".join(grass)}</g>\n  <g>{flowers(rnd, y, 60, (6, 60))}</g>\n  <g>{"".join(shrooms)}</g>'
    )
    return svg(576, "Il prato davanti agli alberi, con fiori e funghi; il profilo combacia ai bordi.", defs, body)


TREE_TRUNK = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-40 -200 80 200">
  <!-- Il tronco di un albero del bosco: la base è al centro del bordo in basso, la chioma va in (0, -186). Generato da tools/worlds.py. -->
  <defs>
    <linearGradient id="bark" x1="0" x2="1" y1="0" y2="0">
      <stop offset="0" stop-color="#6b4528"/><stop offset="0.5" stop-color="#9a6a42"/><stop offset="1" stop-color="#6b4528"/>
    </linearGradient>
  </defs>
  <path d="M-16 0 C-10 -40 -12 -120 -8 -196 L8 -196 C12 -120 10 -40 16 0 Z" fill="url(#bark)" stroke="#4a2e1a" stroke-width="4" stroke-linejoin="round"/>
  <path d="M-10 -0 C-20 -4 -30 -2 -36 0 M10 0 C20 -4 30 -2 36 0" stroke="#4a2e1a" stroke-width="6" stroke-linecap="round"/>
  <path d="M4 -110 C16 -126 24 -140 26 -160" fill="none" stroke="#7a5034" stroke-width="9" stroke-linecap="round"/>
  <g stroke="#5a3a22" stroke-width="2.5" stroke-linecap="round" opacity="0.7">
    <path d="M-4 -40 V-56"/><path d="M3 -80 V-92"/><path d="M-3 -130 V-144"/>
  </g>
</svg>
"""


def tree_crown() -> str:
    blobs = [(-62, 10, 52), (58, 14, 50), (0, -40, 66), (-40, -54, 46), (44, -50, 48), (0, 22, 56), (-82, -22, 36), (84, -18, 36)]
    shapes = "".join(f'<circle cx="{x}" cy="{y}" r="{r}"/>' for x, y, r in blobs)
    lights = "".join(f'<circle cx="{x - r * 0.3:.0f}" cy="{y - r * 0.35:.0f}" r="{r * 0.5:.0f}"/>' for x, y, r in blobs)
    apples = "".join(f'<circle cx="{x}" cy="{y}" r="7"/>' for x, y in [(-50, 26), (30, -10), (70, 30), (-20, -70)])
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="-130 -120 260 220">
  <!-- La chioma tonda di un albero del bosco: ruota intorno al centro. Generato da tools/worlds.py. -->
  <g fill="#3f8f4c" stroke="#2a6436" stroke-width="5">{shapes}</g>
  <g fill="#3f8f4c">{shapes}</g>
  <g fill="#62b465" opacity="0.7">{lights}</g>
  <g fill="#ff7a59" stroke="#b5452e" stroke-width="2">{apples}</g>
</svg>
"""


# --- la neve ------------------------------------------------------------------------------------


def pine(x: float, y: float, h: float, color: str, snow: bool) -> str:
    """Un abete stilizzato con la base in (x, y), alto h."""
    w = h * 0.42
    tiers = []
    for i in range(3):
        top = y - h + i * h * 0.24
        bottom = y - h * 0.08 - (2 - i) * h * 0.22
        half = w * (0.55 + 0.25 * i)
        tiers.append(f'<path d="M{x:.1f} {top:.1f} L{x + half:.1f} {bottom:.1f} L{x - half:.1f} {bottom:.1f} Z" fill="{color}"/>')
        if snow:
            tiers.append(
                f'<path d="M{x:.1f} {top:.1f} L{x + half * 0.45:.1f} {top + (bottom - top) * 0.45:.1f} '
                f'Q{x:.1f} {top + (bottom - top) * 0.3:.1f} {x - half * 0.45:.1f} {top + (bottom - top) * 0.45:.1f} Z" fill="#ffffff"/>'
            )
    return "".join(tiers)


def slopes() -> str:
    y = profile(60, [(2, 20, 1.7), (5, 12, 0.6), (11, 4, 2.2)])
    rnd = random.Random(3)
    trees = []
    for _ in range(60):
        x = rnd.uniform(0, WIDTH)
        h = rnd.uniform(18, 30)
        for cx in wrapped(x, 12):
            trees.append(pine(cx, y(x) + rnd.uniform(10, 40), h, "#8aa7c2", False))
    defs = gradient("slope", "#f3f8fe", "#d5e2f2")
    body = f'  <path d="{ridge(y, 384)}" fill="url(#slope)"/>\n  <g opacity="0.8">{"".join(trees)}</g>'
    return svg(384, "Pendii innevati lontani, con abeti piccoli.", defs, body)


def pines_far() -> str:
    y = profile(52 + WOODS_MARGIN, [(3, 8, 0.4), (7, 4, 1.6)])
    rnd = random.Random(17)
    trees = []
    x = 0.0
    while x < WIDTH:
        h = rnd.uniform(60, 96)
        for cx in wrapped(x, 30):
            trees.append(pine(cx, y(x) + 10, h, rnd.choice(["#3f6f78", "#477a80", "#386570"]), rnd.random() < 0.5))
        x += rnd.uniform(26, 44)
    defs = gradient("snowfield", "#f0f6fd", "#dbe7f5")
    body = f'  <g>{"".join(trees)}</g>\n  <path d="{ridge(y, WOODS_HEIGHT)}" fill="url(#snowfield)"/>'
    return svg(WOODS_HEIGHT, "Il bosco di abeti innevati lontano.", defs, body)


def snow_back():
    y = profile(318, [(2, 10, 1.0), (5, 8, 2.6), (12, 3, 0.2)])
    defs = gradient("snow-back", "#f6faff", "#dce8f6")
    body = f'  <path d="{ridge(y, 576)}" fill="url(#snow-back)"/>'
    return svg(576, "La neve dietro gli abeti; il profilo combacia ai bordi.", defs, body), y


def rock(x: float, y: float, s: float) -> str:
    return (
        f'<g transform="translate({x:.0f} {y:.0f}) scale({s:.2f})">'
        '<path d="M-30 0 C-30 -18 -18 -30 0 -30 C20 -30 32 -16 32 0 Z" fill="#8ea2c0" stroke="#4b5b7a" stroke-width="3"/>'
        '<path d="M-24 -16 C-18 -30 16 -34 26 -16 C14 -22 -10 -22 -24 -16 Z" fill="#ffffff"/></g>'
    )


def snow_front() -> str:
    y = profile(356, [(3, 9, 0.8), (7, 6, 2.1)])
    rnd = random.Random(9)
    sparkles = []
    for _ in range(40):
        x = rnd.uniform(0, WIDTH)
        for cx in wrapped(x, 6):
            sy = y(x) + rnd.uniform(10, 120)
            sparkles.append(f'<path d="M{cx:.0f} {sy - 5:.0f} V{sy + 5:.0f} M{cx - 5:.0f} {sy:.0f} H{cx + 5:.0f}"/>')
    rocks = "".join(rock(x, y(x) + 14, s) for x, s in [(300, 1.0), (980, 0.8), (1500, 1.1)])
    shade = profile(356, [(3, 9, 0.8), (7, 6, 2.1)])
    defs = gradient("drift", "#ffffff", "#dde8f6")
    body = (
        f'  <path d="{ridge(y, 576)}" fill="url(#drift)"/>\n'
        f'  <path d="{ridge(lambda x: shade(x) + 6, 576)}" fill="none" stroke="#c7d7ec" stroke-width="4" opacity="0.6"/>\n'
        f"  <g>{rocks}</g>\n"
        f'  <g stroke="#ffffff" stroke-width="2.5" stroke-linecap="round">{"".join(sparkles)}</g>'
    )
    return svg(576, "Cumuli di neve davanti agli abeti, con sassi innevati; il profilo combacia ai bordi.", defs, body)


def snowy_front() -> str:
    rnd = random.Random(21)
    bushes = []
    for x in (120, 540, 900, 1320, 1780):
        s = rnd.uniform(0.8, 1.1)
        bushes.append(
            f'<g transform="translate({x} 96) scale({s:.2f})">'
            '<path d="M-70 0 C-70 -40 -40 -60 -10 -56 C10 -80 50 -70 60 -40 C80 -36 86 -10 80 0 Z" fill="#2f5e55"/>'
            '<path d="M-60 -26 C-56 -50 -30 -58 -10 -52 C8 -74 44 -66 54 -40 C70 -38 78 -24 76 -16 C56 -30 30 -36 8 -38 C-14 -40 -40 -36 -60 -26 Z" fill="#ffffff"/>'
            "</g>"
        )
    return svg(96, "Cespugli innevati in primo piano: scorrono più veloci del gioco.", "", "  " + "".join(bushes))


PINE_TRUNK = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-24 -70 48 70">
  <!-- Il tronco di un abete: la base è al centro del bordo in basso. Generato da tools/worlds.py. -->
  <path d="M-10 0 L-7 -68 L7 -68 L10 0 Z" fill="#7a5034" stroke="#4a2e1a" stroke-width="4" stroke-linejoin="round"/>
  <ellipse cx="0" cy="-2" rx="22" ry="5" fill="#ffffff" opacity="0.9"/>
</svg>
"""


def pine_crown() -> str:
    tiers = []
    for i, (top, bottom, half) in enumerate([(-130, -30, 52), (-80, 40, 74), (-30, 110, 96)]):
        tiers.append(
            f'<path d="M0 {top} L{half} {bottom} Q0 {bottom + 14} {-half} {bottom} Z" fill="#3c7a6a" stroke="#24524a" stroke-width="5" stroke-linejoin="round"/>'
        )
        tiers.append(
            f'<path d="M0 {top} L{half * 0.5:.0f} {top + (bottom - top) * 0.5:.0f} C{half * 0.2:.0f} {top + (bottom - top) * 0.62:.0f} '
            f'{-half * 0.1:.0f} {top + (bottom - top) * 0.4:.0f} {-half * 0.5:.0f} {top + (bottom - top) * 0.55:.0f} Z" fill="#ffffff"/>'
        )
        tiers.append(
            f'<path d="M{half * 0.95:.0f} {bottom - 2} Q0 {bottom + 12} {-half * 0.95:.0f} {bottom - 2} Q0 {bottom + 2} {half * 0.95:.0f} {bottom - 2} Z" fill="#ffffff"/>'
        )
    star = '<path d="M0 -150 L5 -138 L18 -138 L8 -130 L12 -118 L0 -126 L-12 -118 L-8 -130 L-18 -138 L-5 -138 Z" fill="#ffd23f" stroke="#c9902a" stroke-width="2"/>'
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="-110 -155 220 290">
  <!-- La chioma di un abete innevato: ruota intorno al centro del disegno. Generato da tools/worlds.py. -->
  {"".join(tiers)}
  {star}
</svg>
"""


LEAF = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -16 32 32">
  <!-- Una foglia che cade nel bosco. Generato da tools/worlds.py. -->
  <path d="M-12 10 C-12 -6 0 -14 12 -12 C12 2 4 12 -12 10 Z" fill="#f2a03d" stroke="#b5652a" stroke-width="2.5" stroke-linejoin="round"/>
  <path d="M-12 10 L6 -6" stroke="#b5652a" stroke-width="2" stroke-linecap="round"/>
</svg>
"""

SNOWFLAKE = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -16 32 32">
  <!-- Un fiocco di neve. Generato da tools/worlds.py. -->
  <g stroke="#ffffff" stroke-width="3" stroke-linecap="round">
    <path d="M0 -13 V13 M-11.3 -6.5 L11.3 6.5 M-11.3 6.5 L11.3 -6.5"/>
    <path d="M-4 -10 L0 -6 L4 -10 M-4 10 L0 6 L4 10" stroke-width="2"/>
  </g>
  <circle r="3" fill="#ffffff"/>
</svg>
"""


def bases(y, xs: list[float]) -> list[tuple[int, int]]:
    return [(round(x), round(y(x) + 6)) for x in xs]


def main() -> None:
    root = Path(sys.argv[1])
    forest, snow = root / "forest", root / "snow"
    forest.mkdir(parents=True, exist_ok=True)
    snow.mkdir(parents=True, exist_ok=True)
    (forest / "mountains.svg").write_text(mountains(False))
    (forest / "hills.svg").write_text(hills())
    (forest / "treeline.svg").write_text(treeline())
    back, y = meadow_back()
    (forest / "meadow_back.svg").write_text(back)
    (forest / "meadow.svg").write_text(meadow())
    (forest / "tree_trunk.svg").write_text(TREE_TRUNK)
    (forest / "tree_crown.svg").write_text(tree_crown())
    print("alberi del bosco:", bases(y, [260, 700, 1240, 1690]))
    (snow / "peaks.svg").write_text(mountains(True))
    (snow / "slopes.svg").write_text(slopes())
    (snow / "pines_far.svg").write_text(pines_far())
    back, y = snow_back()
    (snow / "snow_back.svg").write_text(back)
    (snow / "snow_front.svg").write_text(snow_front())
    (snow / "front.svg").write_text(snowy_front())
    (snow / "pine_trunk.svg").write_text(PINE_TRUNK)
    (snow / "pine_crown.svg").write_text(pine_crown())
    print("abeti della neve:", bases(y, [220, 330, 1010, 1560, 1640]))
    (root / "leaf.svg").write_text(LEAF)
    (root / "snowflake.svg").write_text(SNOWFLAKE)


if __name__ == "__main__":
    main()
