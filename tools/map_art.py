# /// script
# requires-python = ">=3.14"
# dependencies = []
# ///
"""Disegna le sette isole della mappa dei mondi in assets/art/map (ADR 0090).

Uso: uv run tools/map_art.py. Ogni isola ha la casetta di un frutto del colore del suo mondo, e l'ultima è il castello
di nuvole dell'arcobaleno. Sono ridisegnate sulle proposte a punti di amiga/art/pixellab/map: un punto di quei disegni
vale due unità, in un riquadro di 170. Le luci sono già nel disegno: il gioco non aggiunge il volume.
"""

from math import cos, pi, sin
from pathlib import Path

OUT = Path(__file__).parent.parent / "assets" / "art" / "map"
NOTE = "Generato da tools/map_art.py: non modificarlo a mano."
INK = "#2b2c4a"


def gradient(name: str, y1: float, y2: float, *colors: str) -> str:
    """Una sfumatura dall'alto in basso, con i colori a distanze uguali."""
    stops = "".join(
        f'<stop offset="{index / (len(colors) - 1):.2f}" stop-color="{color}"/>' for index, color in enumerate(colors)
    )
    line = f'gradientUnits="userSpaceOnUse" x1="0" y1="{y1}" x2="0" y2="{y2}"'
    return f'    <linearGradient id="{name}" {line}>{stops}</linearGradient>\n'


def glow(name: str, cx: float, cy: float, r: float, *colors: str) -> str:
    """La luce su una forma tonda, dal punto più chiaro."""
    stops = "".join(
        f'<stop offset="{index / (len(colors) - 1):.2f}" stop-color="{color}"/>' for index, color in enumerate(colors)
    )
    ball = f'gradientUnits="userSpaceOnUse" cx="{cx}" cy="{cy}" r="{r}"'
    return f'    <radialGradient id="{name}" {ball}>{stops}</radialGradient>\n'


def shape(path: str, fill: str, width: float = 4.5, extra: str = "") -> str:
    edge = f'stroke="{INK}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"'
    return f'  <path d="{path}" fill="{fill}" {edge}{extra}/>\n'


def line(path: str, color: str, width: float, extra: str = "") -> str:
    edge = f'stroke="{color}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"'
    return f'  <path d="{path}" fill="none" {edge}{extra}/>\n'


def oval(cx: float, cy: float, rx: float, ry: float, fill: str, extra: str = "") -> str:
    return f'  <ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="{fill}"{extra}/>\n'


def clipped(name: str, path: str, body: str) -> str:
    return f'  <clipPath id="{name}"><path d="{path}"/></clipPath>\n  <g clip-path="url(#{name})">\n{body}  </g>\n'


def svg(defs: str, body: str) -> str:
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 170 170">\n'
        f"  <!-- {NOTE} -->\n  <defs>\n{defs}  </defs>\n{body}</svg>\n"
    )


EARTH = (
    "M20 108 V130 C20 143 29 151 42 151 C48 156 57 156 62 152 C69 158 79 158 85 153 "
    "C92 158 101 157 107 152 C113 156 121 155 126 151 C139 151 148 143 148 130 V108 Z"
)
STONES = [
    (32, 131, 8, 6), (47, 143, 9, 6), (62, 134, 7, 5), (77, 146, 9, 6), (90, 135, 8, 5.5),
    (105, 145, 9, 6), (119, 133, 8, 6), (134, 142, 9, 6), (140, 126, 6, 5), (25, 145, 6, 5),
]  # fmt: skip
GRASS = (
    "M20 108 C20 97 48 89 84 89 C120 89 148 97 148 108 C149 114 147 121 142 121 C138 121 137 117 133 118 "
    "C130 125 123 127 119 121 C114 121 113 128 107 128 C102 128 101 123 96 124 C93 131 84 132 80 125 "
    "C75 124 74 129 69 128 C64 128 63 122 58 123 C54 128 47 126 45 120 C40 119 38 124 33 122 C28 121 28 117 26 118 "
    "C21 118 19 113 20 108 Z"
)


def island(defs: str, house: str) -> str:
    """Un'isola sospesa, con la terra e l'erba del gioco, e sopra la casetta."""
    defs += gradient("earth", 112, 156, "#8a5147", "#6b3c40")
    defs += gradient("stone", 124, 150, "#c98a58", "#96583f")
    defs += gradient("grass", 88, 130, "#b6e35a", "#6fc13f")
    defs += gradient("lawn", 92, 118, "#4fa63f", "#67bb45")
    stones = "".join(
        oval(x, y, rx, ry, "url(#stone)", ' stroke="#5a3238" stroke-width="2"')
        + line(f"M{x - rx * 0.5} {y - ry * 0.35} q{rx * 0.4} {-ry * 0.35} {rx * 0.8} 0", "#f0bd84", 1.6)
        for x, y, rx, ry in STONES
    )
    body = f'  <path d="{EARTH}" fill="url(#earth)"/>\n' + clipped("under", EARTH, stones)
    body += line(EARTH, INK, 4.5) + shape(GRASS, "url(#grass)")
    body += oval(84, 105, 54, 11.5, "url(#lawn)")
    body += oval(84, 115, 42, 5, "#2c6b35", ' opacity="0.45"')
    for x, y in ((34, 107), (43, 112), (130, 111), (137, 106)):
        body += line(f"M{x} {y} l-2 -6 M{x} {y} l2.5 -5", "#a9dd58", 2)
    return svg(defs, body + house)


def door(x: float = 84, y: float = 118, scale: float = 1) -> str:
    """Una porticina tonda di legno, con la soglia nel punto `(x, y)`."""
    frame = "M-13 0 V-14 C-13 -31 13 -31 13 -14 V0 Z"
    body = shape(frame, "#a5633f", 4) + shape("M-8.5 0 V-13 C-8.5 -24.5 8.5 -24.5 8.5 -13 V0 Z", "#7a4331", 2.5)
    body += line("M-3 -2 V-19 M3 -2 V-19", "#5d2f28", 1.6) + oval(5.4, -9, 1.7, 1.7, "#ffd84d")
    return f'  <g transform="translate({x} {y}) scale({scale})">\n{body}  </g>\n'


def window(x: float, y: float, r: float = 8) -> str:
    body = f'  <circle cx="{x}" cy="{y}" r="{r}" fill="#ffe79a" stroke="{INK}" stroke-width="6"/>\n'
    body += f'  <circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="#a5633f" stroke-width="2.6"/>\n'
    return body + line(f"M{x - r + 1} {y} H{x + r - 1} M{x} {y - r + 1} V{y + r - 1}", "#a5633f", 2.2)


def chimney(x: float, y: float) -> str:
    """Un tubo di stufa che esce di lato dal punto `(x, y)`."""
    path = f"M{x} {y} C{x + 9} {y} {x + 12} {y - 4} {x + 12} {y - 17}"
    body = line(path, INK, 13) + line(path, "#8f93ad", 6) + line(path, "#c5c9dc", 2)
    return body + shape(f"M{x + 2} {y - 19} L{x + 12} {y - 29} L{x + 22} {y - 19} Z", "#aeb2c9", 3.5)


def shine(path: str, width: float = 6) -> str:
    return line(path, "#ffffff", width, ' opacity="0.7"')


def leaf(x: float, y: float, turn: float, scale: float = 1) -> str:
    place = f' transform="translate({x} {y}) rotate({turn}) scale({scale})"'
    return shape("M0 0 C5 -14 21 -17 31 -10 C25 5 11 9 0 0 Z", "url(#leaf)", 4, place) + line(
        "M4 -2 C11 -5 18 -7 24 -8", "#2f7d3c", 2, place
    )


LEAF = gradient("leaf", -16, 8, "#8fd957", "#3f9a43")


def strawberry() -> str:
    body = "M84 119 C64 118 44 96 43 71 C42 48 66 39 84 50 C102 39 126 48 125 71 C124 96 104 118 84 119 Z"
    defs = glow("fruit", 64, 62, 72, "#ff8a78", "#e8364a", "#a81f40") + gradient("crown", 24, 62, "#8fd957", "#3a9142")
    house = chimney(121, 66) + shape(body, "url(#fruit)")
    for x, y in ((56, 84), (67, 72), (80, 66), (94, 73), (107, 64), (97, 88), (62, 98), (53, 68), (74, 84), (108, 99)):
        house += oval(x, y, 1.9, 2.7, "#ffe07a", ' stroke="#b02843" stroke-width="1"')
    house += shine("M54 70 C54 62 58 58 64 56") + window(110, 83) + door()
    house += shape("M84 42 C82 32 80 27 74 22 L82 18 C89 24 91 32 90 42 Z", "#5cab45", 4)
    crown = (
        "M84 64 C79 60 77 55 76 51 C69 57 59 58 48 50 C56 50 61 46 65 43 C60 40 58 35 58 29 C66 33 74 36 84 40 "
        "C94 36 102 33 110 29 C110 35 108 40 103 43 C107 46 112 50 120 50 C109 58 99 57 92 51 C91 55 89 60 84 64 Z"
    )
    return island(defs, house + shape(crown, "url(#crown)", 4))


def pumpkin() -> str:
    defs = "".join(
        glow(f"rib{index}", cx, 64, 62, "#ffc069", "#f5861f", "#c4561a") for index, cx in enumerate((48, 110, 74))
    )
    house = chimney(120, 64)
    ribs = [
        "M62 52 C40 46 32 66 34 86 C36 108 48 120 64 118 Z",
        "M106 52 C128 46 136 66 134 86 C132 108 120 120 104 118 Z",
        "M84 50 C54 44 50 70 52 90 C54 112 66 119 84 119 C102 119 114 112 116 90 C118 70 114 44 84 50 Z",
    ]
    house += "".join(shape(rib, f"url(#rib{index})") for index, rib in enumerate(ribs))
    house += line("M73 52 C64 66 64 98 72 117 M95 52 C104 66 104 98 96 117", "#b04f16", 3, ' opacity="0.75"')
    house += shine("M42 78 C41 69 44 62 49 60") + window(53, 86) + door()
    stem = "M76 54 C80 44 78 36 66 32 C66 26 72 24 78 25 C90 27 94 40 96 54 C90 51 82 51 76 54 Z"
    return island(defs, house + shape(stem, "#7f9a3c", 4) + line("M84 47 C84 39 81 33 75 30", "#b8cd68", 2.6))


def pineapple() -> str:
    body = "M84 48 C106 48 119 62 119 84 C119 106 108 119 84 119 C60 119 49 106 49 84 C49 62 62 48 84 48 Z"
    defs = glow("fruit", 70, 66, 62, "#ffed8a", "#ffc93a", "#dc8a1f")
    house = chimney(115, 70) + shape(body, "url(#fruit)")
    weave = "".join(f"M{x} 40 l80 84 M{168 - x} 40 l-80 84 " for x in range(-16, 128, 16))
    house += clipped("skin", body, line(weave.strip(), "#c9781c", 2.4, ' opacity="0.8"')) + line(body, INK, 4.5)
    house += window(104, 82) + door()
    for turn in (-78, 78, -50, 50, -25, 25, 0):
        long = 32 + 10 * cos(turn * pi / 180)
        house += shape(
            f"M-8 2 C-9 {-long * 0.5:.1f} -4 {-long * 0.85:.1f} 0 {-long:.1f} C4 {-long * 0.85:.1f} 9 {-long * 0.5:.1f} 8 2 Z",
            "url(#spike)",
            3.2,
            f' transform="translate(84 50) rotate({turn})"',
        )
    house += oval(84, 51, 11, 4, "#358f40")
    defs += gradient("spike", -44, 2, "#9be05f", "#358f40")
    return island(defs, house)


def apple() -> str:
    body = (
        "M84 54 C102 40 127 50 126 78 C125 102 110 120 97 119 C90 119 89 117 84 117 C79 117 78 119 71 119 "
        "C58 120 43 102 42 78 C41 50 66 40 84 54 Z"
    )
    defs = LEAF + glow("fruit", 64, 64, 72, "#d6f48a", "#84c93a", "#3f8f34")
    house = shape(body, "url(#fruit)") + shine("M53 76 C53 66 57 61 64 58") + window(110, 82) + door()
    house += line("M84 56 C84 44 81 37 76 31", INK, 9.5) + line("M84 55 C84 44 81 37 76 31", "#9a5f3c", 4)
    return island(defs, house + leaf(86, 42, -14))


def blueberry() -> str:
    defs = glow("fruit", 64, 64, 74, "#a5d2ff", "#4a86dc", "#2c4aa0") + gradient("crown", 30, 58, "#5f8fe0", "#2b4796")
    house = f'  <circle cx="84" cy="80" r="40" fill="url(#fruit)" stroke="{INK}" stroke-width="4.5"/>\n'
    house += shine("M54 78 C54 68 59 60 67 57") + window(109, 86) + door()
    points = []
    for index in range(10):
        reach = (22, 12) if index % 2 == 0 else (14, 7)
        turn = index * pi / 5 - pi / 2
        points.append(f"{84 + reach[0] * cos(turn):.1f} {45 + reach[1] * sin(turn):.1f}")
    house += shape("M" + " L".join(points) + " Z", "url(#crown)", 4) + oval(84, 46, 8, 4, "#22356f")
    return island(defs, house)


def grapes() -> str:
    """Un grappolo in piedi: gli acini dietro per primi, la porta e la finestra in due davanti."""
    berries = [(63, 52), (89, 45), (55, 76), (109, 61), (117, 84), (82, 69), (47, 101), (74, 97), (101, 97)]
    defs = LEAF + '    <radialGradient id="berry" cx="0.35" cy="0.3" r="0.75">'
    defs += '<stop offset="0" stop-color="#dcb0ff"/><stop offset="0.5" stop-color="#9a52dc"/>'
    defs += '<stop offset="1" stop-color="#5f2c9f"/></radialGradient>\n'
    house = line("M96 40 C98 32 102 28 110 24 M103 29 C99 25 97 22 96 18", INK, 9)
    house += line("M96 40 C98 32 102 28 110 24 M103 29 C99 25 97 22 96 18", "#6fae45", 4)
    for x, y in berries:
        r = 20 if (x, y) == (101, 97) else 16
        house += f'  <circle cx="{x}" cy="{y}" r="{r}" fill="url(#berry)" stroke="{INK}" stroke-width="4.5"/>\n'
        house += oval(x - r * 0.4, y - r * 0.45, 3, 2.4, "#ffffff", ' opacity="0.8"')
    house += window(82, 70, 6.5) + door(102, 117, 0.95)
    return island(defs, house + leaf(104, 42, 22, 1.05) + leaf(80, 36, -160, 0.95))


def castle() -> str:
    """Il castello di nuvole dell'ultimo mondo, sotto l'arcobaleno con i sei colori dei mondi."""
    defs = gradient("cloud", 92, 158, "#ffffff", "#e6f2ff", "#a9cdf5") + gradient("wall", 40, 118, "#ffffff", "#cfe4fb")
    defs += gradient("roof", 16, 70, "#d9b8f5", "#a77be0")
    body = ""
    arch = [(56, "#e8364a"), (50, "#f5861f"), (44, "#ffce3a"), (38, "#5dbb47"), (32, "#4a86dc"), (26, "#9a52dc")]
    path = "M{0} 124 V84 A{2} {2} 0 0 1 {1} 84 V124"
    body += line(path.format(84 - 41, 84 + 41, 41), INK, 45)
    for r, color in arch:
        body += line(path.format(84 - r, 84 + r, r), color, 6.6, "").replace('stroke-linecap="round"', "")

    def tower(x: float, top: float, half: float, peak: float) -> str:
        walls = shape(f"M{x - half} 122 V{top} H{x + half} V122 Z", "url(#wall)", 4)
        walls += shape(f"M{x - half - 5} {top + 1} L{x} {peak} L{x + half + 5} {top + 1} Z", "url(#roof)", 4)
        slit = f"M{x - 3} {top + 19} V{top + 13} C{x - 3} {top + 8} {x + 3} {top + 8} {x + 3} {top + 13} V{top + 19} Z"
        return walls + shape(slit, "#ffe79a", 2.6)

    body += line("M84 24 V10", INK, 4) + shape("M84 9 C90 5 94 12 101 8 V17 C94 21 90 14 84 18 Z", "#ff7f9f", 3.2)
    body += tower(84, 52, 13, 22) + tower(46, 74, 11, 48) + tower(122, 74, 11, 48)
    body += shape("M54 122 V88 H62 V94 H70 V88 H78 V94 H90 V88 H98 V94 H106 V88 H114 V122 Z", "url(#wall)", 4)
    body += door(84, 122, 0.95)
    cloud = (
        "M30 146 C14 146 9 130 19 122 C18 110 33 104 42 111 C49 104 61 106 65 114 C72 120 96 120 103 114 "
        "C107 106 119 104 126 111 C135 104 150 110 149 122 C159 130 154 146 138 146 C133 156 116 158 108 151 "
        "C101 159 82 160 76 152 C67 159 50 158 46 150 C41 152 34 151 30 146 Z"
    )
    body += shape(cloud, "url(#cloud)")
    body += line(
        "M28 130 C31 125 37 124 41 127 M62 138 C68 131 78 131 83 137 M110 134 C115 128 124 128 128 133", "#a9cdf5", 3.4
    )
    return svg(defs, body)


ISLANDS = {
    "red": strawberry,
    "orange": pumpkin,
    "yellow": pineapple,
    "green": apple,
    "blue": blueberry,
    "violet": grapes,
    "rainbow": castle,
}

if __name__ == "__main__":
    for name, draw in ISLANDS.items():
        (OUT / f"{name}.svg").write_text(draw())
