"""Il cielo e l'orizzonte: le nuvole lontane e vicine, le colline con il faro."""

import random

from .kit import WIDTH, Profile, Sheet, blob, num, oval, points, shape, spline, stroke

# Le nuvole del quadro: la base e gli sbuffi (x, y, raggio), da quelli dietro a quelli davanti.
NEAR = [
    (206, [(326, 92, 68), (418, 122, 56), (240, 128, 50), (366, 140, 54), (296, 148, 50), (178, 152, 38),
           (486, 156, 40), (134, 176, 28), (232, 166, 40), (526, 178, 27), (436, 168, 40), (182, 178, 28),
           (334, 172, 36), (284, 176, 32), (386, 176, 32), (482, 182, 26)]),
    (212, [(1070, 142, 42), (1120, 160, 36), (1028, 174, 28), (1076, 180, 30), (1150, 186, 24), (1114, 188, 24),
           (1000, 194, 17)]),
    (190, [(1566, 78, 58), (1502, 104, 46), (1634, 112, 44), (1566, 122, 46), (1444, 138, 38), (1690, 140, 34),
           (1500, 146, 38), (1628, 148, 38), (1408, 162, 24), (1736, 162, 24), (1562, 156, 34), (1462, 164, 26),
           (1676, 164, 26), (1768, 174, 15)]),
]
FAR = [
    (150, [(262, 94, 34), (226, 112, 26), (302, 114, 28), (262, 122, 28), (196, 130, 20), (334, 130, 20),
           (230, 136, 15), (296, 136, 16), (174, 140, 11), (356, 140, 11)]),
    (238, [(700, 192, 26), (734, 206, 22), (668, 210, 19), (704, 216, 20), (762, 222, 14), (646, 224, 12),
           (780, 229, 8)]),
    (98, [(1196, 48, 30), (1234, 64, 25), (1160, 66, 25), (1198, 74, 24), (1266, 80, 16), (1134, 82, 15),
          (1286, 88, 10), (1114, 89, 9)]),
    (226, [(1808, 166, 38), (1768, 186, 29), (1850, 188, 30), (1810, 198, 28), (1736, 204, 20), (1884, 206, 19),
           (1712, 214, 12), (1906, 215, 11), (1776, 210, 16), (1846, 210, 17)]),
]


def cloud(sheet, balls, base, puffs, seed):
    """Un cumulo: sbuffi tondi in luce da in alto a sinistra, la pancia piatta in ombra."""
    dice = random.Random(seed)
    round_ones = []
    for x, y, r in puffs:
        # Piccoli sbuffi sul bordo in alto: il cavolfiore che la griglia dei punti non mostrava.
        for _ in range(3 if r > 26 else 0):
            side = dice.uniform(-0.85, 0.85)
            up = (1 - side * side) ** 0.5
            size = r * dice.uniform(0.28, 0.4)
            round_ones.append((x + side * r * 0.8, y - up * r * 0.8, size))
        round_ones.append((x, min(y, base - r * 0.72), r))
    top = min(y - r for _, y, r in round_ones)
    outline = "".join(
        f'<circle cx="{num(x)}" cy="{num(y)}" r="{num(r)}"/>' for x, y, r in round_ones
    )
    left = min(x - r for x, _, r in round_ones)
    right = max(x + r for x, _, r in round_ones)
    depth = sheet.linear(
        top, base + 8, (0, "#fffdf8", 0), (0.5, "#efe4ea", 0.12), (0.8, "#d6c8da", 0.62),
        (1, "#c3b4d0", 0.85),
    )
    inside = sheet.clip(outline)
    lit = "".join(oval(x, y, r, r, balls[index % 2]) for index, (x, y, r) in enumerate(round_ones))
    # Un filo di luce sulla spalla degli sbuffi grandi.
    shine = "".join(
        oval(x - r * 0.28, y - r * 0.42, r * 0.5, r * 0.36, balls[2])
        for x, y, r in puffs if r >= 30
    )
    sheet.add(
        f'<g fill="#f6efee">{outline}</g>{lit}{shine}'
        f'<rect x="{num(left)}" y="{num(top)}" width="{num(right - left)}" '
        f'height="{num(base + 40 - top)}" fill="{depth}" clip-path="{inside}"/>'
    )


def balls(sheet):
    def ball(rim):
        return sheet.radial(
            (0, "#ffffff"), (0.5, "#fffdf8"), (0.8, "#f8f1ee"), (1, rim), at=(0.4, 0.3), radius=0.78
        )

    glow = sheet.radial((0, "#ffffff", 0.95), (1, "#ffffff", 0))
    return [ball("#e2d7e2"), ball("#e8dde4"), glow]


def clouds_near(note):
    sheet = Sheet((0, 0, WIDTH, 224), note)
    tools = balls(sheet)
    for index, (base, puffs) in enumerate(NEAR):
        cloud(sheet, tools, base, puffs, index)
    return sheet


def clouds_far(note):
    sheet = Sheet((0, 0, WIDTH, 288), note)
    veil = sheet.radial((0, "#ffffff", 0.75), (0.5, "#fffaf8", 0.4), (1, "#ffffff", 0))
    for x, y, rx, ry in [(430, 40, 210, 9), (520, 58, 150, 6), (960, 118, 180, 8), (1040, 134, 120, 5),
                         (1560, 52, 230, 9), (1480, 72, 130, 5), (430, 214, 130, 5),
                         (1430, 196, 150, 6)]:
        sheet.around(x - rx, x + rx, oval(x, y, rx, ry, veil))
    tools = balls(sheet)
    for index, (base, puffs) in enumerate(FAR):
        cloud(sheet, tools, base, puffs, 40 + index)
    return sheet


def lighthouse(sheet, x, foot):
    """Il faro bianco e rosso, con la casetta del guardiano."""
    white = sheet.linear(0, 0, (0, "#fffdf6"), (0.55, "#f4ece4"), (1, "#cfc9d0"), x0=x - 7, x1=x + 7)
    red = sheet.linear(0, 0, (0, "#ec8f8b"), (0.55, "#dd7675"), (1, "#b9626c"), x0=x - 7, x1=x + 7)

    def band(low, high, fill):
        def half(up):
            return 7.4 - up * 0.062

        return shape(
            "M" + points([(x - half(low), foot - low), (x - half(high), foot - high),
                          (x + half(high), foot - high), (x + half(low), foot - low)]) + "Z", fill)

    sheet.add(
        shape(f"M{points([(x + 9, foot + 1), (x + 9, foot - 9), (x + 27, foot - 9), (x + 27, foot + 1)])}Z",
              "#f1e9e2"),
        shape(f"M{points([(x + 7, foot - 8), (x + 13, foot - 16), (x + 24, foot - 16), (x + 29, foot - 8)])}Z",
              "#cf7a78"),
        shape(f"M{points([(x + 15, foot + 1), (x + 15, foot - 5), (x + 19, foot - 5), (x + 19, foot + 1)])}Z",
              "#8fa3ad"),
        band(-1, 45, white), band(8, 18, red), band(28, 38, red),
        shape(f"M{points([(x - 7, foot - 45), (x - 7, foot - 48), (x + 7, foot - 48), (x + 7, foot - 45)])}Z",
              "#8496a2"),
        shape(f"M{points([(x - 4, foot - 48), (x - 4, foot - 56), (x + 4, foot - 56), (x + 4, foot - 48)])}Z",
              "#fdf0bf"),
        shape(f"M{x - 6} {foot - 56}Q{x - 4} {foot - 64} {x} {foot - 65}Q{x + 4} {foot - 64} {x + 6} {foot - 56}Z",
              "#cf7a78"),
    )


def ridge(pairs):
    """Un profilo per punti, che comincia e finisce alla stessa altezza."""
    before = (pairs[-2][0] - WIDTH, pairs[-2][1])
    after = (pairs[1][0] + WIDTH, pairs[1][1])
    line = [before, *pairs, after]
    return f"M{points(line[:1])}{spline(line)}V168H{num(before[0])}Z"


def islands(note):
    sheet = Sheet((0, 0, WIDTH, 168), note)
    pale = sheet.linear(70, 150, (0, "#b7d3cd"), (1, "#d3e4dc"))
    hill = sheet.linear(56, 156, (0, "#96b2b2"), (0.6, "#a9c1be"), (1, "#c6d6cf"))
    sheet.add(shape(ridge([
        (0, 112), (110, 100), (230, 118), (360, 138), (520, 142), (640, 124), (760, 104), (880, 112),
        (1000, 132), (1160, 142), (1330, 136), (1440, 112), (1560, 96), (1690, 108), (1830, 126),
        (1950, 124), (2048, 112)]), pale))
    sheet.add(shape(ridge([
        (0, 118), (90, 134), (190, 146), (420, 148), (600, 142), (740, 122), (860, 88), (950, 70),
        (1040, 66), (1110, 72), (1190, 94), (1270, 122), (1370, 142), (1560, 148), (1760, 144),
        (1870, 124), (1960, 106), (2048, 118)]), hill))
    dice = random.Random(3)
    # Le pieghe del fianco: una luce a sinistra, un'ombra a destra, appena accennate.
    sheet.add(
        shape(blob([(760, 126), (860, 94), (950, 77), (1010, 76), (960, 98), (880, 122), (820, 138)]),
              "#c3d8d0", ' fill-opacity="0.55"'),
        shape(blob([(1060, 76), (1120, 80), (1200, 108), (1270, 132), (1180, 134), (1110, 112)]),
              "#7f9ea3", ' fill-opacity="0.4"'),
        shape(blob([(1880, 128), (1950, 112), (1990, 116), (1950, 130), (1900, 142)]),
              "#c3d8d0", ' fill-opacity="0.5"'),
    )
    # Macchie di alberi sulla cresta e lungo la costa.
    for x, y, spread, count in [(900, 84, 34, 9), (1140, 82, 24, 7), (840, 128, 60, 10),
                                (1120, 126, 70, 12), (1930, 116, 26, 6), (980, 112, 40, 7)]:
        for _ in range(count):
            px, py = x + dice.uniform(-spread, spread), y + dice.uniform(-4, 6)
            r = dice.uniform(3, 6)
            sheet.add(oval(px, py + 1.5, r, r * 0.8, "#7d9f9c", 0.7),
                      oval(px - r * 0.2, py - r * 0.1, r * 0.7, r * 0.5, "#a9c8b9", 0.8))
    # La riva chiara, dove le colline toccano l'acqua.
    coast = Profile(146, (3, 1.5, 0.4), (7, 1, 2))
    sheet.add(shape(coast.area(168), sheet.linear(140, 160, (0, "#dfeae0", 0), (1, "#eaf1e6", 0.9))))
    lighthouse(sheet, 1030, 68)
    return sheet
