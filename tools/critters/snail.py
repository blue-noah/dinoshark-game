"""La lumaca: si allunga e si accorcia, e un'onda le corre sotto la pancia. La demoniaca ha la
spirale di brace e le corna sugli occhi."""

import math

from .kit import EMBER, INK, OUTLINE, Drawing, path, rotate, smooth, wave

CALM = {
    "shell": ("#e79aca", "#b9609c", "#7a2f66"), "spiral": "#7a2048", "edge": "#f9c9e4", "band": "#cf7cb2",
    "body": ("#fff0a0", "#ffd23f", "#f0a83a"), "sole": ("#f9e8bd", "#dfae74", "#b98552"), "rim": "#fffbe0", "spot": "#e8a030",
}
DEMON = {
    "shell": ("#8f55c4", "#5b2a86", "#2f1450"), "spiral": "#f5853f", "edge": "#ffd23f", "band": "#7a3fae",
    "body": ("#c3b3d6", "#9384a8", "#6f5f8e"), "sole": ("#a898bd", "#7f6f9a", "#574770"), "rim": "#eadff5", "spot": "#6b5a8c",
}
CX, CY, RADIUS = 76.5, 89.5, 51.5


def spiral(turns=2.15, steps=64):
    """La spirale del guscio, dal centro al bordo in basso."""
    points = []
    for step in range(steps + 1):
        t = step / steps
        angle = math.tau * turns * t + 0.45
        radius = 5 + (RADIUS - 5) * t**1.4
        # Il centro sta un po' in basso a sinistra, come nello sprite.
        x = CX - 5 * (1 - t) + radius * math.cos(angle)
        y = CY + 6 * (1 - t) + radius * math.sin(angle)
        points.append((x, y))
    return points


def frame(index, demonic):
    colours = DEMON if demonic else CALM
    d = Drawing()
    reach = 3.2 * wave(index)
    nod = 1.6 * wave(index, 0.2)
    light, main, deep = colours["body"]
    head = 152 + reach
    # Il piede ondula: tre gobbe che scorrono verso la coda.
    def lift(x):
        return 1.5 * (1 + math.sin(math.tau * (x / 44 + index / 8)))

    tail = 21 + 1.8 * wave(index, 0.5)
    under = [(157, 154.6)] + [(x, 156.4 - lift(x)) for x in range(148, 28, -8)] + [(tail + 3, 156.4), (tail, 154)]
    body = (
        path("M", tail, 154, "C", tail + 4, 146, 44, 140, 62, 137, "L", 108, 134, "C", 116, 128, 119, 112, 119, 98,
             "C", 121, 84 + nod, head - 18, 75 + nod, head, 75 + nod, "C", head + 15, 75 + nod, head + 22, 86 + nod, head + 22, 101 + nod,
             "C", head + 23, 124, 172, 146, 157, 154.6)
        + smooth(under).replace("M157 154.6", "") + " Z"
    )
    eyes = [(140 + reach * 1.3, 49 + nod), (169 + reach * 1.3, 49 + nod)]
    stalks = [
        path("M", base - 6, 88, "C", base - 6, 76, x - 4.6, y + 18, x - 4.6, y + 6, "H", x + 4.6, "C", x + 4.6, y + 18, base + 7, 78, base + 7, 88, "Z")
        for (x, y), base in zip(eyes, (head - 10, head + 11))
    ]
    d.outline(body, *stalks)
    for one in stalks:
        d.fill(one, d.linear(0, 56, 0, 88, (0, light), (1, main)))
    d.fill(body, d.linear(150, 74, 128, 152, (0, light), (0.45, main), (1, deep)))
    with d.group(inside=body):
        # La suola, più scura, con la frangia chiara in basso.
        d.fill("M14 160 V142 C40 136 92 136 116 141 C136 145 150 143 176 128 V160 Z", d.linear(0, 136, 0, 157, (0, colours["sole"][0]), (0.5, colours["sole"][1]), (1, colours["sole"][2])))
        d.line("M22 148 C48 141 90 141 114 145.5 C136 149 152 146 172 131", colours["rim"], 2.4, 0.55)
        for step in range(8):
            x = 30 + step * 18 - index / 8 * 18
            d.line(path("M", x, 149, "q 3 3 1 7"), colours["sole"][2], 2, 0.5)
        d.line(path("M", head + 16, 90 + nod, "C", head + 18, 108, 166, 126, 158, 134), colours["rim"], 4, 0.7)
        d.line(path("M", head - 13, 82 + nod, "Q", head - 4, 78.4 + nod, head + 6, 79.4 + nod), colours["rim"], 3, 0.85)
        d.dots(colours["spot"], 0.5, (138, 112, 2.4), (145, 121, 1.8), (136, 124, 1.6), (150, 113, 1.5), (142, 131, 1.9), (155, 124, 1.5))
        d.oval(CX + 3, CY + 2, RADIUS + 7, RADIUS + 5, INK, opacity=0.2)
        if not demonic:
            d.cheek(head - 9, 97 + nod, 8, 6.4)
            d.cheek(head + 17, 97 + nod, 6, 6)
    # Il guscio, che dondola appena.
    with d.group(transform=rotate(1.6 * wave(index, 0.35), 76, 140)):
        ring = path("M", CX - RADIUS, CY, "A", RADIUS, RADIUS, "0 1 1", CX + RADIUS, CY, "A", RADIUS, RADIUS, "0 1 1", CX - RADIUS, CY, "Z")
        d.shape(ring, d.radial(60, 68, 84, (0, colours["shell"][0]), (0.42, colours["shell"][1]), (1, colours["shell"][2])))
        line = spiral()
        with d.group(inside=ring):
            # Le righe di crescita, a raggiera tra un giro e l'altro.
            for step in range(16, 62, 2):
                (x, y), t = line[step], step / 64
                inward = 0.8 if t > 0.55 else 0.72
                cx, cy = CX - 5 * (1 - t), CY + 6 * (1 - t)
                d.line(path("M", cx + (x - cx) * 0.94, cy + (y - cy) * 0.94, "L", cx + (x - cx) * inward, cy + (y - cy) * inward), colours["band"], 3, 0.5)
            curve = smooth(line)
            shifted = smooth([(x - 1.6, y - 2.2) for x, y in line])
            if demonic:
                d.line(curve, "#7a2048", 9, 0.75)
                d.line(curve, colours["spiral"], 5.6)
                d.line(smooth([(x - 0.7, y - 0.9) for x, y in line]), colours["edge"], 2, 0.9)
            else:
                d.line(shifted, colours["edge"], 3.4, 0.75)
                d.line(curve, colours["spiral"], 4.6)
            d.fill("M22 104 C38 136 92 150 130 106 V150 H22 Z", colours["shell"][2], 0.35)
            d.line("M33 76 C38 58 52 46 70 43", "#ffffff", 5, 0.55)
            d.line("M80 42.5 Q86 43 91 45", "#ffffff", 4.4, 0.45)
    # Gli occhi e il muso.
    if demonic:
        for (x, y), side in zip(eyes, (-1, 1)):
            d.horn(x + side * 4.5, y - 9, 0.72, side * 8, EMBER, flip=side > 0)
            d.angry_eye(x, y, 11, 11, -side * 24, "#7a3fae", look=2, stroke=OUTLINE - 1)
    else:
        for x, y in eyes:
            d.ball_eye(x, y, 11.4, look=(2.8, 0.4))
    m = head + 5
    if demonic:
        grin = path("M", m - 14, 98 + nod, "Q", m, 106 + nod, m + 14, 98 + nod, "Q", m + 9, 114 + nod, m, 114 + nod, "Q", m - 9, 114 + nod, m - 14, 98 + nod, "Z")
        with d.group(inside=grin):
            d.fill(grin, "#3a1038")
            d.oval(m, 114 + nod, 8, 4, "#d8324a")
            d.fill(path("M", m - 16, 95 + nod, "l 6.5 11.4 L", m - 5, 102 + nod, "l 3.4 6.6 L", m + 1.6, 102.6 + nod, "l 3.4 6 L", m + 9, 101 + nod, "l 2.4 5 L", m + 16, 95 + nod, "Z"), "#fff6e4")
        d.line(grin, INK, 2.5)
        d.line(path("M", m - 16, 96 + nod, "l 2.6 2.4 M", m + 16, 96 + nod, "l -2.6 2.4"), INK, 2.5)
    else:
        d.line(path("M", m - 7, 92 + nod, "Q", m, 100.5 + nod, m + 7, 92 + nod), INK, 3)
        d.line(path("M", m - 8.8, 91.2 + nod, "l 2.4 1.4 M", m + 8.8, 91.2 + nod, "l -2.4 1.4"), INK, 2.5)
    return d
