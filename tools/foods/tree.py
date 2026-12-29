"""La frutta degli alberi: mele, pera, albicocca, prugna, ciliegie, fico e melagrana."""

import math

from .kit import BARK, GREEN, LEAF, breath, path, rotate, scale, wave

RED = ("#ff6a5a", "#dc2c3e", "#8c1a38")


def dimple(d, x, y, rx, ry, colour):
    """La conca da cui esce il picciolo."""
    d.oval(x, y, rx, ry, d.radial(x, y, rx, (0, colour, 0.85), (0.5, colour, 0.45), (1, colour, 0)))


def red_apple(d, i):
    body = "M64 45 C73 34 94 33 104 45 C117 60 112 90 99 107 C90 119 76 121 64 116 C52 121 38 119 29 107 C16 90 11 60 24 45 C34 33 55 34 64 45 Z"

    def details():
        # Le fiammate gialle che scendono dalla conca, corte e di lunghezze diverse.
        for x, y, dx, dy in ((41, 53, -5, 13), (49, 56, -3, 18), (57, 57, -1, 12), (71, 57, 1, 15), (79, 56, 3, 21), (87, 53, 5, 14), (95, 52, 5, 18)):
            d.line(path("M", x, y, "q", dx * 0.7, dy * 0.4, dx, dy), "#ffb060", 2.2, 0.42)
        d.oval(88, 96, 26, 28, d.radial(88, 96, 28, (0, "#ff8a4a", 0.28), (1, "#ff8a4a", 0)))
        d.dots("#ffd9a0", 0.6, (42, 92, 1.2), (52, 101, 1), (76, 96, 1.3), (88, 84, 1.1), (70, 78, 1), (58, 86, 1.1), (84, 104, 1), (34, 78, 1))
        dimple(d, 64, 44, 26, 11, "#5e1230")

    d.skin(body, RED, 64, 78, 46, details)
    d.tube("M64 47 Q64 33 56 22", 5.4, BARK)
    d.leaf(65, 34, 42, 24, -28 + 9 * wave(i), LEAF, bend=-0.1)
    # Il riflesso gira intorno alla mela.
    x = 33 + 9 * breath(i)
    d.gloss(x, 60 - 2 * breath(i), 1.05, 6 * breath(i))


def green_apple(d, i):
    b = breath(i)
    body = "M64 39 C74 28 96 29 105 44 C115 62 109 93 95 108 C86 119 75 120 64 115 C53 120 42 119 33 108 C19 93 13 62 23 44 C32 29 54 28 64 39 Z"

    def details():
        d.oval(90, 92, 30, 32, d.radial(90, 92, 30, (0, "#ffd65a", 0.32), (1, "#ffd65a", 0)))
        d.dots("#eaffb0", 0.75, (44, 88, 1.3), (54, 99, 1.1), (76, 92, 1.4), (88, 78, 1.1), (69, 73, 1), (57, 80, 1.1), (83, 103, 1.1), (35, 74, 1), (94, 64, 1.1))
        dimple(d, 64, 38, 26, 11, "#1c5c34")

    with d.group(transform=scale(1 + 0.12 * b, 1 - 0.09 * b)):
        d.skin(body, ("#b4ec5c", "#58bd3a", "#1f7a3c"), 64, 74, 47, details)
        d.tube("M65 42 Q64 28 55 16", 5.4, BARK)
        d.leaf(66, 30, 42, 22, -27 + 10 * wave(i, -0.1), GREEN, bend=-0.1)
        d.gloss(33, 58, 1.1)


def pear(d, i):
    s = wave(i)
    body = "M64 33 C77 33 84 43 85 55 C86 68 103 76 103 95 C103 114 86 122 64 122 C42 122 25 114 25 95 C25 76 42 68 43 55 C44 43 51 33 64 33 Z"

    def details():
        d.oval(88, 98, 26, 30, d.radial(88, 98, 28, (0, "#ff9a4a", 0.4), (1, "#ff9a4a", 0)))
        d.dots("#5f9a34", 0.55, (48, 100, 1.2), (58, 110, 1), (70, 98, 1.3), (82, 108, 1.1), (62, 84, 1), (76, 82, 1.1), (54, 72, 0.9), (90, 92, 1.1), (68, 62, 0.9), (38, 106, 1), (62, 50, 0.9))
        dimple(d, 64, 34, 16, 7, "#4e8a30")

    with d.group(transform=scale(1 + 0.13 * s, 1 - 0.07 * s, y=122)):
        d.skin(body, ("#f2f79a", "#c0e25a", "#69aa38"), 60, 88, 42, details, shade=0.45)
        d.gloss(42, 88, 1.05)
        d.oval(53, 50, 2.6, 6, "#ffffff", turn=14, opacity=0.9)
    top = 122 - (122 - 36) * (1 - 0.07 * s)
    with d.group(transform=f"translate(0 {top - 36:.2f})"):
        d.tube("M64 37 Q63 22 54 11", 5.8, BARK)
        d.leaf(66, 27, 34, 18, -24 + 16 * wave(i, -0.12), GREEN, bend=-0.12)


def apricot(d, i):
    sway = 2 * wave(i)
    body = "M66 35 C90 26 111 46 111 75 C111 102 91 119 64 119 C37 119 17 101 17 75 C17 47 40 28 66 35 Z"

    def details():
        # La guancia rossa in basso, il lobo più scuro oltre il solco.
        d.oval(42, 112, 44, 26, d.radial(42, 114, 40, (0, "#e0303c", 0.75), (0.5, "#ee5a3a", 0.45), (1, "#f07a3a", 0)))
        d.fill("M68 36 C86 46 92 78 80 119 H122 V28 Z", "#f07028", 0.42)
        d.line("M70 37 C86 52 90 82 79 113", "#8f2438", 3.6, 0.95)
        d.line("M74.6 38 C91 53 94.6 83 84 113", "#ffd9a0", 2.2, 0.55)
        d.dots("#c8532e", 0.4, (36, 72, 1), (48, 82, 1.1), (58, 66, 0.9), (44, 58, 0.9), (62, 92, 1), (98, 72, 1), (102, 86, 1), (30, 86, 1))
        dimple(d, 67, 37, 20, 8, "#8f2438")

    with d.group(transform=rotate(sway, 64, 119)):
        d.skin(body, ("#ffd9a0", "#f7a656", "#cf5a34"), 62, 76, 47, details)
        d.oval(38, 55, 8, 11, d.radial(38, 55, 11, (0, "#fffbe8", 0.95), (0.5, "#fffbe8", 0.5), (1, "#fffbe8", 0)), turn=35)
        d.tube("M67 38 Q67 24 75 12", 5.6, BARK)
        d.leaf(66, 29, 50, 24, 184 + 7 * wave(i, -0.1), LEAF, bend=0.12)


def plum(d, i):
    b = breath(i)
    body = "M62 34 C84 28 103 48 103 74 C103 99 86 116 63 116 C41 116 25 99 25 75 C25 50 41 30 62 34 Z"
    fold = 49 - 9 * b

    def details():
        d.fill(path("M", 61, 34, "C", fold - 2, 50, fold - 6, 88, 57, 117, "H", 10, "V", 30, "Z"), "#c07cf0", 0.28)
        d.line(path("M", 61, 35, "C", fold - 2, 50, fold - 6, 88, 57, 114), "#2f1650", 3.6, 0.9)
        d.line(path("M", 65, 36, "C", fold + 3, 51, fold - 1, 87, 61, 113), "#d9a2ff", 2, 0.55)
        # La pruina, che fa la buccia opaca a chiazze.
        d.oval(82, 90, 17, 21, d.radial(82, 90, 20, (0, "#8fa8ff", 0.4), (1, "#8fa8ff", 0)), turn=20)
        dimple(d, 62, 36, 18, 8, "#2a1248")

    with d.group(transform=scale(1 - 0.12 * b, 1 + 0.01 * b, y=116)):
        d.skin(body, ("#c07cf0", "#8a3cc4", "#43206e"), 62, 74, 42, details, shade=0.55)
        d.gloss(68, 57, 0.95)
    d.tube("M62 37 Q63 25 58 14", 5.4, BARK)
    d.leaf(64, 28, 46, 23, 14 - 18 * b, GREEN, bend=-0.12)


def cherry(d, i):
    joint = (73, 13)
    left, right = 4.5 * wave(i), 4.5 * wave(i, -0.09)
    red = ("#ff7a72", "#d8263c", "#7d1434")
    for angle, stalk, (x, y), r, deep in (
        (right, "M73 13 C76 34 82 54 91 73", (94, 90), 23, ("#f4626a", "#bf2038", "#661030")),
        (left, "M72 13 C70 36 58 56 45 77", (41, 94), 25.5, red),
    ):
        with d.group(transform=rotate(angle, *joint)):
            d.tube(stalk, 4.2, GREEN)
            body = path("M", x + 1, y - r * 0.82, "C", x + r * 0.6, y - r * 1.2, x + r * 1.08, y - r * 0.6, x + r, y + r * 0.1, "C", x + r * 0.92, y + r * 0.75, x + r * 0.45, y + r, x, y + r, "C", x - r * 0.5, y + r, x - r * 0.95, y + r * 0.7, x - r, y + r * 0.08, "C", x - r * 1.06, y - r * 0.6, x - r * 0.55, y - r * 1.2, x + 1, y - r * 0.82, "Z")
            d.skin(body, deep, x, y, r, lambda x=x, y=y, r=r: dimple(d, x + 1, y - r * 0.78, r * 0.6, r * 0.3, "#4a0c26"), shade=0.55)
            d.tube(path("M", x + 1.4, y - r * 0.76, "L", x + 2 + (3 if x < 60 else -1), y - r * 0.98), 4.2, GREEN, edge=0)
            d.gloss(x - r * 0.38, y - r * 0.18, r / 30)
            d.line(path("M", x + r * 0.62, y + r * 0.28, "A", r * 0.7, r * 0.7, "0 0 1", x + r * 0.1, y + r * 0.7), "#ff9a9a", 2, 0.5)
    d.leaf(74, 14, 60, 27, 153 + 5 * wave(i, 0.2), LEAF, bend=0.13, veins=4)
    d.line("M70 11 L77 11", "#1f6440", 6.4)
    d.line("M70 10 L76 10", "#7ccb4a", 2.4)


def fig(d, i):
    b = breath(i)
    whole = "M58 10 C66 7 72 12 71 22 C71 36 86 46 91 66 C97 96 80 119 50 119 C25 119 11 102 12 80 C13 60 28 52 42 40 C52 31 56 22 55 14 Z"

    def stripes():
        for x, bow in ((22, -5), (32, -4), (43, -2), (55, 1)):
            d.line(path("M", 60, 22, "C", 56, 44, x + bow, 60, x + 4, 116), "#c86ab8", 2, 0.4)
        d.oval(38, 62, 12, 18, d.radial(38, 62, 18, (0, "#f7a0d0", 0.55), (1, "#f7a0d0", 0)), turn=30)

    with d.group(transform=scale(1 + 0.02 * b, 1 - 0.05 * b)):
        d.skin(whole, ("#a558c8", "#6a3480", "#2e1a40"), 50, 80, 44, stripes, shade=0.6)
        d.gloss(30, 70, 0.8, opacity=0.75)
    half = "M84 34 C91 33 90 41 94 46 C107 54 115 68 114 86 C113 106 98 118 80 118 C60 118 47 105 47 86 C47 68 59 56 73 47 C79 43 77 35 84 34 Z"
    flesh = "M82 53 C88 53 91 56 95 60 C103 67 107 76 106 87 C105 102 94 110 80 110 C65 110 55 101 55 87 C55 74 64 65 74 58 C77 55 78 53 82 53 Z"
    with d.group(transform=f"translate(0 {-7 * b:.2f}) {rotate(3 * b, 80, 86)}"):
        d.skin(half, ("#fffdf2", "#fbeccb", "#d9b08a"), 80, 82, 36, shade=0.35)
        d.fill(flesh, d.radial(80, 86, 30, (0, "#ffb0b8"), (0.3, "#f0607a"), (0.72, "#cf2440"), (1, "#a81a3c")))
        with d.group(inside=flesh):
            for one in range(26):
                angle = math.tau * one / 26
                d.line(path("M", 80 + 9 * math.cos(angle), 86 + 9 * math.sin(angle), "L", 80 + 30 * math.cos(angle), 86 + 32 * math.sin(angle)), "#ff9aac", 1.3, 0.5)
            for one in range(44):
                angle, far = one * 2.4, 4.4 * math.sqrt(one + 0.6)
                x, y = 80 + far * math.cos(angle) * 0.86, 86 + far * math.sin(angle) * 0.95
                d.oval(x, y, 1.9, 1.35, "#ffe2a0", turn=math.degrees(angle))
                d.oval(x + 0.5, y + 0.4, 0.8, 0.6, "#d98a4a", turn=math.degrees(angle))
        d.line(flesh, "#a81a3c", 1.6, 0.6)


def pomegranate(d, i):
    body = "M64 36 C94 32 115 52 115 80 C115 106 94 122 64 122 C34 122 12 106 12 80 C12 52 36 32 64 36 Z"
    face = "M58 41 C82 36 100 54 100 79 C100 102 82 115 58 115 C36 115 19 101 19 79 C19 55 36 38 58 41 Z"
    crown = "M52 39 C54 33 53 28 49 20 L57 22 L60 13 L66 21 L73 13 L75 22 L83 20 C79 28 78 33 80 39 C72 43 60 43 52 39 Z"
    d.skin(body, ("#ff7a62", "#d42c40", "#7d1836"), 64, 80, 50, shade=0.6)
    d.skin(crown, ("#ff7a62", "#d42c40", "#7d1836"), 66, 28, 18, lambda: d.line("M60 40 L61 24 M70 40 L72 25", "#7d1836", 2, 0.6), shade=0.5)
    d.fill(face, d.radial(52, 66, 60, (0, "#fffdf0"), (0.6, "#fdf0d0"), (1, "#e8c49a")))
    chambers = (
        "M50 50 C40 47 25 58 25 76 C26 84 36 84 44 80 C52 76 56 66 56 58 C56 54 54 51 50 50 Z",
        "M72 50 C84 50 94 62 94 77 C93 84 84 84 76 80 C68 76 64 68 64 60 C64 54 67 50 72 50 Z",
        "M59 83 C66 83 72 88 80 89 C88 90 90 92 86 98 C80 106 70 110 58 110 C46 110 37 106 32 98 C29 92 33 90 41 89 C48 88 52 83 59 83 Z",
    )
    for order, one in enumerate(chambers):
        d.fill(one, "#7d1434")
        with d.group(inside=one):
            for row in range(9):
                for column in range(10):
                    x = 23 + column * 8.2 + (row % 2) * 4.1
                    y = 48 + row * 7.6
                    inside = ((x - (42, 78, 58)[order]) / (17, 17, 28)[order]) ** 2 + ((y - (66, 66, 98)[order]) / (18, 18, 14)[order]) ** 2
                    if inside < 1.15:
                        lit = (row * 3 + column * 5) % 4 == 0
                        d.oval(x, y, 4.5, 4.2, d.radial(x - 1.4, y - 1.6, 6.6, (0, "#ff9a9a" if lit else "#f7626c"), (0.45, "#e0304a"), (1, "#96163c")), turn=(row * 37 + column * 53) % 60 - 30)
                        d.oval(x - 1.4, y - 1.6, 1.2, 0.9, "#fff0f0", opacity=0.9)
        d.line(one, "#a8324a", 1.4, 0.7)
    spots = ((38, 62, 0.0), (82, 68, 0.3), (48, 100, 0.55), (74, 97, 0.12), (33, 77, 0.75), (76, 57, 0.62))
    # I chicchi brillano uno dopo l'altro.
    for x, y, offset in spots:
        d.spark(x, y, 9.5 * max(0, wave(i, offset)) ** 1.3)
    d.line(face, "#a04a3e", 2.4, 0.75)
    d.oval(107, 72, 2.4, 9, "#ffc0b0", opacity=0.55, turn=-6)


FOODS = {
    "red_apple": red_apple, "green_apple": green_apple, "pear": pear, "apricot": apricot, "plum": plum,
    "cherry": cherry, "fig": fig, "pomegranate": pomegranate,
}
