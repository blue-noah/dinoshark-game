"""La montagna innevata: monti, bosco di abeti, laghetto ghiacciato, dune di neve, abeti di Natale."""

import math
import random

from beach.kit import WIDTH, Profile, Sheet, blade, blob, oval, points, shape, stroke

from rig import around, glimmers, sways
from rig import drifts as falls

from . import things
from .things import CLEARING, POND, put, ridge, row, stone, symbol

BOTTOM = 576
BACK_TOP, FRONT_TOP = 224, 288
BACK = Profile(321, (2, 10, 1.0), (5, 6, 2.6), (12, 1.6, 0.2))
FRONT = Profile(362, (3, 9, 0.8), (7, 4, 2.1))
# Dove poggiano gli abeti: gli stessi numeri di `SNOW_GROVE` in trees.rs.
FIRS = [(220, 1.0), (380, 0.72), (980, 0.72), (1160, 0.92), (1760, 0.98)]
SHADE = "#cfe1f0"
# Verde scuro, verde, neve in ombra, neve: dal piano lontano a quello vicino.
FAR = ("#7fb0b3", "#8fbdbd", "#c4dfe6", "#e6f3f6")
MID = ("#5a918f", "#6ca39c", "#c3dcea", "#f7fcfe")
NEAR = ("#437a78", "#5a948a", "#bfd9ea", "#ffffff")


def bough(x, y, dx, dy, width, tones):
    """Un ramo che pende: il verde sotto, la neve sopra, la punta verde che spunta."""
    dark, green, shade, snow = tones
    parts = blade(x, y, dx, dy, width, 0, dark) + blade(x, y - width * 0.1, dx * 0.95, dy * 0.93, width * 0.72, 0, green)
    # La neve è un cuscino tondo: si ferma prima della punta.
    length = math.hypot(dx, dy) or 1
    ux, uy = dx / length, dy / length
    half = width * 0.27

    def pad(scale, lift):
        along = [(0.16, 0.4), (0.45, 1.0), (0.72, 0.86), (0.86, 0.0), (0.72, -0.72), (0.45, -0.95), (0.16, -0.5)]
        return blob([(x + ux * length * t - uy * half * side * scale,
                      y - lift + uy * length * t + ux * half * side * scale) for t, side in along])

    parts += shape(pad(1.0, width * 0.1), shade) + shape(pad(0.78, width * 0.2), snow)
    return parts


def skirt(top, tips, inner, rounded):
    """Un palco di rami: dalla cima `top` alle punte `tips`; tra una punta e l'altra rientra fino a `inner`.

    Con `rounded` le punte diventano lobi tondi: è la neve che ci sta sopra.
    """
    (tx, ty), first, last = top, tips[0], tips[-1]
    toward = lambda spot, share: (tx + (spot[0] - tx) * share, ty + (spot[1] - ty) * share)
    d = f"M{points([top])}Q{points([(tx + (first[0] - tx) * 0.3, ty + (first[1] - ty) * 0.62), first])}"
    for here, there in zip(tips, tips[1:]):
        dip = toward(((here[0] + there[0]) / 2, (here[1] + there[1]) / 2), inner)
        gap = there[0] - here[0]
        if rounded:
            low = gap * 0.34
            d += (f"C{points([(here[0] + gap * 0.1, here[1] + low), (dip[0] - gap * 0.06, here[1] + low), dip])}"
                  f"C{points([(dip[0] + gap * 0.06, there[1] + low), (there[0] - gap * 0.34, there[1] + low), there])}")
        else:
            d += (f"Q{points([(here[0] + gap * 0.3, here[1] - gap * 0.04), dip])}"
                  f"Q{points([(there[0] - gap * 0.24, there[1] - gap * 0.1), there])}")
    return d + f"Q{points([(tx + (last[0] - tx) * 0.3, ty + (last[1] - ty) * 0.62), top])}Z"


def fir(tones, height, half, tiers, seed, boughs=7):
    """La chioma di un abete con la base in (0, 0): palchi carichi di neve, dal più basso alla punta."""
    dice = random.Random(seed)
    dark, green, shade, snow = tones
    parts = []
    for tier in range(tiers):
        t = tier / tiers
        # Il palco in cima è la punta: stretto, quasi tutto neve.
        low = -height * (0.03 + 0.8 * t)
        high = -height if tier == tiers - 1 else low - height * (0.3 - 0.08 * t)
        reach = half * (1 - 0.8 * t)
        count = max(4, round(boughs * (1 - 0.45 * t)))
        lean = dice.uniform(-0.05, 0.05) * reach
        tips = []
        for index in range(count):
            side = 2 * index / (count - 1) - 1
            side += dice.uniform(-0.06, 0.06) if abs(side) < 1 else 0
            tips.append((side * reach * (dice.uniform(0.93, 1.03) if abs(side) >= 1 else 1),
                         low - (low - high) * (0.3 * side * side + dice.uniform(-0.03, 0.05))))
        top = (lean if tier < tiers - 1 else 0, high)

        def loaded(share, drop):
            return [(top[0] + (x - top[0]) * share, high + (y - high) * share + drop) for x, y in tips]

        step = 2 * reach / count
        shadow = [(x * 0.97, y + step * 0.16) for x, y in tips]
        parts += [
            shape(skirt(top, shadow, 0.84, False), dark),
            shape(skirt(top, tips, 0.82, False), green, f' stroke="{green}" stroke-width="{step * 0.1:.1f}" stroke-linejoin="round"'),
        ]
        # Gli aghi: qualche trattino scuro lungo i rami, dove la neve non arriva.
        for x, y in tips:
            x0, y0 = top[0] + (x - top[0]) * 0.72, high + (y - high) * 0.72
            parts.append(stroke(f"M{points([(x0, y0)])}L{points([(top[0] + (x - top[0]) * 0.95, high + (y - high) * 0.95)])}",
                                dark, step * 0.07, 0.7))
        parts += [
            shape(skirt(top, loaded(0.8, step * 0.07), 0.8, True), shade),
            shape(skirt(top, loaded(0.76, -step * 0.03), 0.76, True), snow),
        ]
        # Le pieghe tra un ramo e l'altro, azzurrine.
        for (ax, ay), (bx, by) in zip(tips, tips[1:]):
            x, y = (ax + bx) / 2 - top[0], (ay + by) / 2 - high
            parts.append(stroke(f"M{points([(top[0] + x * 0.42, high + y * 0.42)])}L{points([(top[0] + x * 0.58, high + y * 0.58)])}",
                                shade, step * 0.09, 0.9))
    return "".join(parts)


def small_fir(tones, seed):
    """Un abete piccolo intero, alto 100, con la base in (0, 0)."""
    trunk = shape("M-4 0L-3 -20H3L4.4 0Z", "#94735f")
    return trunk + f'<g transform="translate(0 -6)">{fir(tones, 94, 33, 5, seed, 5)}</g>'


def peaks(note):
    sheet = Sheet((0, 0, WIDTH, 240), note)
    pale = sheet.linear(60, 210, (0, "#c3e3ee"), (1, "#e6f3f5"))
    blue = sheet.linear(50, 220, (0, "#a4cbe0"), (0.6, "#bcdae8"), (1, "#dcecf2"))
    snow, dark = "#eff9fc", "#8fbad3"
    sheet.add(shape(ridge([
        (0, 146), (110, 122), (210, 104), (320, 126), (460, 156), (600, 146), (740, 112), (860, 92), (980, 116),
        (1120, 144), (1260, 134), (1400, 104), (1500, 90), (1620, 116), (1760, 142), (1900, 150), (2048, 146)], 240), pale))
    for ring in ([(130, 122), (208, 108), (270, 122), (220, 128), (180, 140), (130, 142)],
                 [(770, 112), (858, 96), (920, 110), (870, 118), (830, 132), (770, 134)],
                 [(1420, 108), (1498, 94), (1560, 110), (1510, 116), (1470, 130), (1410, 128)]):
        sheet.add(shape(blob(ring), snow, ' fill-opacity="0.8"'))
    sheet.add(shape(ridge([
        (0, 186), (150, 172), (290, 150), (400, 122), (500, 86), (570, 60), (640, 78), (730, 112), (850, 140),
        (1000, 166), (1160, 178), (1330, 166), (1460, 138), (1570, 106), (1670, 82), (1760, 102), (1870, 140),
        (1970, 172), (2048, 186)], 240), blue))
    # La neve sulle cime e giù per i canaloni, l'ombra sul fianco destro.
    for ring, tone, much in [
        ([(568, 66), (610, 82), (590, 90), (606, 108), (560, 100), (540, 124), (516, 108), (470, 130), (440, 124), (506, 92)], snow, 0.72),
        ([(640, 86), (724, 118), (820, 146), (740, 146), (690, 124), (660, 118)], dark, 0.45),
        ([(1668, 88), (1706, 98), (1690, 108), (1704, 122), (1660, 116), (1636, 136), (1614, 120), (1560, 134), (1540, 128), (1604, 102)], snow, 0.72),
        ([(1764, 112), (1860, 146), (1920, 168), (1830, 160), (1780, 138)], dark, 0.42),
        ([(200, 172), (290, 158), (380, 138), (360, 160), (290, 178)], snow, 0.6),
        ([(1350, 168), (1450, 146), (1500, 138), (1470, 160), (1400, 178)], snow, 0.55),
    ]:
        sheet.add(shape(blob(ring), tone, f' fill-opacity="{much}"'))
    haze = Profile(198, (3, 5, 0.4), (7, 3, 2.0))
    sheet.add(shape(haze.area(240), sheet.linear(178, 232, (0, "#eaf5f8", 0), (1, "#f1f8fa", 0.92))))
    return sheet


def slopes(note):
    """Il bosco lontano: abeti fitti nella foschia, sopra la neve."""
    sheet = Sheet((0, 0, WIDTH, 448), note)
    dice = random.Random(3)
    top = Profile(150, (2, 7, 1.7), (5, 4, 0.6))
    field = sheet.linear(150, 260, (0, "#e3f0f5"), (1, "#f2f8fb"))
    for depth, step, tone in [(-4, 17, "#a9cfd3"), (10, 20, "#95c0c5")]:
        spikes = []
        for x in row(dice, 0, WIDTH, step):
            h, foot = dice.uniform(38, 60), top(x) + depth + 18
            for copy in (x, x + WIDTH, x - WIDTH):
                if -30 < copy < WIDTH + 30:
                    w = h * 0.22
                    spikes.append("M" + points([(copy, foot - h)]) + "".join(
                        f"L{points([(copy + side * w * wide, foot - h * low)])}" for side, wide, low in
                        [(1, 0.55, 0.62), (1, 0.32, 0.62), (1, 0.8, 0.32), (1, 0.5, 0.32), (1, 1.05, 0), (-1, 1.05, 0),
                         (-1, 0.5, 0.32), (-1, 0.8, 0.32), (-1, 0.32, 0.62), (-1, 0.55, 0.62)]) + "Z")
        floor = Profile(150 + depth, (2, 7, 1.7), (5, 4, 0.6))
        sheet.add(shape("".join(spikes), tone), shape(floor.area(200), tone))
    foot = Profile(182, (2, 5, 1.7), (5, 3, 0.6))
    sheet.add(shape(foot.area(448), field))
    return sheet


def pines_far(note):
    """Gli abeti innevati con la radura: il laghetto ghiacciato e la casetta."""
    sheet = Sheet((0, 0, WIDTH, 448), note)
    dice = random.Random(17)
    for index in range(4):
        symbol(sheet, f"far{index}", small_fir(FAR, 20 + index))
        symbol(sheet, f"fir{index}", small_fir(MID, 40 + index))
    bank = Profile(100, (2, 4, 0.5), (5, 2.5, 1.1))
    free = lambda x: CLEARING[0] < x % WIDTH < CLEARING[1]
    for x in row(dice, 0, WIDTH, 42):
        if not free(x):
            put(sheet, f"far{dice.randrange(4)}", x, bank(x) + 10, dice.uniform(0.62, 0.86), 36)
    sheet.add(shape(bank.area(448), sheet.linear(94, 220, (0, "#f8fcfe"), (0.4, "#e9f3f9"), (1, "#f4f9fc"))),
              stroke(bank.path(1), "#ffffff", 2.2, 0.9))
    x, y = POND
    ice = sheet.linear(y - 14, y + 16, (0, "#a9dbe8"), (0.5, "#c8ecf3"), (1, "#a3d6e6"))
    lake = [(x - 118, y + 2), (x - 78, y - 11), (x - 10, y - 14), (x + 66, y - 12), (x + 112, y - 2), (x + 92, y + 11),
            (x + 20, y + 16), (x - 66, y + 13)]
    sheet.add(shape(blob([(px + (px - x) * 0.05, py - 2 + (py - y) * 0.16) for px, py in lake]), "#bcd6e8"),
              shape(blob(lake), ice))
    # I riflessi e i graffi dei pattini.
    sheet.add(shape(blob([(x - 70, y - 7), (x - 20, y - 11), (x + 10, y - 10), (x - 36, y + 1), (x - 80, y + 5)]), "#ffffff", ' fill-opacity="0.5"'),
              shape(blob([(x + 30, y - 9), (x + 50, y - 9), (x + 6, y + 9), (x - 14, y + 10)]), "#ffffff", ' fill-opacity="0.42"'))
    for d in (f"M{x - 40} {y + 6}q30 -8 62 -3", f"M{x + 8} {y - 5}q26 10 66 5", f"M{x + 48} {y + 6}q14 -4 26 -2"):
        sheet.add(stroke(d, "#ffffff", 1.2, 0.85))
    things.cabin(sheet, True)
    for x in row(dice, 0, WIDTH, 78):
        if free(x) or free(x + 34) or free(x - 34):
            continue
        foot, size = 136 + dice.uniform(-10, 10), dice.uniform(0.84, 1.12)
        sheet.around(x - 40, x + 50, oval(x + 6, foot + 1, 32 * size, 5 * size, "#b9d3e6", 0.7))
        put(sheet, f"fir{dice.randrange(4)}", x, foot, size, 36, dice.random() < 0.5)
    for x, foot, size in [(1236, 114, 0.5), (1424, 101, 0.42), (1566, 118, 0.6)]:
        put(sheet, f"fir{dice.randrange(4)}", x, foot, size, 36)
    return sheet


def drifts(sheet, profile, depths, seed, count):
    """Le ombre morbide della neve: gobbe azzurrine, più larghe verso il basso."""
    dice = random.Random(seed)
    for _ in range(count):
        x, deep = dice.uniform(0, WIDTH), dice.uniform(*depths)
        half, y = dice.uniform(26, 60) + deep * 0.24, profile(x) + deep
        d = (f"M{points([(x - half, y)])}C{points([(x - half * 0.4, y - 7), (x + half * 0.3, y - 6), (x + half, y + 1)])}"
             f"C{points([(x + half * 0.3, y + 1.5), (x - half * 0.3, y + 4), (x - half, y)])}Z")
        sheet.around(x - half, x + half, shape(d, SHADE, ' fill-opacity="0.6"'))


def sparkles(sheet, profile, depths, seed, count):
    dice = random.Random(seed)
    for _ in range(count):
        x = dice.uniform(6, WIDTH - 6)
        y, r = profile(x) + dice.uniform(*depths), dice.uniform(1.6, 3.4)
        sheet.add(shape(f"M{points([(x, y - r)])}Q{points([(x, y), (x + r, y)])}Q{points([(x, y), (x, y + r)])}"
                        f"Q{points([(x, y), (x - r, y)])}Q{points([(x, y), (x, y - r)])}Z", "#ffffff"))


def living_straw(rig, x, y, size, seed):
    """Lo stesso ciuffo, un filo per pezzo, con la spiga in cima."""
    dice = random.Random(seed)
    for index, side in enumerate((-0.8, 0.75, -0.4, 0.38, 0.0)):
        root, dx, dy = (x + side * size * 0.14, y), side * size * 0.7, -size * dice.uniform(0.7, 1)
        tone = ("#c9a97e", "#dcbf90", "#ecd6ac")[index // 2]
        tip = (root[0] + dx * 0.96, root[1] + dy * 0.96)
        ear = "".join(oval(tip[0] - dx * 0.07 * step + 0.9 * (step % 2 * 2 - 1), tip[1] - dy * 0.07 * step, 1.1, 1.7, tone)
                      for step in range(4))
        rig.piece(blade(*root, dx, dy, size * 0.1, side * 2, tone) + ear, around([root, tip], 4), root,
                  sways(0.07, dice.uniform(0.5, 0.8), dice.random(), 0.2))


def snowman(sheet, x, y, size):
    """Il pupazzo del quadro: due palle di neve, la carota, i rametti e una sciarpa."""
    ball = sheet.radial((0, "#ffffff"), (0.6, "#f6fafd"), (0.88, "#dbe8f3"), (1, "#c2d6e7"), at=(0.38, 0.3), radius=0.72)
    s = size
    twig = "#94705f"
    sheet.add(
        oval(x + s * 0.25, y + 1, s * 1.05, s * 0.16, "#b7d0e4", 0.8),
        stroke(f"M{points([(x - s * 0.55, y - s * 1.0)])}l{points([(-s * 0.62, -s * 0.34)])}m{points([(s * 0.18, s * 0.1)])}l{points([(-s * 0.06, -s * 0.24)])}", twig, s * 0.09),
        stroke(f"M{points([(x + s * 0.55, y - s * 1.0)])}l{points([(s * 0.62, -s * 0.4)])}m{points([(-s * 0.18, s * 0.12)])}l{points([(s * 0.02, -s * 0.26)])}", twig, s * 0.09),
        oval(x, y - s * 0.66, s * 0.76, s * 0.7, ball), oval(x, y - s * 1.66, s * 0.56, s * 0.53, ball),
        shape(blob([(x - s * 0.5, y - s * 1.3), (x, y - s * 1.16), (x + s * 0.5, y - s * 1.3), (x + s * 0.46, y - s * 1.12),
                    (x, y - s * 0.98), (x - s * 0.48, y - s * 1.12)]), "#d98a8d"),
        oval(x - s * 0.18, y - s * 1.76, s * 0.065, s * 0.075, "#57606f"), oval(x + s * 0.2, y - s * 1.76, s * 0.065, s * 0.075, "#57606f"),
        shape(f"M{points([(x, y - s * 1.68)])}L{points([(x + s * 0.56, y - s * 1.56), (x + s * 0.02, y - s * 1.52)])}Z", "#f0a05c"),
        *(oval(x + dx * s, y - s * dy, s * 0.03, s * 0.03, "#57606f") for dx, dy in ((-0.2, 1.46), (-0.07, 1.4), (0.08, 1.39), (0.22, 1.43))),
        oval(x, y - s * 0.78, s * 0.055, s * 0.055, "#57606f"), oval(x, y - s * 0.5, s * 0.055, s * 0.055, "#57606f"),
    )


# I pupazzi e i ciuffi secchi: dove stanno e quanto sono grandi.
SNOWMEN = [(580, 24), (1480, 26)]
BACK_STRAW = [(110, 15), (560, 17), (820, 14), (1390, 17), (1560, 14), (1900, 16)]
FRONT_STRAW = [(150, 22), (520, 20), (820, 24), (1130, 20), (1690, 22), (1980, 20)]
# I rametti d'abete del primo piano.
NEAR_BOUGHS = [(130, 1.0), (560, 0.8), (1000, 0.95), (1380, 0.8), (1800, 1.0)]


def snow_back(note):
    sheet = Sheet((0, BACK_TOP, WIDTH, BOTTOM - BACK_TOP), note)
    sheet.add(shape(BACK.area(BOTTOM), sheet.linear(306, 460, (0, "#ffffff"), (0.3, "#f4f9fc"), (1, "#e6f0f8"))),
              stroke(BACK.path(0.6), "#b9d4e6", 1.6, 0.8), stroke(BACK.path(2.6), "#ffffff", 2.6))
    drifts(sheet, BACK, (12, 90), 5, 34)
    for x, size in FIRS:
        shade = sheet.radial((0, "#a9c8df", 0.85), (0.6, "#b7d2e5", 0.6), (1, "#c5dbea", 0))
        sheet.add(oval(x + 8, BACK(x) + 8, 128 * size, 15 * size, shade))
    for x, size in BACK_STRAW:
        sheet.add(oval(x, BACK(x) + 13, size * 0.7, size * 0.14, SHADE))
    for x, size in SNOWMEN:
        snowman(sheet, x, BACK(x) + 13, size)
    for x, r in [(70, 20), (100, 11), (900, 17), (1980, 18)]:
        sheet.add(stone(x, BACK(x) + 14, r))
    sparkles(sheet, BACK, (8, 70), 6, 60)
    return sheet


def snow_front(note):
    sheet = Sheet((0, FRONT_TOP, WIDTH, BOTTOM - FRONT_TOP), note)
    sheet.add(shape(FRONT.area(BOTTOM), sheet.linear(346, BOTTOM, (0, "#ffffff"), (0.25, "#f3f8fc"), (1, "#dfebf6"))),
              stroke(FRONT.path(0.6), "#bdd6e8", 1.6, 0.8), stroke(FRONT.path(2.8), "#ffffff", 3))
    for base, phase in [(404, 0.8), (462, 2.6), (520, 4.1)]:
        step = Profile(base, (2, 9, phase), (3, 7, phase * 2), (7, 3, phase * 3))
        sheet.add(shape(step.area(BOTTOM), sheet.linear(base - 12, base + 50, (0, "#d3e4f2", 0.75), (1, "#d3e4f2", 0))),
                  stroke(step.path(-1), "#ffffff", 2, 0.7))
    drifts(sheet, FRONT, (14, 200), 7, 46)
    for x, dy, r in [(300, 24, 26), (336, 26, 14), (960, 28, 18), (1500, 24, 24), (1466, 27, 13), (1890, 30, 16)]:
        sheet.add(stone(x, FRONT(x) + dy, r))
    for x, size in FRONT_STRAW:
        sheet.add(oval(x, FRONT(x) + 17, size * 0.7, size * 0.14, SHADE))
    sparkles(sheet, FRONT, (10, 190), 9, 130)
    return sheet


def pine_trunk(sheet):
    bark = sheet.linear(0, 0, (0, "#c0926f"), (0.45, "#a4775d"), (1, "#7d5a55"), x0=-13, x1=14)
    body = "M-16 0C-11 -6 -10 -20 -9 -88H9C10 -20 12 -6 18 0Z"
    sheet.add(shape(body, "#7d5a55", ' stroke="#7d5a55" stroke-width="2" stroke-linejoin="round"'), shape(body, bark))
    for d, tone in [("M-6 -4V-60", "#d7ab84"), ("M0 -8V-56", "#86605a"), ("M6 -6V-60", "#75524f"), ("M-3 -26v-9M3 -38v-9", "#75524f")]:
        sheet.add(stroke(d, tone, 1.8, 0.7))
    sheet.add(shape(blob([(-34, 0), (-22, -7), (-8, -6), (4, -8), (18, -7), (34, 0), (0, 3)]), "#ffffff"),
              shape(blob([(-26, 0), (-10, -2), (12, -2), (28, 0), (0, 2)]), SHADE, ' fill-opacity="0.7"'))


def living_fir(rig):
    """L'abete: il tronco, sette palchi di rami che si alzano e si abbassano uno per uno, la stella che brilla.

    Ogni ramo è uno spicchio del palco: il verde con gli aghi sotto, il cuscino di neve sopra.
    """
    rig.kind("FIR")
    rig.piece(rig.drawn(pine_trunk), (-36, -90, 36, 5), (0, 0))
    dice = random.Random(70)
    dark, green, shade, snow = NEAR
    height, half, tiers, foot = 296, 108, 7, -24
    for tier in range(tiers):
        t = tier / tiers
        low = -height * (0.03 + 0.8 * t)
        high = -height if tier == tiers - 1 else low - height * (0.3 - 0.08 * t)
        reach = half * (1 - 0.8 * t)
        count = max(3, round(7 * (1 - 0.5 * t)))
        top = (dice.uniform(-0.04, 0.04) * reach if tier < tiers - 1 else 0, high + foot)
        step = 2 * reach / count
        # Prima i rami di fuori, poi quelli verso chi guarda.
        for index in sorted(range(count), key=lambda index: -abs(2 * index / (count - 1) - 1)):
            side = 2 * index / (count - 1) - 1
            tip = (side * reach * dice.uniform(0.95, 1.03),
                   low - (low - high) * (0.3 * side * side + dice.uniform(-0.03, 0.05)) + foot)
            markup, box = fir_bough(top, tip, step, NEAR, dice)
            phase = 0.08 * tier + 0.23 * side + dice.uniform(-0.1, 0.1)
            bough_index = rig.piece(markup, box, top, sways(0.026 + 0.018 * abs(side), dice.uniform(0.26, 0.38), phase, 0.03))
            # Ogni tanto un ramo si scrolla: un pugno di neve cade e si disfa.
            if tier < 5 and index in (0, count - 1) and (tier + index) % 2 == 0:
                x, y = top[0] + (tip[0] - top[0]) * 0.8, top[1] + (tip[1] - top[1]) * 0.8
                for crumb, (dx, dy, r) in enumerate([(0, 0, 4.2), (-4, -3, 2.6), (3, -5, 3), (0, -9, 1.8), (-2, -13, 1.3)]):
                    rig.piece(oval(x + dx, y + dy, r, r, "#ffffff"), around([(x + dx, y + dy)], r + 1), (x + dx, y + dy),
                              falls(3 + 1.6 * dx, 62 - 4 * crumb, 13 + 2 * tier, 0.37 * tier + 0.5 * (index > 0) - 0.006 * crumb, 0.11, grow=(1.0, 0.7)))
    glow = rig.sheet.radial((0, "#fff2b0", 0.8), (1, "#ffe07a", 0))
    gold = rig.sheet.radial((0, "#fff0a8"), (0.6, "#ffd862"), (1, "#f0b440"), at=(0.42, 0.36), radius=0.65)

    def star(r):
        return things.quad(*(
            ((r if index % 2 == 0 else r * 0.47) * math.sin(math.pi * index / 5),
             -326 - (r if index % 2 == 0 else r * 0.47) * math.cos(math.pi * index / 5)) for index in range(10)))

    rig.piece(oval(0, -326, 40, 40, glow), around([(0, -326)], 41), (0, -326), glimmers(0.23, 0.0))
    rig.piece(shape(star(18), "#d99a3c", ' stroke="#d99a3c" stroke-width="3" stroke-linejoin="round"')
              + shape(star(17), gold, ' stroke="#ffd862" stroke-width="1.4" stroke-linejoin="round"'),
              around([(0, -326)], 22), (0, -310), sways(0.05, 0.31, 0.4, 0.03))
    ray = "M0 -344Q1.5 -327.5 18 -326Q1.5 -324.5 0 -308Q-1.5 -324.5 -18 -326Q-1.5 -327.5 0 -344Z"
    rig.piece(f'<g transform="translate(-5 -5)">{shape(ray, "#ffffff")}</g>', around([(-5, -331)], 19), (-5, -331), glimmers(0.31, 0.3))


def fir_bough(top, tip, step, tones, dice):
    """Uno spicchio di palco, dalla cima `top` alla punta `tip`: largo `step` in fondo, e il suo riquadro."""
    dark, green, shade, snow = tones
    (tx, ty), (x, y) = top, tip
    length = math.hypot(x - tx, y - ty)
    ux, uy = (x - tx) / length, (y - ty) / length
    nx, ny = -uy, ux
    at = lambda along, aside: (tx + ux * length * along + nx * step * aside, ty + uy * length * along + ny * step * aside)

    def wedge(end, wide, drop):
        """Il verde: esce da sotto la neve, si allarga, poi si stringe in tre punte."""
        ring = [at(0.5, 0), at(0.56, -wide * 0.42), at(0.8 * end, -wide * 0.66), at(0.83 * end, -wide * 0.34),
                at(0.95 * end, -wide * 0.36), at(0.91 * end, -wide * 0.12), at(end, 0), at(0.91 * end, wide * 0.12),
                at(0.95 * end, wide * 0.36), at(0.83 * end, wide * 0.34), at(0.8 * end, wide * 0.66),
                at(0.56, wide * 0.42)]
        return "M" + "L".join(points([(px, py + drop)]) for px, py in ring) + "Z"

    def pillow(end, wide, lift):
        """La neve: uno spicchio che finisce in tre lobi tondi."""
        ring = [at(0.0, -0.05), at(0.4, -wide * 0.36), at(0.72 * end, -wide * 0.56), at(0.86 * end, -wide * 0.46), at(0.86 * end, -wide * 0.2),
                at(0.95 * end, -wide * 0.14), at(end, 0.0), at(0.95 * end, wide * 0.15), at(0.85 * end, wide * 0.2),
                at(0.87 * end, wide * 0.44), at(0.73 * end, wide * 0.56), at(0.4, wide * 0.36), at(0.0, 0.05)]
        return blob([(px, py - lift) for px, py in ring])

    round_edge = f' stroke-width="{step * 0.08:.1f}" stroke-linejoin="round"'
    parts = [shape(wedge(1.0, 1.05, step * 0.13), dark, f' stroke="{dark}"{round_edge}'),
             shape(wedge(1.0, 1.0, 0), green, f' stroke="{green}"{round_edge}')]
    # Gli aghi: trattini scuri e chiari che escono dalla neve.
    for aside in (-0.42, -0.24, -0.08, 0.08, 0.24, 0.42):
        a, b = at(0.74, aside * 0.9), at(0.93 - abs(aside) * 0.16 + dice.uniform(-0.02, 0.02), aside)
        parts.append(stroke(f"M{points([a])}L{points([b])}", dark if int(aside * 50) % 2 else "#7fb5a6", step * 0.045, 0.8))
    parts += [shape(pillow(0.84, 1.02, -step * 0.05), shade), shape(pillow(0.8, 0.94, step * 0.05), snow)]
    # Le pieghe azzurrine della neve.
    for aside, start, stop in ((-0.2, 0.3, 0.56), (0.17, 0.36, 0.62)):
        parts.append(stroke(f"M{points([at(start, aside * 0.7)])}L{points([at(stop, aside)])}", shade, step * 0.06, 0.8))
    box = around([at(0, -0.1), at(0, 0.1), at(0.8, -0.72), at(0.8, 0.72), at(1, 0.4), at(1, -0.4), (x, y)], step * 0.18 + 2)
    return "".join(parts), box


def living(rig):
    """I ciuffi secchi che bucano la neve e la sciarpa dei pupazzi."""
    for index, seed in enumerate((110, 522, 1690)):
        rig.kind(f"STRAW_{index}")
        living_straw(rig, 0, 0, 22, seed)
    rig.kind("SCARF")
    # Due capi corti che svolazzano, in due pezzi: il primo regge la frangia.
    for index, (lean, tone, stripe) in enumerate([(0.3, "#b9656d", "#e3a5a4"), (0.16, "#c9757c", "#eeb6b2")]):
        x = 7 - 3 * index
        upper = rig.piece(shape(f"M{x - 3} -28Q{x - 2} -20 {x - 3.4} -16L{x + 3.4} -15.4Q{x + 3.4} -22 {x + 3} -28.6Z", tone)
                          + stroke(f"M{x - 2.8} -21.5L{x + 3} -21", stripe, 1.5, 0.9),
                          (x - 5, -30, x + 5, -14), (x, -28), sways(0.13, 0.6, 0.2 * index, lean))
        fringe = "".join(stroke(f"M{x + dx} -10.5v3", tone, 1.3) for dx in (-2.6, 0, 2.6))
        rig.piece(shape(f"M{x - 3.4} -16.8Q{x - 3} -13 {x - 3.8} -10L{x + 3.6} -10Q{x + 3.8} -13 {x + 3.4} -16.4Z", tone)
                  + stroke(f"M{x - 3.2} -13.4L{x + 3.2} -13", stripe, 1.5, 0.9) + fringe,
                  (x - 5.5, -18, x + 5.5, -6), (x, -16), sways(0.2, 0.6, 0.2 * index - 0.16, lean), upper)


def living_front(rig):
    """I rametti sfocati del primo piano."""
    rig.kind("NEAR_BOUGHS")
    tones = ("#3f6f78", "#527f86", "#bcd4e6", "#f3f9fd")
    for index, side in enumerate((-0.95, 0.95, -0.6, 0.6, -0.25, 0.28)):
        root, dx, dy = (side * 20, 4), side * 78, -(82 - 46 * abs(side))
        rig.piece(bough(*root, dx, dy, 30, tones), around([root, (root[0] + dx, root[1] + dy)], 18), root,
                  sways(0.03, 0.3 + 0.03 * index, index * 0.29, 0.06))
    rig.piece(oval(0, 2, 70, 15, "#f3f9fd"), (-71, -14, 71, 18), (0, 2))


def front(note):
    """Il piano del primo piano: la neve bassa da cui spuntano i rametti, che sono a parte."""
    sheet = Sheet((0, 0, WIDTH, 96), note)
    for x, size in NEAR_BOUGHS:
        sheet.add(oval(x, 99, 104 * size, 11 * size, "#dfebf5", 0.9))
    return sheet
