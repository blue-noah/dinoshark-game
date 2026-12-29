#!/usr/bin/env python3
"""Genera il letto del gioco in assets/art/bed/ (ADR 0048): otto fotogrammi, la pediera e la coperta.

Il disegno ricalca lo sprite dell'Amiga (`amiga/art/pixellab/bed/bed.png`): un punto dello sprite
sono 4 unità, quindi 48 × 48 punti sono 192 × 192 unità, con i piedi sul bordo in basso. La coperta
respira e la luna della testiera ciondola e brilla. La pediera e la coperta della notte sono disegni
a parte, con le stesse misure, perché stanno davanti al dinoshark. Rilanciarlo dopo aver cambiato il
disegno: `python3 tools/bed_frames.py`.
"""

import math
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "bed"
STEPS = 8
INK = "#2b2c4a"
OUTLINE = 5.5

HEAD = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 192 192">\n'
    "  <!-- Generato da tools/bed_frames.py: non modificarlo a mano. -->\n"
)


def gradient(name, line, *stops):
    """Una sfumatura dritta lungo `line`, con coordinate fisse nel disegno."""
    x1, y1, x2, y2 = line
    inside = "".join(f'<stop offset="{at}" stop-color="{colour}"/>' for at, colour in stops)
    return (
        f'    <linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" '
        f'x2="{x2}" y2="{y2}">{inside}</linearGradient>\n'
    )


WOOD = gradient("post", (0, 0, 1, 0), (0, "#f3bd80"), (0.45, "#d18d54"), (1, "#96513f")).replace(
    'gradientUnits="userSpaceOnUse" ', ""
) + gradient("panel", (14, 96, 46, 176), (0, "#f0b777"), (0.55, "#d8935a"), (1, "#a9623f"))
CLOTH = gradient("pink", (84, 92, 104, 190), (0, "#ffb5d3"), (0.4, "#f590ba"), (1, "#d9669d")) + gradient(
    "cream", (92, 96, 134, 140), (0, "#fffdf4"), (0.6, "#fff2d8"), (1, "#ecd2bf")
)
DEFS = (
    "  <defs>\n"
    + WOOD
    + CLOTH
    + gradient("rail", (0, 142, 0, 164), (0, "#c07c50"), (1, "#7d4338"))
    + gradient("board", (112, 76, 176, 140), (0, "#d8935a"), (1, "#8c4a3b"))
    + gradient("moon", (120, 30, 188, 74), (0, "#fff09a"), (0.45, "#ffd23f"), (1, "#f08a2c"))
    + gradient("pillow", (118, 80, 154, 126), (0, "#ffffff"), (0.55, "#fdf6ea"), (1, "#d9cfe2"))
    + gradient("mattress", (0, 118, 0, 146), (0, "#ffffff"), (1, "#cfc6de"))
    + '    <radialGradient id="glow" gradientUnits="userSpaceOnUse" cx="146" cy="50" r="46">'
    '<stop offset="0.2" stop-color="#ffe27a" stop-opacity="0.5"/>'
    '<stop offset="1" stop-color="#ffe27a" stop-opacity="0"/></radialGradient>\n'
    '    <radialGradient id="cheek"><stop offset="0" stop-color="#f0607f" stop-opacity="0.8"/>'
    '<stop offset="1" stop-color="#f0607f" stop-opacity="0"/></radialGradient>\n'
)


def shape(d, fill, width=OUTLINE):
    return (
        f'  <path d="{d}" fill="{fill}" stroke="{INK}" stroke-width="{width}" '
        'stroke-linejoin="round" stroke-linecap="round"/>\n'
    )


def line(d, colour, width, opacity=1.0):
    return (
        f'  <path d="{d}" fill="none" stroke="{colour}" stroke-width="{width}" '
        f'stroke-linecap="round" stroke-linejoin="round" opacity="{opacity:g}"/>\n'
    )


def fill(d, colour, opacity=1.0):
    return f'  <path d="{d}" fill="{colour}" opacity="{opacity:g}"/>\n'


def oval(x, y, rx, ry, colour, opacity=1.0, turn=0):
    return (
        f'  <ellipse cx="{x:.4g}" cy="{y:.4g}" rx="{rx:g}" ry="{ry:g}" fill="{colour}" '
        f'opacity="{opacity:g}" transform="rotate({turn} {x:.4g} {y:.4g})"/>\n'
    )


def inside(name, d, body):
    """`body` ritagliato dentro la sagoma `d`."""
    return f'  <clipPath id="{name}"><path d="{d}"/></clipPath>\n  <g clip-path="url(#{name})">\n{body}  </g>\n'


def star(x, y, size, colour, edge):
    """Una stellina dalle punte tonde."""
    points = []
    for index in range(10):
        radius = size if index % 2 == 0 else size * 0.5
        angle = math.pi * index / 5 - math.pi / 2
        points.append(f"{x + radius * math.cos(angle):.1f} {y + radius * math.sin(angle):.1f}")
    return (
        f'  <path d="M{" L".join(points)} Z" fill="{colour}" stroke="{edge}" stroke-width="2.4" '
        'stroke-linejoin="round"/>\n'
    )


def post(x, top, bottom, width):
    """Un montante tornito, con il pomello, la luce a sinistra e le venature."""
    d = f"M{x} {top + 8} Q{x} {top} {x + width / 2} {top} Q{x + width} {top} {x + width} {top + 8} V{bottom - 3} Q{x + width} {bottom} {x + width - 3} {bottom} H{x + 3} Q{x} {bottom} {x} {bottom - 3} Z"
    return (
        shape(d, "url(#post)")
        + line(f"M{x + 4.4} {top + 10} V{bottom - 9}", "#ffe0b0", 2.4, 0.8)
        + line(f"M{x + width - 5} {top + 24} v12 M{x + width - 6.5} {bottom - 32} v9", "#7a3b34", 1.8, 0.55)
        + line(f"M{x + 1} {top + 14.5} H{x + width - 1}", "#7a3b34", 2, 0.6)
    )


def footboard():
    """La pediera: il montante lontano, il pannello con la stella e il montante vicino."""
    panel = "M12 100 C26 96 40 100 50 114 V172 L12 156 Z"
    return (
        post(3, 80, 172, 13)
        + shape(panel, "url(#panel)")
        + inside(
            "panel-in",
            panel,
            line("M14 105 C27 101 38 105 48 118", "#ffdca8", 3, 0.85)
            + line("M18 122 q6 6 3 15 M42 128 q-3 10 1 20 M24 146 q7 2 10 10", "#a9623f", 1.9, 0.6)
            + line("M12 152 L50 168", "#8c4a3b", 6, 0.45),
        )
        + star(31, 130, 10.5, "#ffd23f", "#96513f")
        + oval(28.5, 126.5, 1.8, 1.4, "#fffbe0", 0.9, -30)
        + post(45, 96, 189, 17)
    )


def crescent(outer, inner):
    """La luna: il cerchio `outer` senza il cerchio `inner`, ognuno (x, y, raggio)."""
    (x, y, r), (u, v, s) = outer, inner
    dx, dy = u - x, v - y
    apart = math.hypot(dx, dy)
    along = (apart**2 + r**2 - s**2) / (2 * apart)
    half = math.sqrt(r**2 - along**2)
    mx, my = x + along * dx / apart, y + along * dy / apart
    a = (mx + half * dy / apart, my - half * dx / apart)
    b = (mx - half * dy / apart, my + half * dx / apart)
    # L'arco interno gira dalla parte del centro di fuori: lungo, se la corda è oltre il suo centro.
    large = int(along < apart)
    return (
        f"M{b[0]:.2f} {b[1]:.2f} A{r} {r} 0 1 1 {a[0]:.2f} {a[1]:.2f} "
        f"A{s} {s} 0 {large} 0 {b[0]:.2f} {b[1]:.2f} Z"
    )


def moon(swing, shine):
    """La luna che dorme sulla testiera: ciondola di `swing` gradi e brilla di `shine`."""
    d = crescent((144, 50, 41), (129, 34, 35))
    body = (
        fill("M196 20 C190 70 164 92 128 96 H196 Z", "#d9691f", 0.35)
        + oval(170, 34, 4.2, 5.4, "#f0a02c", 0.55, 20)
        + oval(129, 81, 4, 2.8, "#f0a02c", 0.55)
        + oval(178, 55, 2.6, 3.6, "#f0a02c", 0.5)
        + line("M116 74 Q142 84 160 66 Q174 50 166 24", "#ffffff", 5, 0.3 + 0.7 * shine)
    )
    return (
        f'  <g transform="rotate({swing:.2f} 150 92)">\n'
        + f'  <circle cx="146" cy="50" r="46" fill="url(#glow)" opacity="{0.1 + 0.5 * shine:.3g}"/>\n'
        + shape(d, "url(#moon)")
        + inside("moon-in", d, body)
        # Dorme: un occhio chiuso con le ciglia, la guancia e un sorriso.
        + oval(161, 76, 6.5, 4.6, "url(#cheek)")
        + line("M160 61 Q166 69 173.5 63.5 M161.5 65.5 l-2.8 2.2 M166.5 68.4 l-.8 3.4", INK, 2.7)
        + line("M143.5 73.5 Q146 77.5 150.5 75.5", INK, 2.4)
        + "  </g>\n"
    )


def headboard():
    """La testiera dietro il cuscino, il materasso e la sponda."""
    board = "M108 100 C108 84 124 78 146 80 C162 81 172 84 176 92 V146 H112 Z"
    return (
        shape(board, "url(#board)")
        + line("M116 94 C122 86 140 84 158 87", "#ffd09a", 2.6, 0.7)
        + shape("M64 140 H176 V162 H64 Z", "url(#rail)")
        + line("M150 147 H168 M146 155 q9 -3 16 0", "#e0a070", 2, 0.6)
        + shape("M120 120 H162 Q170 120 170 128 V138 Q170 145 162 145 H120 Z", "url(#mattress)", 5)
        + line("M150 125 v15 M159 125 v15", "#9cc3ea", 2.6, 0.7)
        + post(168, 74, 178, 16)
    )


def pillow(puff):
    """Il cuscino gonfio, con il bordino e le pieghe; `puff` lo alza."""
    t = 82 - puff
    d = (
        f"M110 {t + 2} C124 {t - 6} 150 {t} 163 {t + 5} C171 {t + 8} 167 {t + 16} 166 {t + 24} "
        f"C166 {t + 36} 161 {t + 43} 150 {t + 43} C136 {t + 42} 116 {t + 30} 104 {t + 22} "
        f"C97 {t + 17} 103 {t + 5} 110 {t + 2} Z"
    )
    body = (
        fill(f"M172 {t + 4} C160 {t + 30} 150 {t + 34} 112 {t + 20} L130 {t + 52} H176 Z", "#a99cc8", 0.32)
        + line(f"M157 {t + 11} q-9 4 -12 11 M113 {t + 9} q9 1 13 7 M155 {t + 34} q-7 -3 -9 -8", "#b9aacb", 2.4, 0.75)
        + line(f"M113 {t + 5.5} C126 {t - 1} 146 {t + 4} 157 {t + 8}", "#ffffff", 3)
    )
    return shape(d, "url(#pillow)") + inside("pillow-in", d, body)


def quilt(b):
    """La coperta del giorno al respiro `b`, da 0 a 1: si gonfia, e l'orlo si raddrizza."""
    top = 104 - 14 * b
    toe = 158 - 14 * b
    d = (
        f"M60 {top + 6} C68 {top - 3} 80 {top - 5} 92 {top - 2} L124 {128 - 5 * b} "
        f"C134 {133 - 4 * b} 140 {135 - 4 * b} 143 {136 - 4 * b} C144 150 {146 - 3 * b} 162 {toe - 4} 171 "
        f"Q{toe + 2} 181 {toe - 9} 182 Q{toe - 16} 189 {toe - 24} 185 Q{120 - 6 * b} 192 {108 - 4 * b} 187 "
        f"Q{98 - 3 * b} 192 {86 - 2 * b} 187 Q74 192 60 186 Z"
    )
    hem = (
        f"M{toe - 2} 172 Q{toe - 8} 177 {toe - 12} 176 Q{toe - 18} 181 {toe - 25} 178 "
        f"Q{120 - 6 * b} 184 {108 - 4 * b} 180 Q{98 - 3 * b} 184 {86 - 2 * b} 180 Q74 184 58 179"
    )
    dots = [(70, 118), (86, 111), (103, 123), (78, 136), (97, 143), (115, 141), (72, 157), (90, 163), (111, 165), (134, 148), (139, 166)]
    fold = (
        f"M84 {top - 1} C94 {top - 11} 108 {top - 8} 120 {112 - 6 * b} C132 {119 - 5 * b} 144 {124 - 4 * b} 149 {129 - 4 * b} "
        f"C151 {137 - 4 * b} 145 {143 - 4 * b} 137 {142 - 4 * b} C124 {138 - 4 * b} 112 {128 - 6 * b} 103 {120 - 9 * b} "
        f"C96 {114 - 12 * b} 88 {111 - 13 * b} 81 {top + 6} Q79 {top + 2} 84 {top - 1} Z"
    )
    body = (
        fill(f"M126 {128 - 5 * b} C124 150 122 172 118 196 H172 V120 Z", "#b9447f", 0.28)
        + "".join(
            oval(x - 3 * b * (x > 100), y - 11 * b * (1 - (y - 104) / 90), 4, 3.6, "#fff6e2", 0.95) for x, y in dots
        )
        + line(
            f"M84 {128 - 9 * b} Q{82 + 4 * b} 150 {94 + 2 * b} 174 M{107 - 3 * b} {140 - 5 * b} Q{104 - b} 156 {110 - 4 * b} 173",
            "#c14f8a", 2.8, 0.7,
        )
        + line(f"M64 {top + 9} C72 {top + 3} 82 {top + 2} 90 {top + 5}", "#ffe3ef", 4, 0.9)
        + line(hem, "#fff2d8", 4.4)
        + fill("M58 100 H66 Q70 150 66 196 H58 Z", "#7a2a62", 0.35)
    )
    return (
        shape(d, "url(#pink)")
        + inside("quilt-in", d, body)
        + line(f"M126 {141 - 4 * b} Q{127 - 2 * b} 162 {123 - 4 * b} 182", INK, 3.4)
        + shape(fold, "url(#cream)")
        + line(f"M91 {top - 2} C101 {top - 5} 110 {top - 1} 119 {117 - 6 * b}", "#ffffff", 3)
        + line(f"M108 {116 - 9 * b} q9 9 18 13 M133 {136 - 4 * b} q5 1 9 -1", "#d9b7a6", 2.2, 0.8)
    )


def bed(index):
    """Il fotogramma `index`: il giro è un respiro."""
    breath = math.sin(math.pi * index / STEPS) ** 2
    late = math.sin(math.pi * ((index - 1) % STEPS) / STEPS) ** 2
    return (
        HEAD
        + DEFS
        + "  </defs>\n"
        + headboard()
        + moon(3.5 * math.sin(math.tau * index / STEPS), late)
        + pillow(3 * late)
        + quilt(breath)
        + footboard()
        + "</svg>\n"
    )


def blanket():
    """La coperta della notte, gonfia sul dinoshark che dorme: lascia fuori la testa."""
    d = (
        "M52 108 C62 92 84 86 104 88 C116 90 124 100 130 113 C137 122 141 128 142 137 C145 152 147 164 151 175 "
        "Q147 184 137 183 Q128 190 118 185 Q108 191 96 187 Q84 192 72 187 Q62 190 52 186 Z"
    )
    fold = (
        "M94 86 C106 80 119 86 128 99 C136 110 146 121 150 132 C152 141 143 146 136 141 "
        "C127 133 121 122 114 112 C108 104 101 99 94 98 C87 96 87 88 94 86 Z"
    )
    hem = "M150 173 Q144 177 135 176 Q127 182 118 178 Q108 183 96 180 Q84 184 72 180 Q62 183 50 180"
    dots = [(66, 112), (82, 101), (98, 113), (74, 130), (92, 134), (111, 129), (68, 152), (86, 157), (105, 153), (124, 148), (117, 168), (136, 164), (98, 172), (74, 172)]
    body = (
        fill("M134 128 C130 156 100 176 50 170 V196 H160 V128 Z", "#b9447f", 0.25)
        + "".join(oval(x, y, 4.4, 4, "#fff6e2", 0.95) for x, y in dots)
        + line("M86 112 Q80 140 90 170 M116 134 Q110 152 118 170", "#c14f8a", 2.8, 0.65)
        + line("M60 106 C70 97 82 94 94 95", "#ffe3ef", 4.4, 0.9)
        + line(hem, "#fff2d8", 4.4)
        + fill("M50 100 H64 Q70 150 66 196 H50 Z", "#7a2a62", 0.35)
    )
    return (
        HEAD
        + "  <defs>\n"
        + CLOTH
        + "  </defs>\n"
        + shape(d, "url(#pink)")
        + inside("quilt-in", d, body)
        + shape(fold, "url(#cream)")
        + line("M97 91 C107 88 116 93 123 103", "#ffffff", 3)
        + line("M119 106 q8 13 17 24", "#d9b7a6", 2.2, 0.8)
        + "</svg>\n"
    )


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for step in range(STEPS):
        (OUT / f"bed_{step}.svg").write_text(bed(step))
    (OUT / "footboard.svg").write_text(HEAD + "  <defs>\n" + WOOD + "  </defs>\n" + footboard() + "</svg>\n")
    (OUT / "blanket.svg").write_text(blanket())
    print(f"{STEPS + 2} disegni in {OUT}")
