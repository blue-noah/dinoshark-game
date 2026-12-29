"""Le palme: il tronco ad anelli e la chioma, due disegni perché le fronde ondeggiano nel vento."""

import math

from .kit import Sheet, blade, cubic, oval, points, shape, stroke
from .sand import grass

# Ogni fronda come nello sprite: la curva della costa e quanto è larga, da quelle dietro.
FRONDS = [
    ([(0, 0), (10, -44), (36, -84), (74, -84)], 25, 0),
    ([(0, 0), (12, -50), (0, -92), (-44, -94)], 27, 0),
    ([(0, -2), (-30, -52), (-82, -66), (-112, -22)], 28, 1),
    ([(0, -2), (32, -54), (88, -64), (116, -10)], 28, 1),
    ([(0, 0), (-46, -26), (-104, -14), (-114, 48)], 29, 1),
    ([(0, 0), (46, -20), (100, 0), (108, 74)], 29, 1),
    ([(0, 2), (-38, 0), (-78, 32), (-80, 96)], 27, 2),
    ([(0, 2), (30, 6), (56, 50), (40, 118)], 28, 2),
]
# Per profondità: sagoma, foglioline scure e chiare, luce, costa.
TONES = [
    ("#578371", "#649670", "#6c9f6f", "#82af72", "#93ba7a"),
    ("#58856f", "#6c9f6d", "#79aa6d", "#97bf74", "#b0cd86"),
    ("#59876d", "#74a76c", "#83b26d", "#a5c877", "#c0d890"),
]


def frond(curve, width, depth):
    """Una fronda: foglioline a punta lungo la costa, corte sopra e in luce, lunghe sotto."""
    under, dark, mid, light, rib = TONES[depth]
    side = 1 if curve[3][0] >= curve[0][0] else -1
    layers = {"under": [], "body": [], "light": []}
    count = 21
    for index in range(count):
        t = 0.07 + 0.89 * index / (count - 1)
        (x, y), (tx, ty) = cubic(curve, t)
        nx, ny = -ty * side, tx * side
        size = width * (0.38 + 0.62 * math.sin(math.pi * min(1, 0.16 + 0.74 * t)) ** 0.8)
        # Verso la punta le foglioline si accorciano e si allineano alla costa.
        tip = max(0, t - 0.62) / 0.38
        size *= 1 - 0.35 * tip
        # Sotto: pendono; il vuoto ogni tanto è lo sfrangiato dello sprite.
        long = size * (1.12 if index % 4 else 0.84)
        spread = 1 - 0.85 * tip * tip
        dx, dy = tx * 0.72 + nx * 0.8 * spread, ty * 0.72 + ny * 0.8 * spread + 0.22 * spread
        fill = mid if index % 2 else dark
        layers["under"].append(blade(x, y, dx * long * 1.1, dy * long * 1.1, (13 - 6 * tip), 2 * side, under))
        layers["body"].append(blade(x, y, dx * long, dy * long, (9.5 - 4.5 * tip), 2 * side, fill))
        # Sopra: corte e in luce.
        ux, uy = tx * 0.95 - nx * 0.42 * spread, ty * 0.95 - ny * 0.42 * spread
        layers["under"].append(blade(x, y, ux * size * 0.78, uy * size * 0.78, (12 - 6 * tip), -2 * side, under))
        layers["light"].append(blade(x, y, ux * size * 0.68, uy * size * 0.68, (8.5 - 4 * tip), -2 * side,
                                     light if index % 2 else mid))
    ribs = f"M{points(curve[:1])}C{points(curve[1:])}"
    return "".join(layers["under"] + layers["body"] + layers["light"]) + stroke(ribs, rib, 2, 0.9)


def crown(note):
    sheet = Sheet((-144, -144, 288, 288), note)
    coconut = sheet.radial((0, "#d79a72"), (0.45, "#ac7058"), (1, "#7d5058"), at=(0.36, 0.3), radius=0.75)
    for index, (curve, width, depth) in enumerate(FRONDS):
        sheet.add(f"<g>{frond(curve, width, depth)}</g>")
        if index == 5:
            sheet.add(oval(-11, 13, 9, 9.6, coconut), oval(12, 14, 9, 9.6, coconut), oval(1, 19, 9.4, 10, coconut))
    # Il cuore della chioma, dove le fronde si stringono.
    heart = sheet.radial((0, "#5f9560"), (0.6, "#54875f", 0.8), (1, "#4d7b62", 0))
    sheet.add(oval(0, 0, 15, 11, heart))
    return sheet


def trunk(note):
    sheet = Sheet((-56, -216, 112, 216), note)
    curve = [(0, -4), (3, -76), (1, -142), (22, -206)]
    bark = sheet.linear(0, 0, (0, "#c08a68"), (0.35, "#b57a5e"), (0.7, "#9a6656"), (1, "#7e545a"), x0=-14, x1=26)

    def edge(t, side, grow=0.0):
        (x, y), (tx, ty) = cubic(curve, t)
        half = 7.2 + 4.6 * (1 - t) + 6 * max(0, 0.12 - t) / 0.12 + grow
        return x - ty * half * side, y + tx * half * side

    ts = [index / 24 for index in range(25)]
    outline = [edge(t, -1) for t in ts] + [edge(t, 1) for t in reversed(ts)]
    sheet.add(shape(f"M{points(outline[:1])}L{points(outline[1:])}Z", "#7e545a",
                    ' stroke="#7e545a" stroke-width="2" stroke-linejoin="round"'))
    rings = 17
    # Le squame della corteccia: ogni anello si allarga in alto e copre quello sopra.
    for index in reversed(range(rings)):
        low, high = index / rings, (index + 1) / rings
        a, b = edge(low, -1, -1.4), edge(low, 1, -1.4)
        c, d = edge(high, 1, 0.9), edge(high, -1, 0.9)
        left, right = (a, d) if a[0] < b[0] else (b, c)
        far, near = (b, c) if a[0] < b[0] else (a, d)
        sag = ((right[0] + near[0]) / 2, (right[1] + near[1]) / 2 + 5)
        base = ((left[0] + far[0]) / 2, (left[1] + far[1]) / 2 + 4)
        sheet.add(shape(f"M{points([left])}L{points([right])}Q{points([sag, near])}L{points([far])}Q{points([base, left])}Z", bark))
        # La luce sul lato sinistro dell'anello, l'ombra sotto il labbro.
        glow = (right[0] * 0.72 + near[0] * 0.28, right[1] * 0.72 + near[1] * 0.28 + 2.4)
        sheet.add(stroke(f"M{points([(right[0] + 1.6, right[1] + 1)])}Q{points([(right[0] + 3, right[1] + 2.6), glow])}",
                         "#eab98a", 1.9, 0.85),
                  stroke(f"M{points([right])}Q{points([sag, near])}", "#7a5058", 1.1, 0.6))
        middle = ((left[0] + far[0]) / 2, (left[1] + right[1]) / 2 + 2)
        sheet.add(stroke(f"M{points([(middle[0] - 2, middle[1] + 2)])}l1.4 -4", "#8b5b55", 0.9, 0.5),
                  stroke(f"M{points([(middle[0] + 3.4, middle[1] + 2.6)])}l1 -3.6", "#7a5058", 0.9, 0.45))
    sheet.add(grass(-20, -3, 27, 3, -0.12), grass(21, -3, 30, 4, 0.12))
    return sheet
