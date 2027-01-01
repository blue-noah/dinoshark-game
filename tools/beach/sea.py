"""Il mare: l'acqua a fasce morbide, i riflessi a lente, le creste e la barchetta che naviga."""

import random

from rig import around, roams, sways

from .kit import WIDTH, Profile, Sheet, num, oval, points, shape, stroke

# Le fasce del quadro, dall'orizzonte in giù: dove cominciano e il loro colore.
BANDS = [(9, "#a6e0d6"), (24, "#93d8d1"), (44, "#80cfcc"), (70, "#6ec5c9"), (102, "#60bac4"),
         (142, "#53aebd"), (196, "#479fb2"), (262, "#3d90a6")]


def sea(note):
    sheet = Sheet((0, 0, WIDTH, 384), note)
    water = sheet.linear(0, 384, (0, "#c4ecdf"), (0.06, "#a3ded5"), (0.2, "#76c9ca"), (0.42, "#55b0be"),
                         (1, "#3585a0"))
    sheet.add(f'<rect width="{WIDTH}" height="384" fill="{water}"/>')
    for index, (y, color) in enumerate(BANDS):
        size = 1 + min(y, 110) * 0.016
        wave = Profile(y, (5 + index, size, index * 1.3), (11 + 2 * index, size * 0.6, index * 2.1))
        fade = sheet.linear(y - size, y + 14 + y * 0.35, (0, color, 0.85), (1, color, 0))
        sheet.add(shape(wave.area(y + 30 + y * 0.4), fade))
        sheet.add(stroke(wave.path(-0.6), "#e4faf0", 0.8 + y * 0.006, 0.22))
    # Chiazze più scure e più chiare: il fondale che cambia.
    dice = random.Random(11)
    dark = sheet.radial((0, "#3f9db2", 0.32), (1, "#3f9db2", 0))
    clear = sheet.radial((0, "#b5f0dd", 0.4), (1, "#b5f0dd", 0))
    for index in range(26):
        y = 26 + 150 * dice.random() ** 1.2
        x, rx, ry = dice.uniform(0, WIDTH), 60 + y * dice.uniform(0.7, 1.3), 3 + y * 0.055
        sheet.around(x - rx, x + rx, oval(x, y, rx, ry, clear if index % 3 == 0 else dark))
    sheet.add(f'<rect width="{WIDTH}" height="2.4" fill="#f7fdf0"/>')
    return sheet


def sea_sunset(note):
    """Il cielo del tramonto nel mare: oro sotto l'orizzonte, poi rosa, viola verso la riva."""
    sheet = Sheet((0, 0, WIDTH, 384), note)
    glow = sheet.linear(0, 384, (0, "#ffd49a", 0), (0.012, "#ffc98e", 0.92), (0.055, "#fbab84", 0.92),
                        (0.13, "#df858f", 0.9), (0.24, "#a86e9c", 0.88), (0.45, "#735f98", 0.88),
                        (1, "#4f4f88", 0.9))
    sheet.add(f'<rect width="{WIDTH}" height="384" fill="{glow}"/>')
    # Le onde prendono il cielo da una parte e l'ombra dall'altra.
    dice = random.Random(23)
    warm = sheet.radial((0, "#ffd2a0", 0.55), (1, "#ffc08c", 0))
    cool = sheet.radial((0, "#7c5a94", 0.34), (1, "#7c5a94", 0))
    for index in range(44):
        y = 12 + 180 * dice.random() ** 1.3
        x, rx, ry = dice.uniform(0, WIDTH), 50 + y * dice.uniform(0.5, 1), 1.6 + y * 0.04
        sheet.around(x - rx, x + rx, oval(x, y, rx, ry, cool if index % 3 == 0 else warm))
    return sheet


def sea_glints(note):
    sheet = Sheet((0, 0, WIDTH, 208), note)
    wide = sheet.radial((0, "#ffffff", 0.75), (0.35, "#f4fff2", 0.45), (1, "#e6fbee", 0))
    core = sheet.radial((0, "#ffffff", 0.95), (0.5, "#fbffee", 0.6), (1, "#ffffff", 0))
    for x, y, rx in [(150, 16, 130), (520, 11, 150), (905, 17, 120), (1330, 12, 160), (1760, 15, 140),
                     (330, 33, 105), (742, 38, 120), (1130, 34, 95), (1570, 40, 125), (1950, 36, 90),
                     (90, 66, 100), (520, 74, 120), (985, 68, 105), (1400, 78, 125), (1830, 70, 105),
                     (300, 118, 110), (800, 126, 120), (1250, 120, 105), (1660, 130, 115)]:
        ry = 1.4 + y * 0.038
        # Una lente larga e, un po' scostate, due strisce sottili: la luce che si spezza.
        sheet.around(
            x - rx * 1.2, x + rx * 1.2,
            oval(x, y, rx, ry, wide) + oval(x + rx * 0.06, y, rx * 0.42, ry * 0.55, core)
            + oval(x - rx * 0.5, y + ry * 1.7, rx * 0.4, ry * 0.4, wide)
            + oval(x + rx * 0.55, y - ry * 1.5, rx * 0.45, ry * 0.4, wide),
        )
    return sheet


def crest(x, y, size):
    """Una piccola onda: la cresta chiara che si assottiglia, con l'ombra sotto."""
    def ribbon(lift, thick):
        top = [(x - size, y + size * 0.1), (x - size * 0.45, y - size * 0.34 + lift),
               (x + size * 0.1, y - size * 0.02 + lift), (x + size, y + size * 0.06)]
        a, b, c, d = top
        return (f"M{points([a])}Q{points([b, c])}Q{points([(x + size * 0.55, y + size * 0.2 + lift), d])}"
                f"Q{points([(x + size * 0.5, y + size * 0.2 + lift + thick), (c[0], c[1] + thick)])}"
                f"Q{points([(b[0], b[1] + thick), a])}Z")

    return (shape(ribbon(size * 0.1, size * 0.2), "#3b93a8", ' fill-opacity="0.35"')
            + shape(ribbon(0, size * 0.15), "#f2fff6", ' fill-opacity="0.6"'))


def boat(sheet, x, water):
    """La barchetta a vela del quadro, che va verso destra."""
    sail = sheet.linear(0, 0, (0, "#ffffff"), (1, "#e9e2e4"), x0=x - 13, x1=x + 14)
    hull = sheet.linear(water - 8, water, (0, "#f3ede8"), (0.35, "#e7dedb"), (0.36, "#cf7d7b"), (1, "#b56a72"))
    def at(*pairs):
        return points([(x + dx, water + dy) for dx, dy in pairs])

    sheet.add(
        oval(x, water + 4, 24, 2.6, "#e9fbf2", 0.4),
        shape(f"M{at((-12, 2))}L{at((0, 14))}L{at((13, 2))}Z", "#f4fff6", ' fill-opacity="0.22"'),
        stroke(f"M{at((0, -6))}L{at((0, -39))}", "#8d8a94", 1.3),
        shape(f"M{at((1.4, -37))}Q{at((13, -22), (15, -9.5))}Q{at((8, -8), (1.4, -9.5))}Z", sail),
        shape(f"M{at((-1.4, -34))}Q{at((-11, -20), (-12, -9.5))}Q{at((-6, -8.4), (-1.4, -9.5))}Z", "#f1e9e6"),
        stroke(f"M{at((1.6, -20))}Q{at((8, -19), (13, -20))}", "#d9d0d6", 0.7),
        shape(f"M{at((0, -39))}L{at((-7, -36.6))}L{at((0, -34.6))}Z", "#df7d79"),
        shape(f"M{at((-18, -8))}Q{at((0, -5.6), (21, -9))}Q{at((17, 0), (11, 1))}H{num(x - 11)}Q{at((-16, 0), (-18, -8))}Z",
              hull),
        shape(f"M{at((-30, 2.4))}Q{at((-14, -0.8), (0, 1.4))}Q{at((12, -0.8), (24, 2))}Q{at((0, 4.4), (-30, 2.4))}Z",
              "#ffffff", ' fill-opacity="0.8"'),
    )


def sea_waves(note):
    sheet = Sheet((0, 0, WIDTH, 208), note)
    dice = random.Random(5)
    # Righe di onde, più grandi e più rade verso la riva.
    for y, size, count in [(20, 7, 15), (36, 10, 13), (56, 13, 12), (82, 17, 10), (112, 21, 9),
                           (146, 26, 8), (182, 30, 7)]:
        for index in range(count):
            x = (index + dice.uniform(0.15, 0.85)) * WIDTH / count
            grown = size * dice.uniform(0.75, 1.15)
            top = y + dice.uniform(-0.25, 0.25) * size
            if abs(x - 1240) < 70 and y < 60:
                continue
            sheet.around(x - grown, x + grown, crest(x, top, grown))
    return sheet


# Dove naviga la barchetta, sul piano delle onde.
BOAT = (1240, 46)


def living(rig):
    """La barchetta che beccheggia e due gabbiani lontani."""
    rig.kind("BOAT")
    rig.piece(rig.drawn(boat, 0, 0), (-31, -41, 25, 15), (0, 4), sways(0.055, 0.17, 0, 0.05))
    for index in range(2):
        rig.kind(f"GULLS_{index}")
        for bird in range(3 - index):
            x, y, size = (bird - 1) * 46, -(bird % 2) * 15 - 3 * bird, 1 - 0.16 * bird
            phase = 0.31 * bird + 0.17 * index
            body = rig.piece(oval(x, y, 3.4 * size, 1.7 * size, "#eef2f8") + oval(x, y + 0.7 * size, 2.4 * size, 0.8 * size, "#b9c6d6"),
                             around([(x, y)], 4), (x, y), roams(70, 7, 31, phase))
            for side in (-1, 1):
                at = lambda *pairs: points([(x + side * dx * size, y + dy * size) for dx, dy in pairs])
                wing = (shape(f"M{at((0, -1.2))}Q{at((6, -7), (11, -5))}Q{at((16, -4.4), (20, 0))}Q{at((14, -2.4), (10, -2))}Q{at((5, -2), (0, 1))}Z", "#9aa8c0")
                        + shape(f"M{at((13.5, -4.2))}Q{at((17, -3.4), (20, 0))}Q{at((16, -2.2), (13, -2.1))}Z", "#56647f"))
                rig.piece(wing, around([(x, y), (x + side * 20 * size, y - 7 * size)], 2), (x, y),
                          sways(0.3, 0.62 + 0.07 * bird, phase + (0.5 if side < 0 else 0)), body)
