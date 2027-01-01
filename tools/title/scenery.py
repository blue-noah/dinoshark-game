"""Il fondale del titolo, dal quadro di PixelLab: il cielo dell'alba, le nuvole, le colline con il faro,
il mare che luccica, il prato sulla scogliera, la spiaggia e le piante davanti."""

import math
import random

from beach import palms
from rig import around, sways
from beach.kit import Sheet, blade, blob, num, oval, points, shape, spline, stroke
from beach.sky import cloud

HALF = 704
WIDE = 2 * HALF


def sky(note):
    sheet = Sheet((0, 0, 8, 320), note)
    air = sheet.linear(0, 320, (0, "#0a5fb4"), (0.12, "#0c78c4"), (0.32, "#10a6cf"), (0.5, "#45c3c9"),
                       (0.66, "#a9d3b4"), (0.78, "#f3cfa4"), (0.9, "#ffb796"), (1, "#ff9f8e"))
    sheet.add(f'<rect width="8" height="320" fill="{air}"/>')
    return sheet


def rays(note):
    """I raggi del sole: spicchi che si spengono lontano dal centro."""
    sheet = Sheet((0, 0, 512, 512), note)
    sheet.defs.append(f'<radialGradient id="raggi" gradientUnits="userSpaceOnUse" cx="256" cy="256" r="256">'
                      '<stop offset="0" stop-color="#fff7cf" stop-opacity=".75"/>'
                      '<stop offset=".5" stop-color="#fff3c0" stop-opacity=".3"/>'
                      '<stop offset="1" stop-color="#fff3c0" stop-opacity="0"/></radialGradient>')
    for index in range(14):
        turn, half = 2 * math.pi * index / 14, 0.085 + 0.045 * (index % 3)
        a, b = ((256 + 256 * math.cos(turn + side), 256 + 256 * math.sin(turn + side)) for side in (-half, half))
        sheet.add(shape(f"M256 256L{points([a, b])}Z", "url(#raggi)"))
    return sheet


def dawn_balls(sheet):
    def ball(rim):
        return sheet.radial((0, "#fff6e6"), (0.42, "#ffe9d6"), (0.75, "#ffd0c8"), (1, rim), at=(0.4, 0.28),
                            radius=0.8)

    glow = sheet.radial((0, "#ffffff", 0.75), (1, "#ffffff", 0))
    return ball("#f3b4c4"), ball("#e9acca"), glow


def big_cloud(note):
    """Il cumulo dell'alba, alto a sinistra: a destra lo stesso, girato."""
    sheet = Sheet((0, 0, 560, 330), note)
    puffs = [(96, 86, 62), (150, 116, 56), (40, 130, 60), (204, 156, 52), (110, 168, 60), (258, 196, 48),
             (30, 214, 62), (170, 214, 58), (308, 226, 46), (232, 240, 54), (100, 256, 60), (356, 252, 40),
             (296, 262, 50), (404, 272, 34), (350, 280, 40), (448, 286, 26), (400, 294, 28), (180, 272, 52),
             (486, 300, 17), (440, 302, 20), (520, 307, 11), (478, 309, 12)]
    cloud(sheet, dawn_balls(sheet), 318, puffs, 5)
    return sheet


def small_cloud(note):
    sheet = Sheet((0, 0, 200, 110), note)
    puffs = [(78, 48, 32), (116, 60, 28), (48, 68, 24), (92, 72, 28), (144, 76, 20), (30, 82, 14), (166, 86, 11)]
    cloud(sheet, dawn_balls(sheet), 96, puffs, 9)
    return sheet


def logo_cloud(note):
    """La nuvoletta bianca ai piedi dell'arcobaleno, a sinistra."""
    sheet = Sheet((0, 0, 300, 230), note)

    def ball(rim):
        return sheet.radial((0, "#ffffff"), (0.6, "#ffffff"), (0.85, "#e6f6ff"), (1, rim), at=(0.4, 0.3), radius=0.78)

    glow = sheet.radial((0, "#ffffff", 0.9), (1, "#ffffff", 0))
    puffs = [(104, 74, 58), (176, 104, 48), (52, 122, 46), (124, 142, 54), (222, 146, 38), (186, 166, 40),
             (74, 168, 40), (258, 172, 22), (30, 164, 24)]
    cloud(sheet, (ball("#bfe0f8"), ball("#e0ccf4"), glow), 208, puffs, 3)
    return sheet


def hills(note):
    """Le colline ai lati dell'orizzonte: a destra il faro sugli scogli."""
    sheet = Sheet((0, 0, WIDE, 150), note)
    far = sheet.linear(30, 150, (0, "#9cc8c6"), (1, "#7fb3b8"))
    near = sheet.linear(10, 150, (0, "#8cc288"), (0.6, "#5f9f8a"), (1, "#4a8784"))
    fold = sheet.linear(10, 150, (0, "#4b8c86", 0.7), (1, "#3f7a7c", 0.15))
    glow = sheet.linear(0, 120, (0, "#d6eaa0", 0.9), (1, "#d6eaa0", 0))

    def ridge(tops, fill):
        line = spline(tops)
        sheet.add(shape(f"M{points(tops[:1])}{line}V152H{num(tops[0][0])}Z", fill))

    ridge([(300, 150), (380, 112), (460, 92), (540, 104), (620, 132), (672, 150)], far)
    ridge([(-20, 40), (90, 22), (190, 40), (280, 62), (360, 82), (440, 118), (520, 150)], near)
    ridge([(1120, 150), (1180, 126), (1250, 104), (1330, 62), (1430, 26)], far)
    ridge([(872, 150), (940, 122), (1030, 98), (1120, 86), (1220, 54), (1320, 40), (1430, 30)], near)
    for x, y, dx, dy in [(90, 26, 70, 90), (190, 44, 80, 70), (280, 66, 90, 60), (20, 40, 60, 100), (150, 34, -40, 90),
                         (1120, 90, -60, 50), (1220, 58, -80, 70), (1320, 44, -70, 90), (1290, 46, 50, 90)]:
        sheet.add(shape(f"M{x} {y}Q{x + dx * .2} {y + dy * .6} {x + dx} {y + dy}Q{x + dx * .7} {y + dy * .4} {x} {y}Z",
                        fold))
    sheet.add(stroke(f"M-20 42{spline([(-20, 42), (90, 24), (190, 42), (280, 64), (360, 84)])}", glow, 5),
              stroke(f"M1030 100{spline([(1030, 100), (1120, 88), (1220, 56), (1320, 42), (1430, 32)])}", glow, 5))
    # Gli scogli e la spiaggetta ai piedi della collina.
    sheet.add(shape("M860 150Q930 134 1010 138T1180 142T1430 138V152H860Z", "#e8cdb8"))
    rock = sheet.linear(122, 150, (0, "#c98f6c"), (1, "#7c4a4a"))
    for x, w in ((908, 40), (944, 50), (1000, 44), (1060, 34)):
        sheet.add(shape(f"M{x} 150L{x + w * .2} 134L{x + w * .55} 128L{x + w * .8} 138L{x + w} 150Z", rock))
    # Il faro, a strisce rosse e bianche.
    sheet.add('<g transform="translate(-122 42)">')
    white = sheet.linear(0, 0, (0, "#ffffff"), (0.6, "#f4e8ee"), (1, "#c3aec6"), x0=1070, x1=1102)
    red = sheet.linear(0, 0, (0, "#ff7a72"), (0.6, "#e2434e"), (1, "#a62a48"), x0=1070, x1=1102)
    tower = [(1073, 98), (1077, 30), (1095, 30), (1099, 98)]
    sheet.add(stroke(f"M{points(tower)}Z", "#5a2c50", 4), shape(f"M{points(tower)}Z", white))
    for top in (42, 64, 86):
        inset = (98 - top) / 68 * 4
        sheet.add(shape(f"M{num(1073 + inset)} {top}H{num(1099 - inset)}L{num(1099.6 - inset)} {top + 11}"
                        f"H{num(1072.4 + inset)}Z", red))
    sheet.add('<rect x="1072" y="26" width="28" height="5" rx="2" fill="#5a2c50"/>'
              '<rect x="1079" y="13" width="14" height="13" fill="#fff3a6" stroke="#5a2c50" stroke-width="2.4"/>',
              shape("M1075 14Q1086 -4 1097 14Z", red), stroke("M1075 14Q1086 -4 1097 14Z", "#5a2c50", 2.2))
    sheet.add("</g>")
    return sheet


def sea(note):
    """Il mare turchese, più scuro ai lati e d'argento in mezzo, sotto la luce."""
    sheet = Sheet((0, 0, WIDE, 300), note)
    water = sheet.linear(0, 300, (0, "#0fa8d4"), (0.3, "#08b6d8"), (0.6, "#22c6de"), (1, "#7fe6ea"))
    sheet.add(f'<rect width="{WIDE}" height="300" fill="{water}"/>')
    dice = random.Random(17)
    deep = sheet.radial((0, "#0a74b8", 0.75), (0.6, "#0a7cbc", 0.4), (1, "#0a7cbc", 0))
    pale = sheet.radial((0, "#b8fbf6", 0.8), (0.6, "#8df1ee", 0.4), (1, "#8df1ee", 0))
    white = sheet.radial((0, "#ffffff", 1), (0.6, "#ffffff", 0.8), (1, "#ffffff", 0))
    for index in range(210):
        y = 6 + 190 * dice.random() ** 1.5
        side = dice.choice((-1, 1))
        x = HALF + side * (240 + 460 * dice.random())
        rx = 26 + y * dice.uniform(0.15, 0.45)
        sheet.add(oval(x, y, rx, 1.4 + y * 0.018, deep if index % 3 else pale, 0.8))
    sheet.add(oval(HALF, 40, 330, 90, pale, 0.75))
    for _ in range(190):
        y = 4 + 150 * dice.random() ** 1.3
        x = dice.gauss(HALF, 70 + y * 0.75)
        rx = 7 + 22 * dice.random() + y * 0.12
        sheet.add(oval(x, y, rx, 1.1 + y * 0.012, white, round(dice.uniform(0.45, 1), 2)))
    sheet.add(f'<rect width="{WIDE}" height="3" fill="#c9fbf6"/>')
    return sheet


def waves(note):
    """Le creste delle onde vicine, su un foglio a parte: vanno avanti e indietro."""
    sheet = Sheet((0, 0, WIDE, 130), note)
    shade = sheet.linear(0, 130, (0, "#0786bf", 0.65), (1, "#0a96c8", 0.3))
    for x, y, size in [(150, 24, 60), (330, 52, 74), (560, 34, 40), (800, 62, 60), (950, 40, 86), (1180, 22, 58),
                       (1290, 66, 80), (60, 84, 70), (470, 92, 60), (690, 98, 50), (1080, 88, 70)]:
        top = [(x - size, y + 7), (x - size * .55, y - 3), (x - size * .2, y + 3), (x + size * .15, y - 7),
               (x + size * .5, y + 1), (x + size, y + 6)]
        low = [(px, py + 5 + 4 * math.sin(i)) for i, (px, py) in enumerate(reversed(top[1:-1]))]
        ring = f"M{points(top[:1])}{spline(top)}{spline([top[-1], *low, top[0]])}Z"
        sheet.add(f'<g transform="translate(6 7)">{shape(ring, shade)}</g>', shape(ring, "#f6ffff"),
                  stroke(f"M{num(x - size * .7)} {y + 13}q{num(size * .4)} 5 {num(size * .9)} 0", "#c4f8f8", 2.2, 0.8))
    return sheet


def boat(note):
    sheet = Sheet((0, 0, 110, 120), note)
    hull = sheet.linear(88, 108, (0, "#d98a52"), (0.4, "#a8562f"), (1, "#6f2f2a"))
    sail = sheet.linear(0, 0, (0, "#ffffff"), (0.7, "#fff1dc"), (1, "#f2cfc0"), x0=16, x1=56)
    jib = sheet.linear(0, 0, (0, "#e9f4ff"), (1, "#a9c4e6"), x0=60, x1=98)
    ink = "#4a2348"
    sheet.add(stroke("M57 6V90", ink, 6), stroke("M57 6V90", "#c98a5a", 2.6))
    for d, fill in (("M52 12Q22 46 12 82Q34 88 52 82Z", sail), ("M62 20Q90 54 98 82Q80 86 62 82Z", jib)):
        sheet.add(shape(d, fill, f' stroke="{ink}" stroke-width="3.4" stroke-linejoin="round"'))
    sheet.add(stroke("M46 30Q26 56 20 76", "#ffffff", 2.4, 0.9), stroke("M36 60Q44 63 52 61", "#e8b9b4", 1.6, 0.8))
    sheet.add(shape("M57 6L76 11L57 17Z", "#ff5c66", f' stroke="{ink}" stroke-width="2"'))
    sheet.add(shape("M6 90H104Q100 108 84 110H28Q12 108 6 90Z", hull, f' stroke="{ink}" stroke-width="3.4"'),
              stroke("M12 94H98", "#ffd9a0", 2.6, 0.9),
              stroke("M2 113Q14 108 26 113T52 113T78 113T108 112", "#ffffff", 3.6, 0.95))
    return sheet


def flower(x, y, size, petals, heart, turn=0.0):
    out = []
    for index in range(5):
        a = turn + 2 * math.pi * index / 5
        out.append(oval(x + math.cos(a) * size * .62, y + math.sin(a) * size * .56, size * .5, size * .46, petals))
    return (f'<g stroke="#5c1f3e" stroke-width="{num(size * .22)}">{"".join(out)}</g>{"".join(out)}'
            + oval(x - size * .15, y - size * .5, size * .3, size * .2, "#ffffff", 0.45)
            + oval(x, y, size * .36, size * .34, heart))


def shell(x, y, size, light, dark):
    ribs = "".join(stroke(f"M{num(x)} {num(y + size * .5)}L{num(x + size * k)} {num(y - size * .35 + abs(k) * size * .3)}",
                          dark, 1.3, 0.7) for k in (-.5, -.2, .15, .45))
    return (shape(f"M{num(x)} {num(y + size * .6)}Q{num(x - size)} {num(y + size * .3)} {num(x - size * .7)} {num(y - size * .3)}"
                  f"Q{num(x)} {num(y - size)} {num(x + size * .7)} {num(y - size * .3)}Q{num(x + size)} {num(y + size * .3)} {num(x)} {num(y + size * .6)}Z",
                  light, ' stroke="#5c3140" stroke-width="2.4"') + ribs)


GRASS_END = 996


def ground(note):
    """Il prato sulla scogliera e, a destra, la spiaggia con la schiuma. L'erba comincia 30 unità
    sotto il bordo del foglio: sopra spuntano i ciuffi."""
    sheet = Sheet((0, 0, WIDE, 230), note)
    dice = random.Random(41)
    # La spiaggia: sabbia bagnata, asciutta, e la schiuma sull'acqua bassa.
    shallow = sheet.linear(40, 170, (0, "#8df0ee", 0), (0.5, "#a5f4f0", 0.8), (1, "#d8fffa", 0.95))
    dry = sheet.linear(110, 230, (0, "#ffe39c"), (0.5, "#fdd383"), (1, "#f0b468"))
    shore = [(930, 196), (1000, 176), (1080, 166), (1140, 142), (1220, 132), (1300, 116), (1420, 104)]

    def bank(shift):
        line = [(x, y + shift) for x, y in shore]
        return f"M{points(line[:1])}{spline(line)}V232H930Z"

    sheet.add(shape(bank(-74), shallow))
    for shift, width, opacity in ((-62, 2.4, 0.5), (-46, 3, 0.7), (-30, 3.4, 0.8), (-19, 2.4, 0.6)):
        line = [(x, y + shift + 5 * math.sin(x / 23 + shift)) for x, y in shore]
        fine = [(a[0] + (b[0] - a[0]) * k / 3, a[1] + (b[1] - a[1]) * k / 3 + 4 * math.sin(a[0] + 2.1 * k + shift))
                for a, b in zip(line, line[1:]) for k in range(3)]
        sheet.add(stroke(f"M{points(fine[:1])}{spline(fine)}", "#ffffff", width, opacity))
    sheet.add(shape(bank(-9), "#ffffff"), shape(bank(0), "#d9975c"), shape(bank(10), "#f1b46a"), shape(bank(22), dry))
    for _ in range(90):
        x, y = dice.uniform(960, WIDE), dice.uniform(150, 228)
        if y > 208 - (x - 930) * .18:
            sheet.add(oval(x, y, 2.2, 1.1, dice.choice(("#e8a860", "#fff0bc")), 0.8))
    sheet.add(shell(1112, 212, 13, "#8fd0ff", "#3f7ec0"), shell(1292, 168, 12, "#ffd9e2", "#d9869a"))
    star = [(1196 + (20 if i % 2 == 0 else 9) * math.sin(i * math.pi / 5),
             196 - (17 if i % 2 == 0 else 8) * math.cos(i * math.pi / 5)) for i in range(10)]
    sheet.add(f'<path d="M{points(star[:1])}L{points(star[1:])}Z" fill="#ff8b7e" stroke="#8c2f4c" stroke-width="6" '
              'stroke-linejoin="round" paint-order="stroke"/>',
              *(oval(1196 + 9 * math.sin(i * 2 * math.pi / 5), 196 - 8 * math.cos(i * 2 * math.pi / 5), 1.8, 1.8, "#ffe0c8")
                for i in range(5)))
    # La parete: terra scura con i massi in luce.
    rock = sheet.linear(110, 230, (0, "#5a2b2c"), (0.4, "#7a4330"), (1, "#5d2f2c"))
    edge = [(GRASS_END - 6, 96), (980, 130), (966, 160), (972, 186), (950, 232)]
    sheet.add(shape(f"M-10 100H{GRASS_END - 6}L{points(edge)}H-10Z", rock, ' stroke="#2c1220" stroke-width="6"'))
    warm = sheet.linear(110, 230, (0, "#a8683c"), (0.35, "#c98a50"), (1, "#7d4630"))
    cool = sheet.linear(110, 230, (0, "#8a4f34"), (0.4, "#9d5f3c"), (1, "#66352e"))
    for index in range(34):
        x = 8 + index * 29 + dice.uniform(-7, 7)
        y, w, h = 138 + (index * 37) % 70, dice.uniform(17, 27), dice.uniform(20, 34)
        if x > 940:
            continue
        ring = [(x - w * .8, y + h * .5), (x - w * .7, y - h * .5), (x, y - h * .8), (x + w * .8, y - h * .4),
                (x + w * .75, y + h * .6), (x, y + h * .8)]
        sheet.add(shape(blob(ring), warm if index % 3 else cool, ' stroke="#3d1a20" stroke-width="3"'),
                  stroke(f"M{num(x - w * .45)} {num(y - h * .3)}Q{num(x - w * .1)} {num(y - h * .62)} {num(x + w * .4)} {num(y - h * .36)}",
                         "#eeb878", 3, 0.75))
    for x in (120, 330, 560, 840):
        root = f"M{x} 106q14 30 -6 52t18 50"
        sheet.add(stroke(root, "#2c1220", 8), stroke(root, "#8b5236", 4))
    # Il prato: più chiaro in mezzo, poi la frangia di fili che pende sulla parete.
    lawn = sheet.linear(26, 130, (0, "#7ccb3c"), (0.2, "#97da46"), (0.6, "#8ad240"), (1, "#4fa43a"))
    top = [(-10, 34), (180, 31), (420, 29), (700, 30), (900, 30), (960, 36), (990, 52), (GRASS_END, 78)]
    sheet.add(shape(f"M{points(top[:1])}{spline(top)}Q998 104 976 112H-10Z", lawn, ' stroke="#173f34" stroke-width="5"'))
    side = sheet.radial((0, "#2f8a45", 0.8), (1, "#2f8a45", 0))
    sheet.add(oval(120, 84, 300, 60, side), oval(960, 84, 90, 50, side, 0.8))
    glow = sheet.radial((0, "#c5f56a", 0.8), (1, "#c5f56a", 0))
    sheet.add(oval(600, 62, 320, 26, glow))
    for x in range(-4, GRASS_END - 8, 5):
        lift = 30 + (4 if x < 200 else 0) + max(0, x - 900) ** 2 / 400
        size = dice.uniform(6, 13)
        sheet.add(blade(x, lift + 4, dice.uniform(-4, 4), -size, 5, 1, dice.choice(("#4fa03a", "#6cbc3e", "#a6e052"))))
    for row, (y, long, tones) in enumerate([(104, 30, ("#145544", "#1b6447")), (98, 27, ("#25834a", "#1f7446")),
                                          (90, 24, ("#3a9c42", "#2f8f45")), (80, 20, ("#5bb540", "#4aa83f")),
                                          (70, 16, ("#7dca44", "#6bc040"))]):
        for x in range(-6 + 3 * row, GRASS_END - 6 - row * 3, 7):
            bend = (x - 500) / 500
            sheet.add(blade(x, y + dice.uniform(-5, 5), 7 * bend + dice.uniform(-4, 4), long * dice.uniform(0.7, 1.15),
                            8, 1.5, dice.choice(tones)))
    for _ in range(46):
        x, y = dice.uniform(260, 950), dice.uniform(44, 72)
        sheet.add(blade(x, y, -3, -7, 3.4, 0, "#5fb53c"), blade(x + 3, y, 3, -8, 3.4, 0, "#b8ec5e"))
    for x, y, light, dark in [(438, 46, "#ffe2b8", "#d08a5c"), (448, 88, "#ffb7a0", "#c25a54"), (838, 50, "#9fd4ff", "#3f7ec0"),
                              (850, 86, "#ff9a8c", "#a83c50")]:
        sheet.add(shell(x, y, 11, light, dark))
    blooms = [("#ff6f86", "#ffe06a"), ("#ffffff", "#ffc83c"), ("#ffa04e", "#fff09a"), ("#e58bff", "#fff09a")]
    for index, (x, y) in enumerate([(300, 56), (332, 78), (356, 50), (276, 84), (384, 70), (240, 62), (316, 98), (366, 94),
                                    (212, 88), (180, 56), (920, 60), (898, 82), (944, 84), (130, 74), (70, 60), (90, 94)]):
        sheet.add(flower(x, y, 9 + index % 3 * 2, *blooms[index % 4], turn=index * 0.7))
    return sheet


JUNGLE = [
    ("#0c3f3c", "#1a6a48", "#267f4a", "#44a045", "#8fd05a"),
    ("#0e4640", "#238048", "#36983f", "#62bb48", "#b4e56c"),
    ("#104c40", "#2e9148", "#48ab42", "#80d04c", "#d2f588"),
]


def palm(rig):
    """La chioma di palma del quadro: le fronde di quelle della spiaggia, con i verdi del mattino."""
    kept, palms.TONES = palms.TONES, JUNGLE
    rig.kind("TITLE_PALM")
    palms.living_crown(rig, 0, 0)
    palms.TONES = kept


def fern(rig):
    """Il cespuglio di felci dell'angolo in basso a sinistra; a destra lo stesso, girato."""
    kept, palms.TONES = palms.TONES, JUNGLE
    rig.kind("TITLE_FERN")
    for index, (x, y, curve, width, depth) in enumerate([
        (30, 250, [(0, 0), (-6, -90), (20, -170), (84, -214)], 34, 0),
        (70, 262, [(0, 0), (10, -80), (60, -150), (150, -160)], 34, 0),
        (10, 262, [(0, 0), (30, -70), (90, -110), (180, -90)], 38, 1),
        (120, 266, [(0, 0), (20, -60), (70, -100), (150, -86)], 32, 1),
        (40, 270, [(0, 0), (60, -50), (140, -56), (220, -10)], 36, 2),
        (150, 268, [(0, 0), (30, -40), (80, -56), (140, -20)], 28, 2),
    ]):
        # La base del cespuglio è al centro del bordo in basso del vecchio foglio, largo 330 e alto 260.
        moved = [(x + px - 165, y + py - 260) for px, py in curve]
        palms.living_frond(rig, moved, width, depth, index * 0.29, limp=0.7)
    palms.TONES = kept
    # Una spiga rossa, come nel quadro.
    spike = ""
    for index in range(9):
        y = 196 - index * 15
        size = 27 - index * 1.9
        for side in (-1, 1):
            spike += shape(f"M{58 + index} {y}Q{num(58 + index + side * size)} {num(y - 2)} {num(58 + index + side * size * .9)} {num(y - size)}"
                           f"Q{num(58 + index + side * 3)} {num(y - size * .7)} {58 + index} {y}Z",
                           "#ff6c6c" if side < 0 else "#d83a5c", ' stroke="#8c1f40" stroke-width="1.6"')
    moved = f'<g transform="translate(-165 -260)">{spike}</g>'
    rig.piece(moved, (-138, -210, -74, -60), (-107, -40), sways(0.02, 0.3, 0.2, 0.03))
    for turn, (x, y, r, petal, heart, tilt) in enumerate([
        (190, 190, 15, "#ffb05a", "#fff3a0", 0), (232, 226, 13, "#ff7d96", "#ffe06a", 0.5),
        (120, 222, 13, "#ffffff", "#ffc83c", 0.9)]):
        x, y = x - 165, y - 260
        rig.piece(flower(x, y, r, petal, heart, tilt), around([(x, y)], r * 2), (x, y + 2.5 * r),
                  sways(0.07, 0.42, turn * 0.31, 0.08))


def sparkle(note):
    """Un luccichio a quattro punte."""
    sheet = Sheet((0, 0, 64, 64), note)
    glow = sheet.radial((0, "#ffffff", 0.9), (0.4, "#e8ffff", 0.35), (1, "#d8ffff", 0))
    sheet.add(oval(32, 32, 30, 30, glow), shape("M32 2Q34 30 62 32Q34 34 32 62Q30 34 2 32Q30 30 32 2Z", "#ffffff"))
    return sheet
