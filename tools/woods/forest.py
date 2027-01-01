"""Il bosco: montagne azzurre, la collina con il mulino, gli alberi tondi, il prato, le querce."""

import math
import random

from beach.kit import WIDTH, Profile, Sheet, blade, blob, cubic, oval, points, shape, spline, stroke

from rig import around, glimmers, roams, flaps, sways

from . import things
from .things import CLEARING, POND, put, ridge, row, symbol

BOTTOM = 576
BACK_TOP, FRONT_TOP = 224, 288
BACK = Profile(319, (2, 11, 0.3), (5, 6, 2.0), (11, 2, 0.7))
FRONT = Profile(362, (3, 9, 1.4), (7, 4, 0.5))
# Dove poggiano le querce: gli stessi numeri di `FOREST_GROVE` in trees.rs.
OAKS = [(260, 1.0), (700, 0.85), (1165, 0.92), (1770, 0.95)]
GRASS = ("#5f9f55", "#7cb65a", "#a2cd66")
# Le chiome, dall'ombra alla luce.
FAR_LEAVES = ("#4f8d72", "#5f9f79", "#74b081", "#8cc08c")
MID_LEAVES = ("#3f7f5f", "#559760", "#74b063", "#9acb70")
OAK_LEAVES = ("#3c7a58", "#52945a", "#74b15c", "#a0cf6a")


def leafy(x, y, r, tones, seed, marks=6):
    """Una nuvola di foglie: bordo a festoni, ombra sotto, luce in alto a sinistra."""
    dice = random.Random(seed)
    shade, body, light, shine = tones

    def scallops(cx, cy, reach, count, bump, turn):
        ring = []
        for index in range(count):
            angle = 2 * math.pi * (index + turn) / count
            wobble = dice.uniform(0.93, 1.05)
            ring.append((cx + reach * wobble * math.cos(angle), cy + reach * wobble * 0.9 * math.sin(angle)))
        arcs = "".join(
            f"A{bump * reach:.1f} {bump * reach:.1f} 0 0 1 {points([p])}" for p in [*ring[1:], ring[0]]
        )
        return f"M{points(ring[:1])}{arcs}Z"

    count = max(7, min(13, round(5 + r / 6)))
    bump = 1.25 * math.pi / count
    parts = [
        shape(scallops(x, y, r * 0.95, count, bump, dice.random()), shade),
        shape(scallops(x - r * 0.05, y - r * 0.09, r * 0.85, count, bump, dice.random()), body),
        shape(scallops(x - r * 0.12, y - r * 0.27, r * 0.6, max(7, count - 2), bump * 1.2, dice.random()), light),
        shape(scallops(x - r * 0.26, y - r * 0.48, r * 0.27, 7, 0.56, dice.random()), shine, ' fill-opacity="0.6"'),
    ]
    # Foglioline: archetti chiari in alto, scuri in basso.
    for index in range(marks):
        angle = dice.uniform(0, 2 * math.pi)
        reach = r * dice.uniform(0.25, 0.78)
        px, py = x + reach * math.cos(angle), y + reach * 0.88 * math.sin(angle)
        size = max(1.6, r * 0.11)
        tone = shine if py < y - r * 0.1 else (light if index % 2 else shade)
        parts.append(stroke(f"M{points([(px - size, py)])}q{points([(size, -size * 1.1), (size * 2, 0)])}", tone,
                            max(0.9, r * 0.045), 0.75))
    return "".join(parts)


def sapling(tones, seed):
    """Un alberello tondo, alto 100, con la base in (0, 0)."""
    dice = random.Random(seed)
    trunk = shape("M-5 0Q-3 -20 -3.4 -48L3.4 -48Q3 -20 5.5 0Z", "#94694f") + stroke("M-1.6 -3V-34", "#bf8f68", 1.6, 0.7)
    puffs = [(-17, -52, 17), (18, -51, 17), (0, -48, 19), (-12, -71, 17), (13, -70, 17), (0, -60, 20), (0, -83, 15)]
    return trunk + "".join(
        leafy(x + dice.uniform(-2, 2), y + dice.uniform(-2, 2), r, tones, seed * 31 + index, 4)
        for index, (x, y, r) in enumerate(puffs)
    )


def mountains(note):
    sheet = Sheet((0, 0, WIDTH, 240), note)
    pale = sheet.linear(70, 210, (0, "#a9cfd0"), (1, "#d5e8df"))
    blue = sheet.linear(56, 220, (0, "#84b3ba"), (0.55, "#9cc4c2"), (1, "#c3dcd1"))
    sheet.add(shape(ridge([
        (0, 150), (120, 128), (250, 112), (390, 138), (520, 158), (680, 138), (800, 110), (930, 96), (1080, 124),
        (1230, 146), (1380, 126), (1520, 104), (1650, 122), (1800, 146), (1930, 156), (2048, 150)], 240), pale))
    sheet.add(shape(ridge([
        (0, 182), (140, 172), (300, 150), (420, 122), (520, 92), (610, 72), (690, 80), (790, 112), (900, 136),
        (1040, 160), (1200, 176), (1360, 170), (1500, 146), (1620, 116), (1720, 100), (1800, 108), (1900, 142),
        (1980, 168), (2048, 182)], 240), blue))
    # Le pieghe dei fianchi: la luce a sinistra delle cime, l'ombra a destra.
    for ring, tone, dark in [
        ([(430, 128), (520, 98), (604, 78), (590, 104), (540, 118), (520, 142), (440, 156)], "#b4d5cd", 0.6),
        ([(640, 80), (692, 88), (790, 122), (870, 146), (780, 150), (720, 124), (680, 116)], "#6f9fab", 0.45),
        ([(1540, 146), (1630, 120), (1712, 106), (1690, 130), (1640, 142), (1600, 164)], "#b4d5cd", 0.55),
        ([(1740, 108), (1800, 118), (1890, 156), (1810, 156), (1770, 134)], "#6f9fab", 0.4),
        ([(260, 164), (330, 150), (400, 136), (380, 160), (310, 178)], "#b4d5cd", 0.45),
        ([(850, 122), (926, 102), (960, 108), (930, 122), (880, 134)], "#c6e0da", 0.6),
    ]:
        sheet.add(shape(blob(ring), tone, f' fill-opacity="{dark}"'))
    haze = Profile(196, (3, 5, 0.4), (7, 3, 2.0))
    sheet.add(shape(haze.area(240), sheet.linear(180, 232, (0, "#dcebe2", 0), (1, "#e3f0e4", 0.9))))
    return sheet


# La collina del mulino, sul piano alto 448: la cima e dove poggia la torre.
MILL = (1310, 84)


def hills(note):
    sheet = Sheet((0, 0, WIDTH, 448), note)
    hill = sheet.linear(80, 200, (0, "#93c295"), (0.5, "#84b68a"), (1, "#74a981"))
    line = [(0, 116), (140, 110), (300, 120), (480, 134), (660, 138), (840, 130), (1000, 116), (1140, 96),
            (1270, 83), (1360, 83), (1470, 98), (1600, 118), (1760, 130), (1910, 126), (2048, 116)]
    wrapped = [(line[-2][0] - WIDTH, line[-2][1]), *line, (line[1][0] + WIDTH, line[1][1])]
    crest = f"M{points(wrapped[:1])}{spline(wrapped)}"
    sheet.add(shape(f"{crest}V448H{wrapped[0][0]}Z", hill), stroke(crest, "#b5d8a6", 2.4, 0.7))
    # I campi sul fianco, strisce morbide.
    for ring, tone in [([(1130, 106), (1250, 90), (1284, 98), (1190, 118), (1100, 124)], "#b3d79d"),
                       ([(1370, 92), (1460, 106), (1550, 126), (1460, 128), (1370, 108)], "#6da27e"),
                       ([(40, 122), (150, 114), (240, 122), (160, 134), (60, 134)], "#aed39b")]:
        sheet.add(shape(blob(ring), tone, ' fill-opacity="0.55"'))
    things.mill(sheet, *MILL)
    # Il bosco lontano: chiome piccole e fitte, a file.
    dice = random.Random(12)
    for index in range(3):
        symbol(sheet, f"puff{index}", leafy(0, 0, 20, FAR_LEAVES, 60 + index, 4))
    top = Profile(144, (2, 7, 1.2), (5, 4, 0.3))
    for depth, step in [(0, 21), (14, 24), (30, 27)]:
        for x in row(dice, 0, WIDTH, step):
            put(sheet, f"puff{dice.randrange(3)}", x, top(x) + depth + dice.uniform(-4, 4), dice.uniform(0.72, 1.05), 22)
    under = Profile(182, (2, 7, 1.2), (5, 4, 0.3))
    sheet.add(shape(under.area(448), sheet.linear(172, 240, (0, "#4f8d72"), (1, "#6fae72"))))
    return sheet


def treeline(note):
    """Gli alberelli con la radura: il laghetto e la casetta."""
    sheet = Sheet((0, 0, WIDTH, 448), note)
    dice = random.Random(31)
    for index in range(4):
        symbol(sheet, f"tree{index}", sapling(MID_LEAVES, 5 + index))
        symbol(sheet, f"far{index}", sapling(FAR_LEAVES, 15 + index))
        symbol(sheet, f"bush{index}", leafy(0, -8, 16, MID_LEAVES, 80 + index, 5) + leafy(14, -5, 11, MID_LEAVES, 90 + index, 3))
    bank = Profile(98, (2, 4, 0.5), (5, 2.5, 1.1))
    lawn = sheet.linear(92, 200, (0, "#9cd284"), (0.35, "#80c474"), (1, "#60ae64"))
    free = lambda x: CLEARING[0] < x % WIDTH < CLEARING[1]
    # Dietro la radura il sottobosco è più scuro, così i tronchi si staccano.
    for x in row(dice, 0, WIDTH, 34):
        if not free(x):
            put(sheet, f"far{dice.randrange(4)}", x, bank(x) + 8, dice.uniform(0.62, 0.8), 38)
    sheet.add(shape(bank.area(448), lawn), stroke(bank.path(1), "#bae49a", 2, 0.7))
    dusk = sheet.radial((0, "#3f7f5f", 0.75), (0.7, "#4b8a5d", 0.5), (1, "#4b8a5d", 0))
    for x in row(dice, 0, WIDTH, 90):
        if not free(x + 60) and not free(x - 60):
            sheet.around(x - 90, x + 90, oval(x, bank(x) + 18, 90, 20, dusk))
    # Il laghetto, con il riflesso degli alberi e la riva chiara.
    x, y = POND
    water = sheet.linear(y - 14, y + 16, (0, "#9fd6d6"), (0.5, "#b8e4e4"), (1, "#8fcbd6"))
    lake = [(x - 116, y + 2), (x - 78, y - 11), (x - 10, y - 14), (x + 66, y - 12), (x + 112, y - 2), (x + 92, y + 11),
            (x + 20, y + 16), (x - 66, y + 13)]
    sheet.add(shape(blob([(px + (px - x) * 0.05, py + (py - y) * 0.22) for px, py in lake]), "#5f9f5f"),
              shape(blob(lake), water),
              shape(blob([(x - 100, y - 1), (x - 60, y - 10), (x + 6, y - 12), (x + 60, y - 10), (x + 40, y - 3),
                          (x - 30, y - 1)]), "#6fae92", ' fill-opacity="0.5"'))
    things.cabin(sheet, False)
    # Gli alberelli davanti, i cespugli ai loro piedi.
    for x in row(dice, 0, WIDTH, 74):
        if free(x) or free(x + 34) or free(x - 34):
            continue
        foot = 132 + dice.uniform(-9, 9)
        put(sheet, f"tree{dice.randrange(4)}", x, foot, dice.uniform(0.86, 1.08), 38, dice.random() < 0.5)
    for x in row(dice, 0, WIDTH, 52):
        if not free(x + 12) and not free(x - 12):
            put(sheet, f"bush{dice.randrange(4)}", x, 146 + dice.uniform(-6, 8), dice.uniform(0.8, 1.15), 28)
    for x in (1232, 1556, 1424):
        put(sheet, f"bush{dice.randrange(4)}", x, 142, 0.8, 28)
    return sheet


def tuft(x, y, size, seed, tones=GRASS, lean=0.0):
    """Un ciuffo d'erba tenera."""
    dice = random.Random(seed)
    fan = [(-0.9, 0.5), (0.9, 0.52), (-0.5, 0.8), (0.5, 0.78), (0.05, 1.0)]
    return "".join(
        blade(x + side * size * 0.14, y, (side * 0.6 + lean + dice.uniform(-0.08, 0.08)) * size,
              -tall * size * dice.uniform(0.88, 1.1), size * 0.17, side * size * 0.08, tones[min(index // 2, 2)])
        for index, (side, tall) in enumerate(fan)
    )


def living_tuft(rig, x, y, size, seed, tones=GRASS, lean=0.0):
    """Lo stesso ciuffo, un filo per pezzo."""
    dice = random.Random(seed)
    fan = [(-0.9, 0.5), (0.9, 0.52), (-0.5, 0.8), (0.5, 0.78), (0.05, 1.0)]
    for index, (side, tall) in enumerate(fan):
        root = (x + side * size * 0.14, y)
        dx = (side * 0.6 + lean + dice.uniform(-0.08, 0.08)) * size
        dy = -tall * size * dice.uniform(0.88, 1.1)
        bend = side * size * 0.08
        # Il filo e la sua nervatura chiara.
        markup = blade(*root, dx, dy, size * 0.17, bend, tones[min(index // 2, 2)]) + stroke(
            f"M{points([(root[0] + dx * 0.12, root[1] + dy * 0.12)])}"
            f"Q{points([(root[0] + dx * 0.5, root[1] + dy * 0.5), (root[0] + dx * 0.8, root[1] + dy * 0.8)])}",
            "#d3eaa0", size * 0.018, 0.35)
        rig.piece(markup, around([root, (root[0] + dx, root[1] + dy)], size * 0.14 + 1), root,
                  sways(0.07 + 0.07 * tall, dice.uniform(0.45, 0.7), dice.random(), 0.14 + 0.18 * tall))


def flower(x, y, r, petal, heart="#f7c04a"):
    stem = stroke(f"M{points([(x, y)])}q{points([(r * 0.3, r * 1.4), (0, r * 2.8)])}", "#5f9f55", r * 0.36)
    petals = "".join(
        oval(x + r * 0.72 * math.cos(a), y + r * 0.66 * math.sin(a), r * 0.52, r * 0.5, petal)
        for a in (math.radians(270 + 72 * index) for index in range(5))
    )
    return stem + petals + oval(x, y, r * 0.4, r * 0.38, heart)


def mushroom(sheet, x, y, r):
    """Il fungo rosso del quadro, tenue: non deve sembrare un frutto da prendere."""
    cap = sheet.radial((0, "#ee9d95"), (0.6, "#dd8380"), (1, "#c56d74"), at=(0.38, 0.25), radius=0.8)
    return (
        oval(x + r * 0.2, y + 1, r * 1.05, r * 0.2, "#4f8f4f", 0.4)
        + shape(f"M{points([(x - r * 0.34, y)])}Q{points([(x - r * 0.2, y - r * 0.5), (x - r * 0.26, y - r)])}H{x + r * 0.26:.1f}"
                f"Q{points([(x + r * 0.2, y - r * 0.5), (x + r * 0.36, y)])}Z", "#f6e8d6")
        + shape(f"M{points([(x - r, y - r * 0.8)])}C{points([(x - r * 0.9, y - r * 2), (x + r * 0.9, y - r * 2), (x + r, y - r * 0.8)])}"
                f"Q{points([(x, y - r * 0.55), (x - r, y - r * 0.8)])}Z", cap)
        + oval(x - r * 0.45, y - r * 1.18, r * 0.17, r * 0.14, "#fff3e6")
        + oval(x + r * 0.12, y - r * 1.42, r * 0.2, r * 0.15, "#fff3e6")
        + oval(x + r * 0.55, y - r * 1.05, r * 0.14, r * 0.12, "#fff3e6")
    )


def blades(sheet, profile, depths, seed, count, light, dark):
    """L'erba del prato: trattini corti, chiari e scuri, più grandi verso il basso."""
    dice = random.Random(seed)
    for index in range(count):
        x, deep = dice.uniform(0, WIDTH), dice.uniform(*depths)
        y = profile(x) + deep
        size = 4 + deep * 0.028
        d = "".join(f"M{points([(x + dx * size, y)])}q{points([(dx * 0.2 * size, -size * 0.6), (dx * size * 0.7, -size * tall)])}"
                    for dx, tall in ((-0.7, 0.9), (0.05, 1.25), (0.7, 0.95)))
        sheet.around(x - 2 * size, x + 2 * size, stroke(d, light if index % 2 else dark, 1.5, 0.6))


def meadow_back(note):
    sheet = Sheet((0, BACK_TOP, WIDTH, BOTTOM - BACK_TOP), note)
    sheet.add(shape(BACK.area(BOTTOM), sheet.linear(300, 440, (0, "#a4d878"), (0.4, "#86c96c"), (1, "#68b45f"))),
              stroke(BACK.path(1), "#c8ec9c", 2.4, 0.8))
    for base, tone, phase in [(344, "#94ce70", 1.1), (372, "#74bd66", 3.0)]:
        step = Profile(base, (2, 8, phase), (3, 6, phase * 2), (7, 2, phase))
        sheet.add(shape(step.area(BOTTOM), sheet.linear(base - 10, base + 50, (0, tone, 0.85), (1, tone, 0.2))))
    blades(sheet, BACK, (6, 70), 3, 230, "#c0e796", "#6fae57")
    for x, size in OAKS:
        y = BACK(x) + 6
        shade = sheet.radial((0, "#4a8c55", 0.75), (0.6, "#559657", 0.5), (1, "#5f9f55", 0))
        sheet.add(oval(x + 8, y + 5, 150 * size, 17 * size, shade))
    for x, r in [(330, 8), (820, 10), (842, 6), (1450, 9), (1890, 10), (1908, 6)]:
        sheet.add(mushroom(sheet, x, BACK(x) + 12 + r, r))
    dice = random.Random(8)
    for index in range(34):
        x = dice.uniform(10, WIDTH - 10)
        sheet.add(flower(x, BACK(x) + dice.uniform(9, 34), dice.uniform(2.4, 3.4), ("#ffffff", "#fff0c2", "#f6bccb")[index % 3]))
    return sheet


# I ciuffi dei due prati e del primo piano: dove stanno e quanto sono grandi (e quanto pendono).
BACK_TUFTS = [(90, 17), (430, 20), (560, 16), (900, 19), (1060, 16), (1430, 20), (1540, 16), (1880, 19)]
FRONT_TUFTS = [(60, 30), (330, 26), (610, 30), (930, 26), (1180, 30), (1470, 26), (1760, 30), (1960, 24)]
NEAR_TUFTS = [(150, 78, -0.1), (205, 54, 0.2), (690, 70, 0.1), (1130, 80, 0.06), (1076, 52, -0.2), (1650, 74, -0.08),
              (1706, 50, 0.2)]
DEEP = ("#2f6650", "#3c7a58", "#4d8d5d")
PETALS = ("#ffffff", "#fbe79a", "#f3b3c6", "#d5c2f0")


def flowers():
    """I fiori del prato davanti: uno su tre dondola, gli altri sono nel disegno del piano."""
    dice = random.Random(9)
    for _ in range(64):
        x = dice.uniform(12, WIDTH - 12)
        yield x, FRONT(x) + dice.uniform(12, 150), dice.uniform(3.4, 5)


def meadow(note):
    sheet = Sheet((0, FRONT_TOP, WIDTH, BOTTOM - FRONT_TOP), note)
    sheet.add(shape(FRONT.area(BOTTOM), sheet.linear(346, BOTTOM, (0, "#96d070"), (0.2, "#7ac267"), (1, "#58a85a"))),
              stroke(FRONT.path(1.2), "#c0e794", 3, 0.85))
    for base, tone, edge, phase in [(392, "#72bd66", "#a8db84", 0.8), (440, "#62b05e", "#94d078", 2.6),
                                    (498, "#54a258", "#80c670", 4.1)]:
        step = Profile(base, (2, 9, phase), (3, 7, phase * 2), (7, 3, phase * 3))
        sheet.add(shape(step.area(BOTTOM), sheet.linear(base - 14, base + 60, (0, tone, 0.85), (1, tone, 0.2))),
                  stroke(step.path(0.8), edge, 1.8, 0.45))
    blades(sheet, FRONT, (8, 210), 4, 520, "#b4e08c", "#5c9f4f")
    for index, (x, y, r) in enumerate(flowers()):
        if index % 3:
            sheet.add(flower(x, y, r, PETALS[index % 4]))
    for x, r in [(420, 11), (446, 7), (1000, 9), (1330, 11), (1306, 7), (1640, 10), (1860, 8)]:
        sheet.add(mushroom(sheet, x, FRONT(x) + 20 + r, r))
    return sheet


def oak_trunk(sheet):
    """Il tronco della quercia, con la base in (0, 0); i rami sono pezzi a parte."""
    bark = sheet.linear(0, 0, (0, "#c08c64"), (0.4, "#aa7657"), (1, "#7f5650"), x0=-22, x1=24)
    dark, light = "#805850", "#d5a77a"
    body = ("M-44 0C-26 -5 -20 -16 -17 -36C-14 -60 -16 -82 -22 -112L-6 -122L2 -108L10 -122L25 -110C17 -82 14 -60 17 -36"
            "C20 -16 27 -5 46 0C34 2 24 -1 16 -5C12 0 6 2 1 -3C-6 2 -14 1 -18 -4C-26 1 -34 2 -44 0Z")
    sheet.add(shape(body, dark, f' stroke="{dark}" stroke-width="2.4" stroke-linejoin="round"'), shape(body, bark))
    for d, tone, width in [
        ("M-12 -14C-9 -40 -8 -66 -13 -100", light, 2.6), ("M-5 -8C-3 -34 -3 -60 -5 -92", "#8d6152", 1.6),
        ("M3 -12C4 -36 3 -62 7 -96", light, 1.8), ("M9 -8C10 -36 10 -60 15 -98", "#76504c", 2.2),
        ("M-30 -2C-22 -6 -17 -12 -15 -22", light, 1.8), ("M32 -2C24 -6 19 -12 17 -22", "#76504c", 1.8),
        ("M-9 -46l3 -7M4 -58l3 -8M-3 -74l-3 -7M8 -30l3 -7", "#7d554e", 1.5),
    ]:
        sheet.add(stroke(d, tone, width, 0.75))
    sheet.add(oval(1, -52, 4.6, 6.6, "#76504c"), oval(1.8, -51, 2.8, 4.6, "#5f4146"))


# I tre rami: la curva e quanto sono grossi.
LIMBS = [([(-4, -96), (-14, -126), (-34, -138), (-56, -156)], 15), ([(5, -92), (16, -124), (34, -134), (58, -150)], 15),
         ([(0, -100), (-4, -132), (4, -160), (0, -190)], 17)]
# Le nuvole di foglie attorno al centro della chioma, dall'ombra in basso alla luce in alto: ogni fila
# ha i suoi verdi.
CANOPY = [
    (("#2f6a52", "#3b7b58", "#48895a", "#5a9a5c"),
     [(-70, 56, 44), (-24, 72, 44), (28, 74, 42), (74, 56, 44), (0, 34, 60), (-104, 34, 40), (106, 36, 40)]),
    (("#38765a", "#479058", "#5fa25a", "#80b963"),
     [(-118, 4, 40), (120, 8, 38), (-84, 26, 36), (-46, 46, 34), (4, 54, 34), (50, 46, 34), (88, 28, 36)]),
    (OAK_LEAVES,
     [(-104, -34, 40), (106, -30, 40), (-66, -4, 38), (-22, 14, 36), (28, 16, 36), (70, -2, 38), (0, -20, 40)]),
    (("#45865a", "#5f9f5c", "#86bd63", "#b2d977"),
     [(-72, -64, 40), (76, -62, 40), (-34, -40, 34), (38, -38, 34), (-30, -90, 38), (28, -92, 38), (0, -66, 34)]),
]
CANOPY_Y = -196


def leaf(x, y, angle, size, fill, rib):
    """Una foglia sola, attaccata in (x, y) e rivolta verso `angle`, con la nervatura."""
    dx, dy = size * math.cos(angle), size * math.sin(angle)
    wide = lambda share, side: (x + dx * share - dy * 0.36 * side, y + dy * share + dx * 0.36 * side)
    tip = (x + dx, y + dy)
    return (shape(f"M{points([(x, y)])}C{points([wide(0.2, 1), wide(0.7, 1), tip])}"
                  f"C{points([wide(0.7, -1), wide(0.2, -1), (x, y)])}Z", fill)
            + stroke(f"M{points([(x, y)])}L{points([(x + dx * 0.8, y + dy * 0.8)])}", rib, 1.1, 0.8))


def living_oak(rig):
    """La quercia: il tronco fermo, tre rami che si piegano, e sui rami le nuvole di foglie e le foglie sole."""
    rig.kind("OAK")
    dice = random.Random(77)
    limbs = []
    for index, (curve, width) in enumerate(LIMBS):
        d = f"M{points(curve[:1])}C{points(curve[1:])}"
        wood = stroke(d, "#805850", width) + stroke(d, "#a37254", width - 4) + stroke(
            f"M{points([(curve[0][0] - 3, curve[0][1])])}C{points([(px - 3, py) for px, py in curve[1:]])}", "#d5a77a", 1.8, 0.6)
        limbs.append(rig.piece(wood, around(curve, width / 2 + 4), curve[0], sways(0.022, 0.21 + 0.03 * index, index * 0.37, 0.03)))
    rig.piece(rig.drawn(oak_trunk), (-47, -124, 49, 5), (0, 0))
    seed = 200
    for row, (tones, clumps) in enumerate(CANOPY):
        for cx, cy, r in clumps:
            seed += 1
            x, y = cx + dice.uniform(-5, 5), cy + CANOPY_Y + dice.uniform(-4, 4)
            r *= dice.uniform(0.92, 1.08)
            limb = limbs[0 if x < -24 else 1 if x > 24 else 2]
            # Il perno è il rametto: verso il centro della chioma.
            twig = (x * 0.45, y + (CANOPY_Y + 40 - y) * 0.5)
            phase = dice.random()
            clump = rig.piece(leafy(x, y, r, tones, seed, 9), around([(x, y)], r * 1.14), twig,
                              sways(0.052 + 0.012 * row, dice.uniform(0.3, 0.46), phase, 0.05), limb)
            # Le foglie sole spuntano dal bordo, all'infuori, e tremano in fretta.
            out = math.atan2(y - CANOPY_Y - 20, x)
            for turn in (-0.5, 0.45) if abs(cx) > 60 or cy < -60 or cy > 50 else ():
                angle = out + turn + dice.uniform(-0.25, 0.25)
                root = (x + r * 0.84 * math.cos(angle), y + r * 0.78 * math.sin(angle))
                size = dice.uniform(13, 17)
                away = angle + dice.uniform(-0.5, 0.5)
                end = (root[0] + size * math.cos(away), root[1] + size * math.sin(away))
                rig.piece(leaf(*root, away, size, tones[2], tones[3]), around([root, end], 7), root,
                          sways(0.3, dice.uniform(1.0, 1.7), dice.random(), 0.15), clump)
    for x, size in [(-34, 15), (-20, 11), (24, 12), (38, 15)]:
        living_tuft(rig, x, 0, size, int(x) + 50)


def living_butterfly(rig, name, tone, edge, phase):
    """Una farfalla vista di lato: le due ali si chiudono sul corpo, e vola a otto sopra i fiori."""
    rig.kind(name)
    body = rig.piece(stroke("M0 -5L0 5", "#5c4a52", 1.8) + stroke("M-0.4 -5Q-2 -8 -3.4 -8.6M0.4 -5Q2 -8 3.4 -8.6", "#5c4a52", 0.7),
                     (-5, -10, 5, 7), (0, 0), roams(95, 26, 17, phase), hour="Day")
    for side in (-1, 1):
        wing = (shape(f"M0 -2C{points([(side * 4, -12), (side * 13, -12), (side * 11.5, -4)])}C{points([(side * 11, 0), (side * 5, 1), (0, 1)])}Z", tone,
                      f' stroke="{edge}" stroke-width="1"')
                + shape(f"M0 0C{points([(side * 6, 0), (side * 10, 4), (side * 7, 8)])}C{points([(side * 4, 10), (side * 1, 6), (0, 2)])}Z", tone,
                        f' stroke="{edge}" stroke-width="1"')
                + oval(side * 8, -6.4, 1.5, 1.5, "#ffffff", 0.85))
        box = (-15, -13, 1, 11) if side < 0 else (-1, -13, 15, 11)
        rig.piece(wing, box, (0, 0), flaps(2.3, phase), body, "Day")


def living(rig):
    """Ciuffi, fiori, farfalle e lucciole del prato."""
    for index, seed in enumerate((91, 331, 611)):
        rig.kind(f"TUFT_{index}")
        living_tuft(rig, 0, 0, 28, seed)
    for index, petal in enumerate(PETALS):
        rig.kind(f"FLOWER_{index}")
        # La base è in fondo al gambo.
        rig.piece(flower(0, -12, 4.3, petal), (-5, -17, 5, 2), (0, 0), sways(0.15, 0.5 + 0.06 * index, index * 0.23, 0.2))
    living_butterfly(rig, "BUTTERFLY_0", "#fff3c4", "#e0b25c", 0.0)
    living_butterfly(rig, "BUTTERFLY_1", "#dcd3fb", "#9a89cf", 0.4)
    glow = rig.sheet.radial((0, "#fffbd0"), (0.22, "#fff08a", 0.9), (0.45, "#e6f06a", 0.3), (1, "#cfee6a", 0))
    for index in range(2):
        rig.kind(f"FIREFLIES_{index}")
        dice = random.Random(40 + index)
        for turn in range(4):
            x, y = (turn - 1.5) * 60 + dice.uniform(-20, 20), -dice.uniform(6, 70)
            way = rig.piece("", (-0.5, -0.5, 0.5, 0.5), (x, y), roams(34, 15, dice.uniform(11, 19), dice.random()), hour="Night")
            rig.piece(oval(x, y, 9, 9, glow), around([(x, y)], 9), (x, y), glimmers(dice.uniform(0.2, 0.34), dice.random()), way, "Night")


def living_front(rig):
    for index, seed in enumerate((150, 690)):
        rig.kind(f"NEAR_TUFT_{index}")
        living_tuft(rig, 0, 0, 76, seed, DEEP)
        living_tuft(rig, 15, 2, 54, seed + 7, DEEP)


def front(note):
    """Il piano del primo piano: le zolle da cui spuntano i ciuffi, che sono a parte."""
    sheet = Sheet((0, 0, WIDTH, 96), note)
    for x, size, _ in NEAR_TUFTS:
        sheet.add(oval(x, 100, 0.8 * size, 0.14 * size, "#2f6650", 0.9))
    return sheet
