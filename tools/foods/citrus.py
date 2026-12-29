"""Gli agrumi, il kiwi e la frutta del sud: arancia, mandarino, limone, lime, banana, ananas, anguria."""

import math

from .kit import EDGE, GREEN, LEAF, breath, path, ring, rotate, scale, wave

ORANGE = ("#ffc45a", "#f5832a", "#c8432a")


def pores(d, colour, opacity, cx, cy, rx, ry, count=46):
    """La buccia a pori degli agrumi: puntini a girasole, più fitti verso il bordo."""
    for one in range(count):
        far = math.sqrt((one + 0.5) / count)
        angle = one * 2.39996
        d.oval(cx + rx * far * math.cos(angle), cy + ry * far * math.sin(angle), 1.15, 0.9, colour, opacity=opacity)


def orange(d, i):
    b = breath(i)
    with d.group(transform=scale(1 - 0.08 * b, 1 + 0.03 * b)):
        d.skin(ring(64, 70, 51, 49.5), ORANGE, 64, 70, 50, lambda: pores(d, "#b8401f", 0.4, 64, 72, 46, 44))
        d.oval(41, 47, 13, 10, d.radial(41, 47, 13, (0, "#fff3b0", 0.9), (1, "#ffd23f", 0)), turn=-35)
        d.gloss(38, 50, 0.95)
        d.fill("M55 27 L59 22 L62 25 L67 20 L69 26 L75 27 L69 31 L68 36 L62 32 L56 34 L58 30 Z", "#2a7d3c")
        d.oval(64, 27.5, 3, 2.3, "#a8e05a")
    d.leaf(65, 25 - 3 * b, 52, 27, 7 + 9 * wave(i), GREEN, bend=-0.16, veins=4)


def mandarin(d, i):
    b = breath(i)
    body = ring(55, 62, 47, 38)
    with d.group(transform=scale(1 - 0.08 * b, 1 + 0.12 * b, 55, 100)):
        d.skin(body, ORANGE, 55, 60, 44, lambda: pores(d, "#b8401f", 0.4, 55, 64, 42, 34, 40))
        d.oval(33, 45, 12, 9, d.radial(33, 45, 12, (0, "#fff3b0", 0.9), (1, "#ffd23f", 0)), turn=-30)
        d.gloss(30, 48, 0.85)
        d.line("M55 34 q-8 1 -14 5 M55 34 q8 1 13 5 M55 34 q-1 6 -4 9 M55 34 q3 5 7 8", "#b8401f", 2, 0.55)
        d.fill("M48 33 L52 30 L53 25 L58 26 L59 30 L64 33 L59 36 L56 40 L52 37 Z", "#2a7d3c")
        d.oval(55, 32, 3, 2.3, "#a8e05a")
    # Lo spicchio dondola sulla sua pancia.
    slice_ = "M58 75 C74 80 94 76 109 66 C120 66 123 80 117 92 C110 107 92 114 78 110 C64 106 55 90 58 75 Z"
    pulp = "M63 80 C78 84 96 80 110 71 C117 72 117 82 112 90 C106 102 92 108 80 105 C69 102 62 92 63 80 Z"
    with d.group(transform=rotate(7 * wave(i), 90, 110)):
        d.skin(slice_, ("#fff6dc", "#ffe0a8", "#e88a3a"), 88, 90, 28, shade=0.25)
        d.fill(pulp, d.linear(80, 74, 94, 108, (0, "#ffc04a"), (0.5, "#f98a2c"), (1, "#e2602a")))
        with d.group(inside=pulp):
            for x, y, turn in ((70, 88, 62), (77, 92, 72), (84, 93, 84), (91, 91, 96), (98, 88, 108), (105, 82, 120), (76, 101, 70), (87, 102, 88), (98, 98, 104), (106, 91, 118)):
                d.oval(x, y, 5.4, 2.4, "#ffd87a", turn=turn, opacity=0.7)
            d.line("M66 82 C80 87 97 83 110 74", "#fff6d0", 2.4, 0.85)
        d.line(pulp, "#d9702a", 1.3, 0.6)


def lemon(d, i):
    s = wave(i)
    body = "M101 16 C108 16 107 24 106 31 C111 52 106 78 88 94 C74 106 56 110 43 106 C38 112 28 114 26 108 C24 103 26 97 24 92 C16 74 22 46 40 30 C54 18 74 14 88 20 C92 20 96 16 101 16 Z"

    def details():
        pores(d, "#d98a1f", 0.5, 65, 64, 38, 40, 34)
        d.fill("M88 14 C92 24 100 30 112 32 V10 Z M42 112 C38 102 32 96 18 92 V118 Z", "#e08a28", 0.4)

    with d.group(transform=scale(1 + 0.11 * s, 1 - 0.12 * s, y=111) + " " + rotate(6 * s, 64, 64)):
        d.skin(body, ("#fff59a", "#ffd63a", "#e0902c"), 64, 64, 44, details, shade=0.5)
        d.gloss(45, 47, 1.15, 8)


def wheel(d, cx, cy, r, count, colours, glint=None, turn=0):
    """Gli spicchi di un agrume tagliato; `glint` dà la luce di ogni spicchio."""
    light, main, deep = colours
    half = math.pi / count
    for one in range(count):
        angle = math.tau * one / count + math.radians(turn)
        ends = [(cx + r * math.cos(angle + side * half * 0.82), cy + r * math.sin(angle + side * half * 0.82)) for side in (-1, 1)]
        root = (cx + r * 0.17 * math.cos(angle), cy + r * 0.17 * math.sin(angle))
        top = (cx + r * 1.14 * math.cos(angle), cy + r * 1.14 * math.sin(angle))
        wedge = path("M", *root, "L", *ends[0], "Q", *top, *ends[1], "Z")
        d.add(f'<path d="{wedge}" fill="{main}" stroke="{main}" stroke-width="3" stroke-linejoin="round"/>')
        with d.group(inside=wedge):
            d.fill(wedge, d.radial(cx, cy, r, (0, light), (0.55, main), (1, deep)))
            for far, side in ((0.45, 0), (0.64, -0.4), (0.66, 0.38), (0.84, -0.05), (0.88, 0.6), (0.88, -0.65)):
                a = angle + side * half * 0.75
                d.oval(cx + r * far * math.cos(a), cy + r * far * math.sin(a), r * 0.12, r * 0.05, light, turn=math.degrees(a), opacity=0.75)
            if glint:
                see = glint(one)
                if see > 0.02:
                    d.fill(wedge, "#ffffff", 0.75 * see)


def lime(d, i):
    tilt = 2.5 * wave(i)
    skin = ("#b8ec5a", "#58b83a", "#1f7038")
    with d.group(transform=rotate(tilt, 64, 111)):
        d.skin("M60 20 C84 18 104 40 104 66 C104 92 84 111 58 111 C31 111 12 92 12 66 C12 41 34 21 60 20 Z", skin, 48, 64, 46, lambda: pores(d, "#1f7038", 0.45, 46, 64, 32, 42, 30))
        d.gloss(27, 50, 0.95)
        cx, cy, r = 71, 69, 43
        d.oval(cx, cy, r, r, d.radial(cx - 12, cy - 14, r * 1.7, (0, "#7ccb4a"), (0.6, "#46a53a"), (1, "#1f7038")), stroke=EDGE)
        d.oval(cx, cy, r - 4.6, r - 4.6, d.radial(cx, cy, r, (0, "#fdfff0"), (0.7, "#f2fbd0"), (1, "#cdeb90")))
        # Un lampo passa di spicchio in spicchio, da sinistra a destra.
        place = (i / 8) * 12 - 1.5

        def glint(one):
            order = (one + 4) % 8
            return max(0, 1 - abs(order - place) / 1.3)

        wheel(d, cx, cy, r - 9, 8, ("#d6f58a", "#8ed648", "#4fae38"), glint, 22.5)
        d.oval(cx, cy, 3.6, 3.6, "#fdfff0")


def kiwi(d, i):
    b = breath(i)
    with d.group(transform=f"translate(0 {-4 * b:.2f}) {rotate(4 * wave(i), 64, 66)}"):

        def fuzz():
            for one in range(60):
                angle, far = one * 2.39996, math.sqrt((one + 0.5) / 60)
                x, y = 70 + 42 * far * math.cos(angle), 72 + 44 * far * math.sin(angle)
                d.line(path("M", x, y, "l", 2.6, 2.2), "#d9a06a", 1.1, 0.55)

        d.skin(ring(64, 66, 47, 49), ("#d09060", "#9c5f3e", "#54303a"), 70, 74, 46, fuzz, shade=0.55)
        with d.group(transform=rotate(28, 55, 56)):
            cx, cy, rx, ry = 55, 57, 34, 41
            d.oval(cx, cy, rx, ry, "#6b8f34", stroke=4)
            d.oval(cx, cy, rx - 2.6, ry - 2.6, d.radial(cx, cy, ry, (0, "#f4fbc0"), (0.3, "#c8ec66"), (0.62, "#7fce3e"), (0.9, "#a8e054"), (1, "#c8f07a")))
            for one in range(36):
                angle = math.tau * one / 36
                long = 0.92 if one % 2 else 0.8
                d.line(path("M", cx + rx * 0.36 * math.cos(angle), cy + ry * 0.36 * math.sin(angle), "L", cx + rx * long * math.cos(angle), cy + ry * long * math.sin(angle)), "#eaffb0", 1.4, 0.5)
            for one in range(18):
                angle = math.tau * (one + 0.5) / 18
                far = 0.5 if one % 2 else 0.57
                x, y = cx + rx * far * math.cos(angle), cy + ry * far * math.sin(angle)
                d.oval(x, y, 3, 1.7, "#231c30", turn=math.degrees(math.atan2(y - cy, x - cx)))
                d.oval(x - 0.6, y - 0.6, 0.8, 0.5, "#ffffff", opacity=0.7)
            core = 1 + 0.16 * b
            d.oval(cx, cy, 9 * core, 14 * core, d.radial(cx, cy, 14, (0, "#fffef2"), (0.7, "#fbf8d2"), (1, "#dff09a")))
            d.line(path("M", cx - rx * 0.74, cy - ry * 0.2, "Q", cx - rx * 0.66, cy - ry * 0.66, cx - rx * 0.16, cy - ry * 0.8), "#ffffff", 3.4, 0.35 + 0.45 * b)


def banana(d, i):
    s = wave(i, -0.06)
    skin = ("#fff39a", "#ffd53a", "#d98a30")
    back = "M91 26 C84 46 70 60 48 61 C34 62 22 59 12 62 C6 66 8 78 14 84 C34 92 66 88 84 68 C96 54 102 40 102 26 Z"
    front = "M102 26 C116 38 124 60 114 82 C104 104 78 117 48 114 C36 113 26 109 21 102 C17 95 19 88 26 87 C50 92 74 80 86 60 C92 50 95 38 93 27 Z"
    with d.group(transform=scale(1 + 0.03 * s, 1 - 0.06 * s, y=114) + " " + rotate(4 * s, 80, 110)):

        def far():
            d.line("M96 32 C88 58 64 76 24 77", "#e8a83a", 6, 0.5)
            d.line("M88 40 C78 56 60 66 36 66", "#fffbd0", 3.4, 0.8)

        def near():
            d.fill("M106 28 C116 60 98 98 24 104 L30 124 H126 V30 Z", "#d9812e", 0.35)
            d.line("M103 34 C106 62 88 96 36 102", "#e0952e", 2.6, 0.7)
            d.line("M97 40 C94 68 72 92 38 95", "#fffbd0", 4, 0.85)
            d.line("M72 104 q5 -1 8 -3 M88 92 l3 -3 M60 108 l4 -.6 M103 76 l1.4 -3", "#8a4a34", 2, 0.7)

        d.skin(back, skin, 55, 62, 40, far)
        d.fill("M12 61 C6 66 8 79 14 85 L19 84 C15 77 15 68 19 61 Z", "#7d4a44")
        d.edge(back)
        d.skin(front, skin, 74, 78, 46, near)
        d.fill("M26 87 C18 88 16 95 20 102 L23 105 C24 98 25 93 31 88 Z", "#7d4a44")
        d.edge(front)
        stalk = "M89 30 C91 24 90 18 87 14 C90 9 100 8 104 11 C103 18 104 24 107 31 C101 35 94 35 89 30 Z"
        d.skin(stalk, ("#c8a04a", "#9a6a3c", "#54303a"), 97, 22, 14, lambda: d.line("M95 13 Q97 22 97 32", "#54303a", 1.8, 0.6))
        d.oval(95.6, 11.6, 6, 2.2, "#54303a")


def pineapple(d, i):
    b = breath(i)
    wide, low = 1 + 0.32 * b, 1 - 0.17 * b
    body = "M62 47 C82 47 97 56 99 76 C101 98 96 115 86 121 C76 125 48 125 38 121 C28 115 23 98 25 76 C27 56 42 47 62 47 Z"
    top = 123 - (123 - 50) * low
    # Il ciuffo, dietro: le foglie di fuori si aprono quando l'ananas si schiaccia.
    with d.group(transform=f"translate(0 {top - 50:.2f})"):
        for angle, length, width in ((-158, 38, 13), (-22, 38, 13), (-138, 42, 14), (-42, 42, 14), (-117, 45, 15), (-63, 45, 15), (-90, 48, 16)):
            lean = angle + (angle + 90) * 0.16 * b
            d.leaf(62, 53, length * (1 - 0.1 * b), width, lean, GREEN if angle % 4 else LEAF, bend=0.07 if angle < -90 else -0.07, veins=0, edge=3.8, base=0.6)
    with d.group(transform=scale(wide, low, 62, 123)):

        def eyes():
            for row in range(-1, 11):
                for column in range(-1, 7):
                    u = (column + (row % 2) * 0.5 - 2.75) / 3.1
                    if abs(u) > 1.3:
                        continue
                    squeeze = max(0.35, math.cos(min(1.4, abs(u) * 1.1)))
                    x, y = 62 + 38 * math.sin(max(-1.4, min(1.4, u * 1.15))), 45 + row * 8.6
                    w, h = 7.4 * squeeze + 1, 8.4
                    cell = path("M", x, y - h, "Q", x + w * 0.7, y - h * 0.4, x + w, y, "Q", x + w * 0.7, y + h * 0.4, x, y + h, "Q", x - w * 0.7, y + h * 0.4, x - w, y, "Q", x - w * 0.7, y - h * 0.4, x, y - h, "Z")
                    dark = (u + 1) / 2 + row * 0.05
                    main = "#ffd23f" if dark < 0.62 else "#f9ac34" if dark < 0.95 else "#ea8430"
                    d.fill(cell, d.linear(x - w, y - h, x + w, y + h, (0, "#fff2a0"), (0.4, main), (1, "#cf6a2c")))
                    d.line(cell, "#96503a", 1.9, 0.9)
                    d.line(path("M", x - 1.4 * squeeze, y + 1.4, "q", 1.4 * squeeze, -3.4, 2.8 * squeeze, 0), "#7d3a34", 1.7, 0.8)

        d.skin(body, ("#ffe98a", "#f9b838", "#b8522c"), 62, 86, 42, eyes, shade=0.6, rim=0.7)
    # Le foglioline corte coprono l'attacco.
    with d.group(transform=f"translate(0 {top - 50:.2f})"):
        for angle, length in ((-164, 21), (-16, 21), (-128, 20), (-52, 20), (-90, 23)):
            d.leaf(62, 56, length * (1 + 0.15 * b), 12, angle, LEAF, veins=0, edge=3.4, base=0.7)


def watermelon(d, i):
    outer = "M97 13 C122 38 123 78 97 100 C73 120 34 118 12 94 C11 92 12 91 14 90 L93 13 C94 12 96 12 97 13 Z"
    turn = rotate(3.5 * wave(i), 64, 112)
    with d.group(transform=turn):
        d.fill(outer, d.linear(60, 60, 104, 108, (0, "#58bd3a"), (0.75, "#3a9a40"), (1, "#1f6440")))
        with d.group(inside=outer):
            for one in range(9):
                angle = math.radians(-38 + one * 22)
                x, y = 54 + 62 * math.cos(angle), 53 + 62 * math.sin(angle)
                d.line(path("M", x + 6 * math.cos(angle), y + 6 * math.sin(angle), "L", x - 10 * math.cos(angle), y - 10 * math.sin(angle)), "#1c5a38", 6, 0.6)
            for size, colour in ((0.89, "#c4ec7a"), (0.845, "#fffbe2")):
                d.fill(outer, colour, transform=scale(size, size, 53, 53))
            flesh = scale(0.775, 0.775, 53, 53)
            d.fill(outer, d.radial(46, 46, 74, (0, "#ff8078"), (0.45, "#ee3f4e"), (1, "#cf2440")), transform=flesh)
            with d.group(transform=flesh), d.group(inside=outer):
                d.line("M97 13 C122 38 123 78 97 100 C73 120 34 118 12 94", "#ff9a94", 9, 0.55)
                for x, y in ((40, 74), (56, 60), (72, 44), (86, 32), (34, 92), (54, 82), (72, 68), (88, 54), (98, 42), (52, 101), (72, 92), (90, 78), (101, 62)):
                    angle = math.degrees(math.atan2(y - 40, x - 40)) + 90
                    d.oval(x, y, 2.6, 4, "#2b1c30", turn=angle)
                    d.oval(x - 0.8, y - 1.2, 0.8, 1.1, "#ffffff", turn=angle, opacity=0.8)
                # Il lampo: due strisce oblique che attraversano la polpa e ne escono.
                go = -70 + 34 * i
                if 0 < i < 7:
                    with d.group(transform=f"translate({go - 24} {(go - 24) * -0.1:.2f})", opacity=0.55):
                        d.fill("M20 0 L38 0 L84 130 L66 130 Z M46 0 L52 0 L98 130 L92 130 Z", "#ffe6ea")
        d.line("M18 91 L93 17.5", "#ffc4c0", 3, 0.75)
        d.edge(outer)


FOODS = {
    "orange": orange, "mandarin": mandarin, "lemon": lemon, "lime": lime, "kiwi": kiwi, "banana": banana,
    "pineapple": pineapple, "watermelon": watermelon,
}
