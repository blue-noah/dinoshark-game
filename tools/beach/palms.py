"""Le palme: il tronco ad anelli e le fronde, ognuna in quattro pezzi perché si fletta nel vento."""

import math

from rig import around, sways

from .kit import blade, cubic, oval, points, shape, spline, stroke
from .sand import living_grass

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


# Quante foglioline per lato ha una fronda, e in quanti pezzi si flette.
LEAFLETS, JOINTS = 24, 4


def leaflets(curve, width, depth, index):
    """Le foglioline numero `index`, a punta: sotto lunghe e pendenti, sopra corte e in luce.

    Dà l'ombra, la fogliolina di sotto e quella di sopra, ognuna con i punti che occupa.
    """
    under, dark, mid, light, _ = TONES[depth]
    side = 1 if curve[3][0] >= curve[0][0] else -1
    t = 0.07 + 0.89 * index / (LEAFLETS - 1)
    (x, y), (tx, ty) = cubic(curve, t)
    nx, ny = -ty * side, tx * side
    size = width * (0.38 + 0.62 * math.sin(math.pi * min(1, 0.16 + 0.74 * t)) ** 0.8)
    # Verso la punta le foglioline si accorciano e si allineano alla costa.
    tip = max(0, t - 0.62) / 0.38
    size *= 1 - 0.35 * tip
    # Sotto: pendono; il vuoto ogni tanto è lo sfrangiato dello sprite.
    long = size * (1.16 if index % 4 else 0.84)
    spread = 1 - 0.85 * tip * tip
    dx, dy = (tx * 0.72 + nx * 0.8 * spread) * long, (ty * 0.72 + ny * 0.8 * spread + 0.22 * spread) * long
    # Sopra: corte e in luce.
    ux, uy = (tx * 0.95 - nx * 0.42 * spread) * size, (ty * 0.95 - ny * 0.42 * spread) * size
    shade = (blade(x, y, dx * 1.1, dy * 1.1, 12 - 5.5 * tip, 2 * side, under)
             + blade(x, y, ux * 0.78, uy * 0.78, 11 - 5.5 * tip, -2 * side, under))
    # La nervatura chiara divide in due ogni fogliolina di sotto.
    low = (blade(x, y, dx, dy, 8.6 - 4 * tip, 2 * side, mid if index % 2 else dark)
           + stroke(f"M{points([(x + dx * 0.2, y + dy * 0.2)])}L{points([(x + dx * 0.78, y + dy * 0.78)])}", light, 0.8, 0.45))
    high = blade(x, y, ux * 0.68, uy * 0.68, 7.6 - 3.6 * tip, -2 * side, light if index % 2 else mid)
    spots = [(x, y), (x + dx * 1.1, y + dy * 1.1), (x + ux * 0.78, y + uy * 0.78)]
    return shade, low, high, (x, y), spots


def frond(curve, width, depth):
    """Una fronda intera."""
    drawn = [leaflets(curve, width, depth, index) for index in range(LEAFLETS)]
    body = "".join("".join(row[layer] for row in drawn) for layer in range(3))
    return body + stroke(f"M{points(curve[:1])}C{points(curve[1:])}", TONES[depth][4], 2, 0.9)


def living_frond(rig, curve, width, depth, phase, parent=None, limp=1.0):
    """La fronda in `JOINTS` pezzi, ognuno attaccato al precedente: l'onda del vento corre verso la punta.

    Qualche fogliolina per pezzo è staccata e trema per conto suo.
    """
    each = LEAFLETS // JOINTS
    last = parent
    for joint in range(JOINTS):
        rows = [leaflets(curve, width, depth, index) for index in range(joint * each, (joint + 1) * each)]
        start = 0.0 if joint == 0 else 0.07 + 0.89 * (joint * each - 0.5) / (LEAFLETS - 1)
        end = 1.0 if joint == JOINTS - 1 else 0.07 + 0.89 * ((joint + 1) * each - 0.5) / (LEAFLETS - 1)
        costa = [cubic(curve, start + (end - start) * step / 4)[0] for step in range(5)]
        rib = stroke(f"M{points(costa[:1])}{spline(costa)}", TONES[depth][4], 2.2 - 0.3 * joint)
        # La fogliolina che trema resta fuori dal pezzo: la sua ombra no.
        loose = 2 + joint % 2 if joint else None
        body = "".join(row[0] for row in rows) + "".join(row[1] for index, row in enumerate(rows) if index != loose)
        body += "".join(row[2] for row in rows) + rib
        box = around([spot for row in rows for spot in row[4]] + costa, 8)
        bend = (0.034 + 0.02 * joint) * limp
        last = rig.piece(body, box, costa[0], sways(bend, 0.34, phase - 0.11 * joint, 0.045 + 0.024 * joint), last)
        if loose is not None:
            _, low, _, root, spots = rows[loose]
            rig.piece(low, around(spots[:2], 7), root, sways(0.18, 1.2 + 0.17 * joint, phase + 0.37 * joint, 0.05), last)


def living_crown(rig, x, y, parent=None):
    """Le fronde attorno a (x, y), da quelle dietro; tra le ultime due file, le noci di cocco."""
    sheet = rig.sheet
    nut = sheet.radial((0, "#d79a72"), (0.45, "#ac7058"), (1, "#7d5058"), at=(0.36, 0.3), radius=0.75)
    for index, (curve, width, depth) in enumerate(FRONDS):
        moved = [(x + px, y + py) for px, py in curve]
        living_frond(rig, moved, width, depth, index * 0.37, parent)
        if index == 5:
            for turn, (cx, cy, r) in enumerate([(-11, 13, 9), (12, 14, 9), (1, 19, 9.4)]):
                shell = oval(x + cx, y + cy, r, r * 1.06, nut) + oval(x + cx - 3, y + cy - 3.6, 2.2, 1.6, "#f0c6a0", 0.7)
                rig.piece(shell, around([(x + cx, y + cy)], r * 1.06 + 1), (x + cx * 0.3, y),
                          sways(0.03, 0.55, 0.3 * turn, 0.04), parent)
    # Il cuore della chioma, dove le fronde si stringono.
    heart = sheet.radial((0, "#5f9560"), (0.6, "#54875f", 0.8), (1, "#4d7b62", 0))
    rig.piece(oval(x, y, 15, 11, heart), around([(x, y)], 16), (x, y), parent=parent)


def living_palm(rig):
    """La palma intera: il tronco si flette appena e porta la chioma."""
    rig.kind("PALM")
    foot = rig.piece(rig.drawn(trunk), (-20, -216, 42, 6), (0, 0), sways(0.008, 0.2, 0, 0.022))
    living_crown(rig, 22, -204, foot)
    living_grass(rig, -20, -3, 27, 3, -0.12)
    living_grass(rig, 21, -3, 30, 4, 0.12)


def trunk(sheet):
    """Il tronco, con la base in (0, 0)."""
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
