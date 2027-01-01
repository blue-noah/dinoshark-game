"""La spiaggia: le dune con la schiuma sulla riva, i ciuffi, le conchiglie, la stella marina."""

import math
import random

from rig import around, sways

from .kit import WIDTH, Profile, Sheet, blade, blob, num, oval, points, shape, stroke

# Le dune si misurano sul piano intero, alto 576: i disegni ne tengono solo la parte che si vede.
BOTTOM = 576
BACK_TOP, FRONT_TOP = 224, 272
# La riva scende e risale piano, come nel quadro; la duna davanti le va incontro a tempo suo.
BACK = Profile(300, (2, 12, 0.6), (3, 5, 2.4), (5, 2, 1.0))
FRONT = Profile(347, (2, 7, 3.4), (3, 6, 0.4), (7, 1.5, 2.0))
# Dove poggiano le palme: gli stessi numeri di `BEACH_GROVE` in trees.rs (x, y, grandezza).
PALMS = [(300, 336, 1.0), (372, 344, 0.78), (1180, 334, 0.92), (1720, 340, 0.85)]


# I ciuffi delle due dune e del primo piano: dove stanno e quanto sono grandi (e quanto pendono).
BACK_GRASS = [(120, 26), (560, 30), (830, 24), (980, 30), (1430, 28), (1560, 24), (1930, 30)]
FRONT_GRASS = [(70, 36), (640, 34), (905, 30), (1330, 38), (1590, 32), (1985, 34)]
NEAR_GRASS = [(120, 84, -0.1), (182, 58, 0.18), (640, 66, 0.1), (1150, 86, 0.08), (1088, 56, -0.2), (1690, 70, -0.08),
              (1746, 48, 0.2)]
DEEP_GRASS = ("#35624f", "#447556", "#5a8a5c")


def living_grass(rig, x, y, size, seed, lean=0.0, colors=("#6a9a63", "#86ae62", "#a6c56b")):
    """Un ciuffo d'erba: fili sottili a ventaglio, i più chiari davanti, e ognuno si piega per conto suo."""
    dice = random.Random(seed)
    fan = [(-0.95, 0.5), (0.95, 0.52), (-0.62, 0.78), (0.6, 0.8), (-0.3, 1.0), (0.28, 0.95),
           (-0.78, 0.36), (0.8, 0.34), (0.02, 0.72)]
    for index, (side, tall) in enumerate(fan):
        dx = (side * 0.62 + lean + dice.uniform(-0.07, 0.07)) * size
        dy = -tall * size * dice.uniform(0.88, 1.1)
        root = (x + side * size * 0.16, y + 1)
        rig.piece(blade(*root, dx, dy, size * 0.12, dx * 0.16, colors[min(index // 3, 2)]),
                  around([root, (root[0] + dx, root[1] + dy), (root[0] + dx * 0.6, root[1])], size * 0.1 + 1), root,
                  sways(0.07 + 0.06 * tall, dice.uniform(0.45, 0.7), dice.random(), 0.14 + 0.17 * tall))


def living(rig):
    """I ciuffi delle dune, in tre forme."""
    for index, seed in enumerate((120, 640, 1330)):
        rig.kind(f"SAND_GRASS_{index}")
        living_grass(rig, 0, 0, 34, seed)


def living_front(rig):
    for index, seed in enumerate((120, 640)):
        rig.kind(f"NEAR_GRASS_{index}")
        living_grass(rig, 0, 0, 80, seed, 0, DEEP_GRASS)
        living_grass(rig, 13, 2, 56, seed + 7, 0, DEEP_GRASS)


def scallop(x, y, r, turn):
    """Una conchiglia a ventaglio, con le coste e l'ombra sulla sabbia."""
    rim = []
    for index in range(8):
        angle = math.radians(200 + index * 20)
        rim.append((r * math.cos(angle), r * math.sin(angle)))
    edge = "".join(
        f"Q{points([((a[0] + b[0]) * 0.58, (a[1] + b[1]) * 0.58), b])}" for a, b in zip(rim, rim[1:])
    )
    ribs = "".join(
        stroke(f"M0 {num(r * 0.42)}L{points([(px * 0.9, py * 0.9)])}", "#d9a994", r * 0.07, 0.8)
        for px, py in ((r * math.cos(math.radians(d)), r * math.sin(math.radians(d)))
                       for d in (215, 240, 270, 300, 325))
    )
    body = f"M0 {num(r * 0.55)}L{points(rim[:1])}{edge}Z"
    return (
        oval(x + r * 0.2, y + r * 0.6, r * 1.15, r * 0.3, "#b98a55", 0.4)
        + f'<g transform="translate({num(x)} {num(y)}) rotate({turn})">'
        + shape(f"M{points([(-r * 0.4, r * 0.62), (-r * 0.18, r * 0.3), (r * 0.18, r * 0.3), (r * 0.4, r * 0.62)])}Z",
                "#e3b7a2")
        + shape(body, "#fbeee4", ' stroke="#c9957f" stroke-width="1.1" stroke-linejoin="round"')
        + ribs + oval(-r * 0.32, -r * 0.42, r * 0.26, r * 0.16, "#ffffff", 0.8) + "</g>"
    )


def spiral(x, y, r):
    """Una chiocciolina di mare."""
    return (
        oval(x + r * 0.15, y + r * 0.75, r * 1.2, r * 0.28, "#b98a55", 0.4)
        + oval(x, y, r, r * 0.86, "#f6e4dc") + oval(x + r * 0.14, y + r * 0.12, r * 0.8, r * 0.66, "#e9c9c2", 0.7)
        + stroke(f"M{points([(x - r * 0.75, y + r * 0.2)])}C{points([(x - r * 0.6, y - r * 0.8), (x + r * 0.7, y - r * 0.7), (x + r * 0.55, y + r * 0.1)])}"
                 f"C{points([(x + r * 0.4, y + r * 0.6), (x - r * 0.4, y + r * 0.45), (x - r * 0.25, y - r * 0.02)])}"
                 f"Q{points([(x - r * 0.05, y - r * 0.3), (x + r * 0.14, y)])}", "#c39a9f", r * 0.13)
        + oval(x - r * 0.35, y - r * 0.45, r * 0.24, r * 0.14, "#ffffff", 0.85)
    )


def starfish(sheet, x, y, r, turn):
    """La stella marina del quadro: cinque braccia grassocce con i puntini."""
    def star(scale):
        ring = []
        for arm in range(5):
            angle = math.radians(turn + 72 * arm)
            for delta, reach in ((-9, 0.93), (9, 0.93), (36, 0.46)):
                a = angle + math.radians(delta)
                ring.append((x + r * scale * reach * math.sin(a), y - r * scale * reach * math.cos(a) * 0.86))
        return blob(ring)

    fill = sheet.radial((0, "#f4a79b"), (0.6, "#e78a85"), (1, "#d97a7b"), at=(0.42, 0.36), radius=0.62)
    shade = shape(star(1.06), "#b98a55", ' fill-opacity="0.42"')
    parts = [f'<g transform="translate({num(r * 0.12)} {num(r * 0.2)})">{shade}</g>',
             shape(star(1.05), "#c26a70"), shape(star(0.97), fill)]
    for arm in range(5):
        angle = math.radians(turn + 72 * arm)
        for reach, dot in ((0.24, 0.075), (0.44, 0.065), (0.63, 0.05)):
            parts.append(oval(x + r * reach * math.sin(angle), y - r * reach * math.cos(angle) * 0.86,
                              r * dot, r * dot * 0.9, "#ffe0cf", 0.9))
    return "".join(parts)


def ripples(sheet, profile, depths, seed, colors, count):
    """I segni del vento: archi lunghi e bassi, uno chiaro sopra uno scuro."""
    dice = random.Random(seed)
    light, dark = colors
    for _ in range(count):
        x, half = dice.uniform(0, WIDTH), dice.uniform(18, 62)
        y = profile(x) + dice.uniform(*depths)
        rise = dice.uniform(2, 5)
        arc = lambda drop: f"M{points([(x - half, y + drop)])}Q{points([(x - half * 0.2, y - rise + drop), (x + half, y + drop + 1)])}"
        sheet.around(x - half, x + half, stroke(arc(0), light, 1.6, 0.55) + stroke(arc(2.2), dark, 1.3, 0.3))


def grains(sheet, profile, depths, seed, count):
    """Granelli e sassolini, sparsi."""
    dice = random.Random(seed)
    for index in range(count):
        x = dice.uniform(4, WIDTH - 4)
        y = profile(x) + dice.uniform(*depths)
        r = dice.uniform(0.7, 1.7)
        color = ("#fff0c9", "#cf9a5c", "#e0ad6c")[index % 3]
        sheet.add(oval(x, y, r * 1.3, r, color, 0.75))
        if index % 23 == 0:
            sheet.add(oval(x + 0.8, y + 1.4, 4.4, 2, "#b98a55", 0.35), oval(x, y, 3.8, 2.5, "#dcc3a8"),
                      oval(x - 0.9, y - 0.8, 1.6, 0.8, "#f7e9d6"))


def dunes_back(note):
    sheet = Sheet((0, BACK_TOP, WIDTH, BOTTOM - BACK_TOP), note)
    dice = random.Random(21)
    # L'acqua bassa e la schiuma: stanno con la sabbia, così la riva non si stacca mai dal mare.
    veil = sheet.linear(268, 322, (0, "#c9f3e2", 0), (0.4, "#c9f3e2", 0.5), (1, "#e4fbef", 0.75))
    shallow = Profile(289, (2, 12, 0.6), (3, 5, 2.4), (5, 2, 1.0), (13, 2.2, 0.7), (21, 1.2, 1.9))
    sheet.add(shape(shallow.area(BOTTOM), veil))
    foam = []
    x = 0.0
    while x < WIDTH - 6:
        r = dice.uniform(5, 13)
        foam.append((x + r * 0.7, BACK(x + r * 0.7) - 0.5, r, r * 0.34))
        x += r * 1.25
    for x, y, rx, ry in foam:
        sheet.around(x - rx, x + rx, oval(x, y, rx, ry, "#ffffff", 0.88))
    for _ in range(90):
        x = dice.uniform(0, WIDTH)
        sheet.add(oval(x, BACK(x) - dice.uniform(4, 9), dice.uniform(1, 3.4), 0.9, "#ffffff", 0.7))
    # Sabbia bagnata, poi asciutta: chiara in alto, dorata scendendo.
    sheet.add(shape(BACK.area(BOTTOM), "#dfbd85"))
    dry = Profile(306, (2, 12, 0.6), (3, 5, 2.4), (5, 2, 1.0), (9, 1.6, 0.3), (17, 0.9, 2.2))
    sand = sheet.linear(288, 420, (0, "#fbe7b8"), (0.35, "#f6d99c"), (1, "#eec07c"))
    sheet.add(shape(dry.area(BOTTOM), sand), stroke(dry.path(0.8), "#fff5d6", 1.8, 0.8))
    warm = Profile(330, (2, 10, 1.3), (3, 6, 3.0), (7, 2.5, 0.2))
    sheet.add(shape(warm.area(BOTTOM), sheet.linear(316, 372, (0, "#f0c884", 0.75), (1, "#eabb74", 0.9))),
              stroke(warm.path(0.6), "#fde9bd", 1.4, 0.5))
    ripples(sheet, BACK, (13, 60), 31, ("#fff4d4", "#d8a865"), 46)
    grains(sheet, BACK, (12, 70), 32, 420)
    # L'ombra delle palme, distesa sulla sabbia verso destra, e il mucchietto da cui nascono.
    for x, y, size in PALMS:
        shade = sheet.radial((0, "#b9804a", 0.6), (0.6, "#c48d54", 0.4), (1, "#c48d54", 0))
        sheet.add(oval(x + 34 * size, y + 2, 84 * size, 10 * size, shade),
                  oval(x, y + 2, 34 * size, 7 * size, "#d9a964", 0.8))
    for x, size in BACK_GRASS:
        sheet.add(oval(x, BACK(x) + 17, size * 0.62, size * 0.1, "#b98a55", 0.35))
    sheet.add(scallop(478, BACK(478) + 25, 9, -14), spiral(1068, BACK(1068) + 27, 7),
              scallop(1880, BACK(1880) + 24, 8.5, 16), starfish(sheet, 700, BACK(700) + 27, 14, 14))
    return sheet


def dunes(note):
    sheet = Sheet((0, FRONT_TOP, WIDTH, BOTTOM - FRONT_TOP), note)
    sand = sheet.linear(330, BOTTOM, (0, "#f7d798"), (0.14, "#f1c982"), (0.5, "#e9ba72"), (1, "#dca661"))
    sheet.add(shape(FRONT.area(BOTTOM), sand), stroke(FRONT.path(1.2), "#ffeec2", 2.6, 0.85))
    # Le chiazze del quadro: ogni strato di sabbia ha il suo bordo morbido.
    for base, light, dark, phase in [(376, "#edc079", "#fbe2ad", 0.8), (424, "#e6b26c", "#f6d596", 2.6),
                                     (480, "#dda35f", "#efc484", 4.1)]:
        step = Profile(base, (2, 9, phase), (3, 7, phase * 2), (7, 3, phase * 3))
        sheet.add(shape(step.area(BOTTOM), sheet.linear(base - 16, base + 60, (0, light, 0.85), (1, light, 0.2))),
                  stroke(step.path(0.8), dark, 1.6, 0.45))
    ripples(sheet, FRONT, (10, 215), 41, ("#fde7b6", "#c8924f"), 110)
    grains(sheet, FRONT, (6, 222), 42, 900)
    for x, size in FRONT_GRASS:
        sheet.around(x - size, x + size, oval(x, FRONT(x) + 8, size * 0.62, size * 0.1, "#b98a55", 0.35))
    for x, y, r, turn in [(210, 408, 13, -18), (780, 372, 11, 12), (1120, 440, 14, 20), (1480, 384, 12, -10),
                          (1820, 432, 13, 24)]:
        sheet.add(scallop(x, y, r, turn))
    for x, y, r in [(520, 382, 9), (1010, 404, 10), (1650, 398, 10)]:
        sheet.add(spiral(x, y, r))
    for x, y, r, turn in [(420, 428, 24, 12), (1250, 398, 20, -16), (1930, 396, 21, 30)]:
        sheet.add(starfish(sheet, x, y, r, turn))
    return sheet


def front(note):
    """Il piano del primo piano: i mucchietti di sabbia in ombra da cui spuntano i ciuffi, che sono a parte."""
    sheet = Sheet((0, 0, WIDTH, 96), note)
    for x, size, _ in NEAR_GRASS:
        sheet.add(oval(x, 100, 0.8 * size, 0.13 * size, "#8a7350", 0.85))
    return sheet
