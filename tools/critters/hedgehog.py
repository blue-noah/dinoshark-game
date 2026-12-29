"""Il riccio: trotterella e gli aculei ondeggiano. Il demoniaco ha aculei di brace e due corna."""

import math

from .kit import EMBER, INK, OUTLINE, Drawing, foot, path, smooth, wave

CALM = {
    "face": ("#fff3cf", "#f7e3b0", "#dfae74"), "shade": "#c98f58", "leg": ("#f7e3b0", "#e3b67c"), "far": ("#a9713f", "#c98f58"),
    "coat": "#5f3d22", "rows": (("#5c3a20", "#8a5e34", "#b98a55"), ("#6b4526", "#99693b", "#cf9f68"), ("#77502d", "#a87645", "#e3b983")),
    "ear": "#dfae74", "rim": "#fffaf0",
}
DEMON = {
    "face": ("#b9a6cb", "#9384a8", "#6f5f8e"), "shade": "#5a4a7a", "leg": ("#9c8cb0", "#7f6f9a"), "far": ("#4d3f6c", "#66567f"),
    "coat": "#3a1a5e", "rows": (("#4a2175", "#6b2f8f", "#ff9a3d"), ("#532684", "#7b3a92", "#ffab45"), ("#5b2a86", "#8a4396", "#ffc05a")),
    "ear": "#b05692", "rim": "#dccfe8",
}
# Il muso e la pancia, un pezzo solo.
BODY = (
    "M104 84 C112 72 134 69 147 76 C156 82 158 92 165 97 C173 100 177 106 174 113 C170 121 160 128 147 132 "
    "C134 141 120 143 104 143 L62 143 C46 143 36 137 34 126 C40 110 70 92 104 84 Z"
)
# Dove finisce il manto: dalla fronte, dietro l'orecchio, fino alla coda; e il suo giro di fuori.
INNER = [(148, 77), (133, 75), (117, 77), (103, 83), (99, 98), (92, 113), (78, 124), (60, 130), (42, 131)]
OUTER = [(147, 57), (131, 48), (110, 41), (87, 39), (64, 44), (45, 57), (32, 76), (26, 98), (29, 122)]


def along(points, t):
    """Il punto a `t`, tra 0 e 1, sulla linea spezzata `points`."""
    place = min(max(t, 0), 1) * (len(points) - 1)
    index = min(int(place), len(points) - 2)
    part = place - index
    (ax, ay), (bx, by) = points[index], points[index + 1]
    return ax + (bx - ax) * part, ay + (by - ay) * part


def comb(t):
    """Quanto un aculeo è pettinato all'indietro: dritto sulla fronte, di più sulla schiena."""
    return 0.5 * math.sin(math.pi * min(1, 0.06 + t * 1.05)) ** 0.8


def spine(x, y, angle, length, width):
    """Un aculeo curvo: la base in `(x, y)`, la punta verso `angle` (radianti), ricurva all'indietro."""
    ux, uy = math.cos(angle), math.sin(angle)
    nx, ny = -uy, ux
    tip = (x + ux * length + nx * width * -0.35, y + uy * length + ny * width * -0.35)

    def at(ahead, aside):
        return x + ux * ahead + nx * aside, y + uy * ahead + ny * aside

    return path(
        "M", *at(-width * 0.5, -width), "Q", *at(length * 0.55, -width * 1.05), *tip,
        "Q", *at(length * 0.5, width * 0.75), *at(-width * 0.5, width), "Z",
    ), tip


def coat(d, colours, index, demonic):
    """Il manto: tre file di aculei, da dietro a davanti, ognuna sopra la radice della prima."""
    rows = ((0.86, 10 if demonic else 13, 24 if demonic else 19, 7.2 if demonic else 6.4), (0.52, 8 if demonic else 11, 20 if demonic else 18, 6.4 if demonic else 6), (0.2, 6 if demonic else 9, 17 if demonic else 16, 5.8 if demonic else 5.4))
    ring = INNER + OUTER[::-1]
    d.outline(smooth(ring, closed=True))
    spines = []
    for order, (depth, count, length, width) in enumerate(rows):
        row = []
        for one in range(count):
            t = (one + (0.5 if order % 2 else 0.12)) / (count - 0.1)
            (ix, iy), (ox, oy) = along(INNER, t), along(OUTER, t)
            x, y = ix + (ox - ix) * depth, iy + (oy - iy) * depth
            # Verso fuori, pettinati all'indietro, con un'onda che corre lungo il manto.
            angle = math.atan2(oy - iy, ox - ix) - comb(t) + 0.09 * wave(index, -t * 1.2 + order * 0.15)
            # Le corna del demoniaco stanno sul manto scuro, senza aculei intorno.
            if demonic and x > 108:
                continue
            row.append(spine(x, y, angle, length * (1 + 0.12 * math.sin(one * 2.4 + order)), width))
        spines.append(row)
    # La fila di fuori disegna la sagoma: prima il suo contorno, poi il manto, poi gli aculei.
    d.outline(*(one for one, _ in spines[0]))
    d.fill(smooth(ring, closed=True), colours["coat"])
    for order, row in enumerate(spines):
        root, middle, point = colours["rows"][order]
        for (one, tip), base in zip(row, range(len(row))):
            (ix, iy), (ox, oy) = along(INNER, base / len(row)), along(OUTER, base / len(row))
            start = one.split()
            x, y = float(start[1]), float(start[2])
            paint = d.linear(x, y, *tip, (0, root), (0.5 if not demonic else 0.42, middle), (0.62 if demonic else 1, point), (1, "#ffd98a" if demonic else point))
            d.shape(one, paint, 0 if order == 0 else 2.2)
            d.line(path("M", x + (tip[0] - x) * 0.35, y + (tip[1] - y) * 0.35, "L", x + (tip[0] - x) * 0.72, y + (tip[1] - y) * 0.72), "#fff0d2" if not demonic else "#ffe6b0", 1.3, 0.4)
    # Il bordo del manto sul muso.
    d.line(smooth(INNER), INK, 4.4)


def leg(x, dx, lift, top):
    """Una zampetta corta, con il piede tondo."""
    f, b = x + dx, 156.6 - lift
    return path(
        "M", x - 9, top, "C", x - 9, top + 8, f - 8, b - 12, f - 7.5, b - 5, "Q", f - 7, b, f - 2, b, "H", f + 6,
        "Q", f + 12, b, f + 11, b - 5, "C", f + 9.5, b - 11, x + 9, top + 8, x + 9, top, "Z",
    )


def toes(d, x, dx, lift, colour):
    f, b = x + dx, 156.6 - lift
    d.line(path("M", f + 2, b - 0.8, "v -3.4 M", f + 6.4, b - 0.8, "v -3.2"), colour, 1.7, 0.75)


def frame(index, demonic):
    colours = DEMON if demonic else CALM
    d = Drawing()
    bob = -1.7 * abs(wave(index, 0.125))
    light, main, deep = colours["face"]
    # Coppie diagonali: dietro vicina con davanti lontana.
    far_paint = d.linear(0, 132, 0, 158, (0, colours["far"][0]), (1, colours["far"][1]))
    for x, offset in ((68, 0.5), (128, 0.0)):
        dx, lift = foot(index, offset, 8, 6.5)
        d.shape(leg(x, dx, lift, 134), far_paint)
        toes(d, x, dx, lift, INK)
    near = [(50, *foot(index, 0.0, 8, 6.5)), (106, *foot(index, 0.5, 8, 6.5))]
    with d.group(transform=f"translate(0 {bob:.2f})"):
        d.outline(BODY)
    d.outline(*(leg(*one, 128) for one in near))
    with d.group(transform=f"translate(0 {bob:.2f})"):
        d.fill(BODY, d.linear(136, 72, 118, 146, (0, light), (0.5, main), (1, deep)))
        with d.group(inside=BODY):
            d.fill("M30 136 C70 147 122 145 154 122 L176 112 V160 H30 Z", colours["shade"], 0.4)
            d.line("M158 90 C162 97 168 99 172 103", colours["rim"], 2.6, 0.8)
            d.line("M120 78 C130 74.5 142 76 149 82", colours["rim"], 3, 0.7)
    # In alto la zampa ha il colore della pancia, ed è già coprente dove passa il contorno.
    near_paint = d.linear(0, 128, 0, 156, (0, deep, 0), (0.42, deep), (0.72, colours["leg"][0]), (1, colours["leg"][1]))
    for x, dx, lift in near:
        d.fill(leg(x, dx, lift, 128), near_paint)
        d.line(path("M", x + dx * 0.4 + 9.6, 143.5, "Q", x + 9.6, 138, x + 6.6, 134), INK, 2.4, 0.8)
        with d.group(inside=leg(x, dx, lift, 128)):
            d.line(path("M", x - 5, 140, "Q", x + dx * 0.6 - 4.5, 146, x + dx - 3.4, 150 - lift), colours["rim"], 2, 0.6)
        toes(d, x, dx, lift, INK)
    with d.group(transform=f"translate(0 {bob:.2f})"):
        coat(d, colours, index, demonic)
        if demonic:
            d.horn(150, 75, 0.95, 24, EMBER, width=OUTLINE, flip=True)
            d.horn(124, 72, 1.15, -4, EMBER, width=OUTLINE)
        # L'orecchio.
        d.shape("M97 90 C94 80 100 74 107 75 C115 76 117 84 113 91 C109 97 100 97 97 90 Z" if not demonic else "M97 94 C92 84 95 76 100 71 C109 75 116 82 114 91 C110 98 101 99 97 94 Z", d.linear(98, 76, 114, 96, (0, light), (1, main)), 3.6)
        d.oval(105.5, 86.5, 4.4, 5.2, colours["ear"], turn=-12)
        # Il naso.
        d.oval(173, 101.5, 6.8, 6.2, "#2b2540", stroke=1.6)
        d.oval(175, 98.8, 2.2, 1.5, "#ffffff", opacity=0.85, turn=20)
        if demonic:
            d.angry_eye(137, 100, 9.8, 9.8, 22, None, look=2, stroke=3, cover=0.3, brow=4.8)
            d.fill("M132 114 Q147 126 164 118 Q158 131 146 129 Q136 126 132 114 Z", "#3a1038")
            d.add('<path d="M136 117.4 l3.6 6.6 3.6 -3.6 Z M147 121.2 l3.4 5.6 3.4 -5.6 Z M156.4 120.2 l1.6 4.4 3.2 -5.2 Z" fill="#fff6e4"/>')
            d.line("M129.5 112 L132 114 Q147 126 164 118 Q158 131 146 129 Q136 126 132 114", INK, 2.6)
            d.line("M118 108 l5 1.4 M117 113 l5 -.2", colours["shade"], 2, 0.6)
        else:
            d.dark_eye(136, 98, 8.6, 10.2, ("#c08a5a", "#6b4129", "#241a2e"))
            d.cheek(127, 113, 9.5, 7.5)
            d.line("M146 116 Q150 123.5 159 120.5 Q165 118 168 110", INK, 2.9)
            d.line("M144.4 114.4 L147.4 116.2", INK, 2.6)
            d.dots(colours["shade"], 0.55, (157, 111, 1.1), (161, 113.6, 1), (156, 115.4, 0.9))
    return d
