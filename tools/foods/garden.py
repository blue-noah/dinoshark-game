"""L'orto e le bacche: tutto quello che cresce basso, dal ravanello alla zucca."""

import math

from .kit import EDGE, GREEN, INK, LEAF, LIME, breath, path, ring, rotate, scale, smooth, wave

RED = ("#ff6f5e", "#dc2c3e", "#8a1a38")
VIOLET = ("#c98af7", "#8f3fca", "#4a2078")


def strawberry(d, i):
    s = wave(i)
    body = "M62 34 C84 28 103 38 103 60 C103 84 82 110 68 118 C64 120 60 120 56 118 C42 110 20 84 20 60 C20 38 40 28 62 34 Z"

    def seeds():
        for row, (y, count) in enumerate(((52, 6), (64, 7), (76, 6), (88, 5), (99, 4), (109, 2))):
            half = (38, 40, 36, 27, 18, 8)[row]
            for one in range(count):
                u = (one + 0.5) / count * 2 - 1
                x, yy = 62 + half * math.sin(u * 1.25) / 0.95, y - 5 * u * u + 2
                turn = u * 22
                d.oval(x, yy + 0.7, 2.9, 3.7, "#8a1a38", turn=turn, opacity=0.65)
                d.oval(x, yy, 1.8, 2.7, "#ffe27a", turn=turn)
                d.oval(x - 0.5, yy - 0.7, 0.6, 1, "#ffffff", turn=turn, opacity=0.85)

    with d.group(transform=scale(1 + 0.13 * s, 1 - 0.07 * s, 62)):
        d.skin(body, RED, 62, 72, 44, seeds, shade=0.55)
        d.gloss(33, 66, 0.95, opacity=0.9)
        flap = 7 * wave(i, -0.12)
        for angle, length, width in ((-150, 34, 15), (-30, 34, 15)):
            d.leaf(62, 36, length, width, angle - flap * (1 if angle < -90 else -1), GREEN, veins=0, edge=3.8, base=0.5)
        d.tube(path("M", 62, 34, "Q", 60, 22, 57 + s, 13), 5.4, LEAF, edge=4.4)
        for angle, length, width in ((176, 41, 18), (4, 41, 18), (146, 32, 17), (34, 32, 17), (90, 23, 18)):
            lean = 0 if angle == 90 else flap * (1 if angle > 90 else -1)
            d.leaf(62, 33, length, width, angle + lean, LEAF, veins=2, edge=3.8, base=0.5)


def blackberry(d, i):
    s = wave(i)
    # Sei file serrate, dal fondo verso chi guarda: ogni granello copre quello sopra.
    drops = []
    for y, xs, r in (
        (54, (33, 48, 64, 80, 95), 11), (67, (26, 41, 56, 72, 87, 102), 11), (80, (30, 47, 64, 81, 98), 11.2),
        (92, (37, 54.5, 73.5, 91), 11), (103, (46, 64, 82), 10.6), (111.5, (56, 72), 8.4),
    ):
        drops += [(x, y, r) for x in xs]
    with d.group(transform=scale(1 + 0.12 * s, 1 - 0.09 * s, 64)):
        d.outline(*(ring(*one) for one in drops), width=EDGE + 1)
        d.fill(ring(64, 80, 34, 30), "#2a0e40")
        for order, (x, y, r) in enumerate(drops):
            colours = (("#c884ea", "#7a2fae", "#34124f"), ("#b874e0", "#6c2a9e", "#2e1048"), ("#d07ad0", "#84298f", "#3c1048"))[order % 3]
            d.berry(x, y, r, colours, edge=2.8, glow="#ff8ad0")
        flap = 8 * wave(i, -0.12)
        for angle, length in ((-158, 38), (-22, 38), (-132, 36), (-48, 36)):
            d.leaf(64, 45, length, 15, angle - flap * (1 if angle < -90 else -1), GREEN, veins=0, edge=3.8, base=0.5)
        d.tube(path("M", 64, 44, "Q", 62, 26, 70 + 2 * s, 12), 5.6, LEAF, edge=4.4)
        for angle, length in ((168, 38), (12, 38), (128, 22), (52, 22), (90, 18)):
            d.leaf(64, 42, length, 15, angle, LEAF, veins=2, edge=3.8, base=0.5)


def crown(d, x, y, size, turn, flat=1.0):
    """La coroncina a stella del mirtillo, vista un po' di lato."""
    points = []
    for one in range(10):
        far = size if one % 2 == 0 else size * 0.55
        angle = math.tau * one / 10 + math.radians(turn)
        points.append((x + far * math.cos(angle), y + far * math.sin(angle) * flat))
    star = "M" + " L".join(f"{a:.1f} {b:.1f}" for a, b in points) + " Z"
    d.oval(x, y + 1, size * 1.05, size * 1.05 * flat, "#8fb0ff", opacity=0.35)
    d.shape(star, "#1f2a6e", 2.6)
    d.oval(x, y, size * 0.4, size * 0.4 * flat, "#4a68c8")


def blueberry(d, i):
    s = wave(i)
    b = breath(i)
    blue = ("#9cc0ff", "#456fe0", "#22307e")
    d.leaf(80, 52, 42, 25, -14 + 9 * wave(i, -0.1), GREEN, bend=-0.08)
    berries = (((60, 38 - 6 * b), 25, (60, 29 - 6 * b, 9, -90, 0.62)), ((35, 82), 27, (26, 81, 9, 170, 1.0)), ((92, 82), 27, (102, 82, 9, 10, 1.0)))
    for order, ((x, y), r, (cx, cy, size, turn, flat)) in enumerate(berries):
        grow = scale(1 + 0.035 * s * (-1 if order == 0 else 1), 1 - 0.035 * s * (-1 if order == 0 else 1), x, y + r)
        with d.group(transform=grow):
            body = ring(x, y, r)
            # La pruina, più chiara in alto.
            d.skin(body, blue, x, y, r, lambda x=x, y=y, r=r: d.oval(x + r * 0.2, y + r * 0.45, r * 0.8, r * 0.4, "#a8b8ff", opacity=0.2, turn=-15), shade=0.6)
            crown(d, cx, cy, size, turn, flat)
            if order == 0:
                d.gloss(x - 14, y + 1, 0.6)
            else:
                d.gloss(x - (2 if order == 1 else 11), y - 14, 0.62, 12)


def grapes(d, i):
    s = wave(i)
    rows = (
        (43, 49, 11.5), (32, 62, 11.5), (62, 53, 12), (81, 55, 12), (97, 60, 10.5),
        (48, 70, 12), (69, 72, 12), (88, 76, 11), (38, 82, 10.5),
        (57, 88, 11.5), (76, 91, 11), (66, 107, 11.5), (50, 100, 9.5),
    )
    with d.group(transform=rotate(2.5 * s, 62, 20)):
        d.tube("M63 46 Q62 24 56 8", 6, GREEN)
        d.tube(path("M", 60, 26, "C", 46, 10, 34 - s, 14, 32 - s, 24, "C", 32, 30, 40, 30, 39, 24), 3, LEAF, edge=4)
        with d.group(transform=scale(1 + 0.05 * s, 1 - 0.03 * s, 62, 44)):
            d.outline(*(ring(*one) for one in rows), width=EDGE + 1)
            d.fill("M42 52 L92 56 L78 96 L62 108 L44 92 Z", "#2f1650")
            for order, (x, y, r) in enumerate(rows):
                bob = 1.2 * wave(i, order * 0.13)
                d.berry(x, y + bob, r, (("#d79cff", "#9646d2", "#4a2078"), ("#c98af7", "#8438be", "#3f1a68"))[order % 2], edge=3.2, glow="#f7a0e0")
        # La foglia di vite, a cinque punte.
        with d.group(transform=rotate(6 * wave(i, -0.12), 64, 34)):
            vine = "M64 35 C70 24 70 16 78 11 C80 16 83 16 87 13 C91 8 97 6 101 8 C100 13 102 16 107 16 C112 17 113 21 111 25 C106 27 106 30 110 34 C111 40 107 45 100 45 C96 42 92 43 89 47 C83 51 76 49 74 44 C70 40 66 40 64 35 Z"
            d.fill(vine, d.linear(70, 14, 100, 46, (0, "#a8e05a"), (0.5, "#53b339"), (1, "#2a7d3c")))
            with d.group(inside=vine):
                d.fill("M64 35 Q86 28 111 25 V60 H64 Z", "#1f6440", 0.35)
                d.line("M64 35 Q86 28 108 21 M78 30 Q82 20 80 14 M78 30.5 Q86 38 86 48 M90 27 Q94 18 100 10 M90 27 Q98 34 106 42", "#d9f28a", 1.8, 0.8)
            d.edge(vine, 4.2)


def carrot(d, i):
    s = wave(i)
    body = "M58 38 C68 32 82 38 87 50 C91 62 86 74 76 82 C56 98 32 112 10 121 C5 122 3 118 5 114 C16 92 36 56 58 38 Z"
    with d.group(transform=rotate(3.5 * s, 12, 118)):
        for angle, length, width, colours, lag in (
            (-106, 38, 19, GREEN, 0.0), (18, 38, 19, GREEN, 0.1), (-78, 43, 21, LEAF, -0.05), (-10, 42, 21, LEAF, 0.05), (-44, 52, 24, LEAF, -0.1),
        ):
            sway = 7 * wave(i, -0.15 + lag)
            light, main, deep = colours
            with d.group(transform=f"translate(74 50) {rotate(angle + sway, 0, 0)}"):
                # Una fronda: ciuffi tondi lungo il gambo, più grandi a metà.
                l, w = length, width / 2
                tufts = [(l * at, side * w * wide, w * r) for at, wide, r in ((0.42, 0.62, 0.62), (0.62, 0.72, 0.66), (0.8, 0.5, 0.56)) for side in (-1, 1)]
                tufts.append((l * 0.92, 0, w * 0.6))
                stalk = path("M", 0, 0, "H", l * 0.9)
                d.outline(*(ring(*one) for one in tufts), width=8.4)
                d.line(stalk, INK, 9)
                d.line(stalk, main, 5)
                for x, y, r in tufts:
                    d.oval(x, y, r, r, d.radial(x, y - r * 0.3, r * 1.5, (0, light), (0.5, main), (1, deep)))
                    d.line(path("M", x - r * 0.9, y * 0.35, "L", x + r * 0.2, y * 1.12), "#e4f8a0", 1.4, 0.7)
                d.line(stalk, "#d9f28a", 1.8, 0.85)

        def rings():
            d.line("M50 48 q6 1 9 6 M88 66 q-7 -2 -13 -9 M38 64 q8 2 11 8 M74 82 q-6 -2 -10 -8 M26 84 q6 1 9 6 M54 97 q-5 -1 -8 -6 M17 100 q4 1 6 4", "#b8402a", 2.4, 0.7)
            d.line("M51 51 q5 1 7.6 5 M39.4 67 q6.6 2 9 7 M27 87 q5 1 7.6 5", "#ffe0a0", 1.6, 0.6)
            d.oval(75, 46, 14, 8, d.radial(75, 46, 14, (0, "#7d3a24", 0.6), (1, "#7d3a24", 0)), turn=45)

        d.skin(body, ("#ffb85c", "#f67c28", "#c2402c"), 50, 76, 44, rings, shade=0.5)
        d.line("M56 47 Q38 64 25 88", "#fff0c8", 4, 0.85)
        d.line("M21 96 L18.6 101", "#fff0c8", 3.6, 0.85)


def radish(d, i):
    flap = breath(2 * i % 8)
    hop = -3 * flap - 3.5
    with d.group(transform=f"translate(0 {hop:.2f})"):
        for angle, length, width, colours in (
            (-122 - 44 * flap, 53, 25, LEAF), (-50 + 44 * flap, 49, 24, GREEN), (-84, 57, 27, LEAF),
        ):
            d.leaf(64, 65, length, width, angle, colours, veins=4, base=0.3, blunt=True)
        root = "M64 61 C82 60 92 72 92 86 C91 99 80 107 72 111 C69 115 68 120 66 126 C64 127 62 126 62 124 C62 118 60 114 57 111 C48 107 39 99 38 86 C38 72 47 61 64 61 Z"

        def tail():
            d.fill("M34 98 C46 96 50 103 58 101 C64 99 68 104 74 101 C80 97 88 99 96 96 V130 H34 Z", "#fff6e4")
            d.line("M38 97 C46 95 50 102 58 100 C64 98 68 103 74 100 C80 96 86 98 92 95", "#ff9ab4", 3, 0.8)
            d.line("M50 107 q4 2 6 5 M76 107 q-3 1 -5 4 M64 108 v8", "#d9b8a8", 1.6, 0.8)

        d.skin(root, ("#ff8a9a", "#e02c4a", "#8c1a40"), 64, 84, 27, tail, shade=0.4)
        d.gloss(52, 80, 0.85)
        d.tube("M58 62 Q64 59 71 62", 5, GREEN, edge=0)


def broccoli(d, i):
    b = breath(i)
    stalk = "M44 70 C50 78 47 92 45 110 C45 118 51 120 64 120 C77 120 83 118 83 110 C81 92 78 78 86 70 Z"
    # I ciuffi: x, y, raggio, dal fondo verso chi guarda.
    puffs = (
        (64, 26, 20), (40, 32, 18), (89, 32, 18), (24, 48, 15.5), (105, 48, 15), (22, 62, 12), (107, 62, 12),
        (52, 46, 20), (80, 46, 20), (37, 62, 14.5), (92, 62, 14.5), (65, 58, 18),
    )
    with d.group(transform=scale(1 - 0.1 * b, 1, 64, 120)):

        def fibre():
            d.line("M55 84 Q54 100 53 116 M64 82 V117 M73 84 Q74 100 75 116", "#6fae3c", 2, 0.55)

        d.skin(stalk, ("#eefaa8", "#bfe46a", "#6aa83c"), 62, 96, 26, fibre, shade=0.45)
        d.line("M50 80 L40 68 M64 82 V68 M78 80 L88 68", "#8fcb50", 7)
        d.fill("M38 66 H92 L82 80 Q64 72 47 80 Z", "#1c4a38", 0.75)
    with d.group(transform=scale(1 - 0.11 * b, 1 + 0.06 * b, 64, 76)):
        d.outline(*(ring(x, y, r) for x, y, r in puffs), width=EDGE + 0.6)
        for order, (x, y, r) in enumerate(puffs):
            light, main, deep = ("#8ee04e", "#46a83c", "#1f6440") if order >= 7 else ("#74cc48", "#3a9640", "#1b563c")
            d.oval(x, y, r, r, d.radial(x - r * 0.3, y - r * 0.45, r * 1.5, (0, light), (0.5, main), (1, deep)))
            # I boccioli: tanti puntini, chiari in alto e scuri in basso.
            for one in range(20):
                angle, far = one * 2.39996 + order, r * 0.86 * math.sqrt((one + 0.5) / 20)
                px, py = x + far * math.cos(angle), y + far * math.sin(angle)
                lit = (py - y) < -r * 0.05 and (px - x) < r * 0.5
                d.oval(px, py, 2.1, 1.9, "#c4f27a" if lit else "#1b563c", opacity=0.6 if lit else 0.32)
            d.line(path("M", x - r * 0.9, y + r * 0.42, "A", r, r, "0 0 0", x + r * 0.9, y + r * 0.42), "#163f34", 2.2, 0.55)


def corn(d, i):
    b = breath(i)
    cob = "M64 8 C80 8 88 26 88 48 C88 74 78 96 64 104 C50 96 40 74 40 48 C40 26 48 8 64 8 Z"
    # Le brattee dietro, dritte ai lati.
    for side in (-1, 1):
        flip = f"translate({64} 0) scale({side} 1) translate(-64 0)"
        with d.group(transform=flip):
            back = path("M", 76, 88, "C", 92 - 3 * b, 72, 94 - 5 * b, 48, 92 - 6 * b, 34, "C", 91 - 6 * b, 26, 98 - 6 * b, 20, 106 - 8 * b, 24, "C", 101 - 7 * b, 32, 104 - 7 * b, 44, 104 - 6 * b, 58, "C", 104 - 5 * b, 76, 94, 92, 80, 98, "Z")
            d.fill(back, d.linear(80, 30, 106, 90, (0, "#53b339"), (1, "#1f6440")))
            d.line(path("M", 98 - 6 * b, 30, "Q", 99 - 6 * b, 60, 86, 88), "#a8e05a", 2, 0.7)
            d.edge(back, 4.4)

    def kernels():
        for row in range(13):
            for column in range(-3, 4):
                angle = column * 0.46
                x, w = 64 + 25 * math.sin(angle), 4.9 * math.cos(angle) + 0.4
                y = 13 + row * 7.6 + 2.2 * (1 - math.cos(angle)) * -4
                tone = (row * 5 + column * 3) % 7
                main = "#ffd23f" if abs(column) < 2 else "#f9ae38"
                main = "#ffbf3a" if tone == 0 else main
                d.oval(x, y, w, 4.5, d.radial(x - w * 0.3, y - 1.8, 7.4, (0, "#fff6b0"), (0.45, main), (1, "#d9752c")))
                d.oval(x - w * 0.3, y - 1.8, w * 0.3, 1, "#ffffff", opacity=0.85)

    with d.group(transform=scale(1 - 0.05 * b, 1, 64)):
        d.skin(cob, ("#e8a03a", "#c8702c", "#96483a"), 64, 50, 34, kernels, shade=0.45, rim=0.2)
    # Le brattee davanti, con la punta che ricade.
    for side in (-1, 1):
        flip = f"translate({64} 0) scale({side} 1) translate(-64 0)"
        with d.group(transform=flip):
            tip = 7 * b
            front = path("M", 64, 122, "C", 84, 120, 98 - 2 * b, 100, 97 - 3 * b, 74 - tip * 0.6, "C", 99, 70 - tip, 106, 70 - tip, 108, 84 - tip, "C", 112, 87 - tip, 117, 84 - tip, 116, 78 - tip, "C", 115, 64 - tip, 104, 58 - tip, 94, 62 - tip, "C", 80, 68 - tip, 70, 86 - 0.5 * tip, 62, 102, "Z")
            d.fill(front, d.linear(70, 66, 96, 118, (0, "#7ccb4a"), (0.45, "#46a53a"), (1, "#1f6440")))
            with d.group(inside=front):
                d.line(path("M", 66, 118, "C", 72, 98, 82, 80, 98, 65 - tip), "#c4ec7a", 2.6, 0.8)
                d.line(path("M", 72, 119, "C", 82, 104, 88, 90, 92, 76 - tip * 0.6, "M", 65, 110, "C", 70, 96, 78, 82, 88, 70 - tip), "#1f6440", 1.8, 0.6)
                d.line(path("M", 94, 65 - tip, "C", 104, 60 - tip, 112, 66 - tip, 113, 80 - tip), "#d9f28a", 5, 0.9)
            d.edge(front, 4.6)


def peas(d, i):
    b = breath(i)
    pod = "M112 11 C115 9 121 9 118 15 C116 20 114 24 114 30 C113 66 80 104 40 111 C28 113 20 115 12 119 C8 120 7 116 10 113 C16 106 18 100 22 90 C36 56 64 32 96 25 C104 23 108 17 112 11 Z"
    mouth = "M102 31 C100 56 76 88 46 100 C36 104 28 105 22 107 C24 96 34 78 50 62 C66 46 84 36 102 31 Z"
    with d.group(transform=rotate(2 * wave(i), 64, 64)):
        d.skin(pod, ("#a8e05a", "#4aaa3c", "#1f6440"), 62, 68, 48, shade=0.55)
        d.fill(mouth, d.linear(48, 60, 78, 92, (0, "#143c30"), (1, "#2a7d3c")))
        with d.group(inside=mouth):
            # I piselli scorrono nel baccello, e l'ultimo fa capolino.
            slide = 7 * b
            for order, (x, y, r) in enumerate(((36, 95, 9.5), (52, 79, 12), (70, 62, 12), (87, 46, 9.5))):
                d.berry(x + slide * 0.7, y - slide * 0.7, r * (1 + 0.05 * wave(i, order * 0.2)), LIME, edge=3.4, glow="#f4ffc0")
        d.line(mouth, INK, 3.4)
        d.line("M22 104 C46 100 88 74 106 34", "#c4ec7a", 2.6, 0.8)
        d.line("M34 106 C62 98 96 70 108 40", "#1f6440", 1.8, 0.5)
        d.line("M110 16 L116 12", "#a8e05a", 2, 0.9)


def purple_cabbage(d, i):
    b = breath(i)
    # Tonda ma non liscia: il bordo di ogni foglia sporge un poco.
    body = "M40 17 C50 11 60 14 66 12 C76 9 86 13 92 18 C108 21 121 42 119 64 C121 86 110 106 91 111 C82 118 70 115 61 117 C50 118 40 114 34 110 C17 104 7 86 9 66 C7 44 20 22 40 17 Z"
    left = "M38 20 C54 28 66 44 68 60 C70 72 66 84 60 92 C58 102 60 110 62 122 H0 V20 Z"
    right = "M92 18 C78 26 70 38 66 48 C70 62 74 72 68 82 C62 92 60 104 62 122 H130 V20 Z"
    with d.group(transform=scale(1 - 0.12 * b, 1, 64, 116)):

        def leaves():
            d.fill("M30 8 H100 V50 H60 Z", d.linear(66, 10, 68, 46, (0, "#d9a2ff"), (1, "#7c34b8")))
            d.line("M67 48 C66 36 66 26 68 14 M66 34 C60 30 56 24 54 16 M67 28 C74 26 78 20 80 14", "#ffe9f7", 2.2, 0.85)
            for one, paint in ((right, d.linear(120, 20, 66, 100, (0, "#a558dc"), (0.55, "#7c34b8"), (1, "#54228c"))), (left, d.linear(14, 24, 66, 104, (0, "#c07cf0"), (0.5, "#8f3fca"), (1, "#5c2696")))):
                d.fill(one, paint)
            veins = "#ffe9f7"
            d.line("M36 120 C34 96 26 70 20 46 M33 96 C42 84 48 72 50 54 M29 78 C22 74 16 70 10 62 M27 66 C34 58 36 48 36 36 M35 108 C44 102 52 94 56 84 M31 90 C24 90 16 86 10 80", veins, 2.6, 0.8)
            d.line("M88 120 C92 96 100 72 104 44 M92 98 C84 90 80 80 80 66 M97 78 C104 76 112 70 118 62 M99 66 C92 58 90 48 92 34 M90 108 C82 104 76 98 74 90 M95 90 C102 92 110 90 118 84", veins, 2.6, 0.7)
            d.line("M36 118 C34 100 30 84 25 66 M88 118 C90 102 95 86 99 70", "#ffffff", 5, 0.8)
            d.line("M38 23 C52 30 63.6 45 65 60 C66.4 72 63 83 57 91 C55 101 57 110 58 120", "#e0b0ff", 3, 0.8)
            d.line("M92 18 C78 26 70 38 66 48", INK, 4)
            d.line("M95 21 C83 28 75 38 71 48", "#d79cff", 2.4, 0.7)
            d.line("M38 20 C54 28 66 44 68 60 C70 72 66 84 60 92 C58 102 60 110 62 122", INK, 4)

        d.skin(body, VIOLET, 62, 64, 54, leaves, shade=0.45)
        d.gloss(29, 40, 0.95, opacity=0.8)


def cucumber(d, i):
    b = breath(i)
    whole = "M114 14 C116 9 121 11 119 16 C122 34 114 52 100 64 C84 78 64 98 42 110 C28 116 14 114 10 104 C6 92 12 82 24 74 C44 60 60 36 84 20 C94 13 106 11 114 14 Z"

    def stripes():
        for shift, colour, width, see in ((0, "#a8e05a", 3.4, 0.75), (10, "#8ed648", 2.6, 0.5), (21, "#6fc04a", 2.4, 0.4)):
            d.line(path("M", 106 + shift * 0.5, 20 + shift * 0.8, "C", 80 + shift, 28 + shift, 52 + shift, 66 + shift * 0.9, 18 + shift, 90 + shift * 0.7), colour, width, see)
        for x, y in ((92, 26), (76, 40), (60, 58), (44, 74), (28, 90), (104, 38), (90, 52), (74, 68), (110, 24)):
            d.oval(x + 3, y + 2, 2.4, 2, "#1b563c", opacity=0.6)
            d.oval(x + 2.3, y + 1.3, 1.1, 0.9, "#d9f28a", opacity=0.95)

    d.skin(whole, ("#74cc48", "#349240", "#17503a"), 60, 64, 50, stripes, shade=0.6)
    d.line("M88 24 C72 34 58 54 44 66", "#f4ffd8", 3.6, 0.75)
    d.tube("M112 17 Q115 12 119 9", 4.6, LEAF, edge=4.4)
    # La fettina rotola piano sul cetriolo.
    with d.group(transform=f"translate({3 * b:.2f} {-11 * b:.2f}) {rotate(28 * wave(i), 82, 94)}"):
        cx, cy = 82, 94
        d.oval(cx, cy, 24, 24, "#349240", stroke=EDGE)
        d.oval(cx, cy, 20.6, 20.6, d.radial(cx, cy, 21, (0, "#f8fdd0"), (0.45, "#e2f5a0"), (0.8, "#c0e670"), (1, "#8fcf50")))
        for one in range(3):
            angle = math.tau * one / 3 - math.pi / 2
            with d.group(transform=rotate(math.degrees(angle), cx, cy)):
                d.oval(cx + 10, cy, 7.4, 6.4, "#a8d85a", opacity=0.6)
                for sx, sy, turn in ((7, -2.6, 20), (7, 2.6, -20), (12, -3.4, 12), (12, 3.4, -12), (15, 0, 0)):
                    d.oval(cx + sx, cy + sy, 2.4, 1.2, "#fffce0", turn=turn)
                    d.line(path("M", cx + sx - 1.6, cy + sy + 1.1, "h", 3), "#5a9a38", 0.9, 0.7)
    d.oval(75 + 3 * b, 80 - 11 * b, 6, 2, "#ffffff", turn=-28, opacity=0.6)


def eggplant(d, i):
    b = breath(i)
    lean = 9 * b
    body = "M76 34 C92 34 106 44 108 58 C111 84 88 119 50 119 C28 119 16 106 17 90 C18 72 32 66 46 58 C58 52 62 40 76 34 Z"
    with d.group(transform=rotate(lean, 56, 104) + " " + scale(1 + 0.02 * b, 1 - 0.03 * b, 56, 119)):
        d.skin(
            body, ("#b86af0", "#7c34b8", "#2e1650"), 58, 82, 46,
            lambda: (d.line("M104 56 C104 84 84 108 52 112", "#c98af7", 3, 0.5), d.oval(60, 72, 30, 14, "#d79cff", opacity=0.18, turn=-40)), shade=0.7,
        )
        d.line("M56 62 C42 70 30 75 28 87", "#ffffff", 5.4, 0.92)
        d.oval(29, 97, 2.6, 3.6, "#ffffff", opacity=0.9)
        # Il calice, con le punte che ricadono sulla buccia.
        d.tube(path("M", 90, 32, "C", 93, 22, 94, 16, 100 + 3 * wave(i), 8), 7, GREEN)
        cap = "M90 24 C100 24 110 34 112 46 C113 54 111 62 107 67 C103 63 100 58 99 53 C95 58 90 62 86 63 C85 57 84 52 84 48 C78 52 70 54 62 53 C65 47 67 43 69 40 C74 30 82 24 90 24 Z"
        d.skin(cap, LEAF, 88, 44, 24, lambda: d.line("M90 27 Q80 38 68 50 M91 27 Q90 42 87 58 M93 27 Q104 42 106 62", "#d9f28a", 2, 0.7), shade=0.5)


def pumpkin(d, i):
    b = breath(i)
    skin = ("#ffbe58", "#f5832a", "#b83e2a")
    ribs = ((26, 21, 36), (102, 21, 36), (41, 24, 41), (87, 24, 41), (64, 25, 45))
    with d.group(transform=scale(1 - 0.035 * b, 1 + 0.02 * b, 64, 123)):
        d.outline(*(ring(x, 78, rx, ry) for x, rx, ry in ribs))
        for x, rx, ry in ribs:
            d.oval(x, 78, rx, ry, d.radial(x - rx * 0.35, 58, ry * 1.6, (0, skin[0]), (0.4, skin[1]), (1, skin[2])))
            with d.group(inside=ring(x, 78, rx, ry)):
                d.line(path("M", x - rx * 0.66, 96, "Q", x - rx * 0.9, 76, x - rx * 0.5, 52), "#ffdc92", 2.6, 0.55)
                d.line(path("M", x + rx * 0.4, 118, "Q", x + rx * 0.78, 80, x + rx * 0.4, 44), "#c8502a", 2, 0.5)
            d.line(ring(x, 78, rx, ry), "#8f2c30", 2.6, 0.9)
        d.gloss(52, 62, 1.0)
        d.oval(27, 62, 2.4, 6, "#ffffff", opacity=0.7, turn=16)
        d.oval(66, 42, 24, 8, "#7d2430", opacity=0.55)
    # Il picciolo con il viticcio, che si arriccia e si distende.
    curl = 4 * wave(i)
    d.tube(path("M", 76, 20, "C", 88, 8, 104, 8 + curl * 0.4, 112, 16 + curl * 0.6, "C", 119, 25 + curl, 110, 33 + curl, 104, 27 + curl, "C", 101, 22 + curl, 107, 19 + curl, 109, 23 + curl), 3.4, LEAF, edge=4.6)
    stem = "M52 46 C58 40 58 28 62 18 C65 9 76 5 86 9 C90 12 88 18 83 18 C76 20 74 30 80 46 C76 52 70 48 66 51 C62 48 56 52 52 46 Z"
    d.skin(stem, LEAF, 68, 28, 20, lambda: d.line("M59 45 Q66 28 74 12 M72 46 Q69 30 76 15", "#2a7d3c", 2, 0.65), shade=0.55)


def red_pepper(d, i):
    s = wave(i)
    body = "M64 36 C72 27 88 27 98 32 C112 39 113 58 109 74 C106 92 104 110 94 118 C88 123 80 122 76 119 C70 123 58 123 52 119 C46 122 38 122 33 117 C24 108 22 90 19 74 C15 58 17 39 30 32 C40 27 56 27 64 36 Z"

    def lobes():
        d.fill("M84 40 C98 60 92 96 80 124 H120 V30 Z", "#8a1a38", 0.3)
        d.line("M50 40 C38 56 40 94 52 119 M80 40 C92 56 90 94 77 119", "#6d1434", 3, 0.75)
        d.line("M54.5 42 C43 58 45 92 55.5 114 M84.6 42 C96 58 94 92 82 114", "#ff9a7a", 2, 0.5)
        d.oval(64, 40, 28, 10, d.radial(64, 40, 28, (0, "#5e1230", 0.8), (1, "#5e1230", 0)))

    with d.group(transform=rotate(-1.2 * s, 64, 122)):
        d.skin(body, RED, 62, 76, 47, lobes, shade=0.5)
        d.gloss(58, 64, 1.1)
        d.oval(27, 58, 2.8, 8, "#ffffff", opacity=0.75, turn=4)
        bend = 9 * wave(i, 0.25)
        d.tube(path("M", 65, 42, "C", 66, 28, 66 + bend * 0.3, 18, 66 + bend, 10), 10, GREEN)
        d.oval(66 + bend, 8.6, 4.6, 2.6, "#c4ec7a")
        d.skin("M50 42 C54 34 60 36 65 34 C70 36 77 34 81 42 C77 49 72 45 66 48 C60 45 54 49 50 42 Z", GREEN, 65, 41, 13, edge=4.2)


def tomato(d, i):
    b = breath(i)
    body = "M64 31 C78 25 119 27 120 72 C120 102 96 119 64 119 C32 119 8 102 8 72 C9 27 50 25 64 31 Z"

    def folds():
        d.line("M64 34 C44 36 30 48 26 66 M64 34 C84 36 98 48 102 66 M64 36 C58 46 56 56 56 66", "#8a1a38", 2.6, 0.3)
        d.oval(64, 38, 34, 12, d.radial(64, 38, 32, (0, "#6d1434", 0.7), (1, "#6d1434", 0)))
        d.oval(38, 58, 20, 14, d.radial(38, 58, 19, (0, "#ffb05a", 0.6), (1, "#ffb05a", 0)), turn=-30)

    with d.group(transform=scale(1 - 0.12 * b, 1 + 0.05 * b)):
        d.skin(body, ("#ff7a58", "#e2303a", "#8f1a36"), 62, 74, 50, folds, shade=0.5)
        d.gloss(33, 60, 1.25, -4)
    y = 36 - 4 * b
    with d.group(transform=f"translate(0 {y - 36:.2f})"):
        flap = 6 * wave(i)
        d.tube(path("M", 64, 34, "Q", 63, 22, 62 + 2 * wave(i), 13), 6, LEAF, edge=4.6)
        for angle, length, width in ((-164, 33, 13), (-16, 33, 13), (132, 32, 15), (48, 32, 15), (94, 25, 15)):
            side = 0 if angle == 94 else 1 if angle < -90 or angle > 94 else -1
            d.leaf(64, 35, length, width, angle + side * flap, LEAF if angle > 0 else GREEN, veins=0, edge=4, base=0.55, bend=0.06 * side)
        d.oval(64, 35, 4.4, 3, "#a8e05a")


FOODS = {
    "strawberry": strawberry, "blackberry": blackberry, "blueberry": blueberry, "grapes": grapes, "carrot": carrot,
    "radish": radish, "broccoli": broccoli, "corn": corn, "peas": peas, "purple_cabbage": purple_cabbage,
    "cucumber": cucumber, "eggplant": eggplant, "pumpkin": pumpkin, "red_pepper": red_pepper, "tomato": tomato,
}
