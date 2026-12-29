"""Il granchio: cammina di lato, apre e chiude le chele. Il demoniaco ha le corna sugli occhi."""

from .kit import EMBER, INK, MIRROR, OUTLINE, Drawing, foot, path, rotate, wave

CALM = {
    "light": "#ffb46a", "main": "#f5853f", "deep": "#d8424a", "dark": "#a3263f", "rim": "#ffe0b0",
    "spot": "#ffc98a", "far": "#c23a45",
}
DEMON = {
    "light": "#d57db8", "main": "#b05692", "deep": "#6a3292", "dark": "#43206c", "rim": "#f3b6e0",
    "spot": "#6a3292", "far": "#5b2a86",
}

SHELL = (
    "M97 74 C122 73 135 83 142 98 C150 113 146 128 132 135.5 C118 142 76 142 62 135.5 "
    "C48 128 44 113 52 98 C59 83 72 73 97 74 Z"
)
# La chela sinistra: il palmo con il dito fuori, e il dito che si muove.
PALM = "M45 95 C27 100 11 90 10.5 72 C10 61 14 53 20.5 51.5 C27.5 54 29 63 28.5 71 L35 79 L49 82 C50 88 49 92 45 95 Z"
FINGER = "M36 88 C29.5 77 31 63 38 56 C46.5 60 52 70 50.5 80 C49.5 88 47 93 43 95 Z"


# Per ogni zampa di un lato: radice, ginocchio, punta, spessore e quanto va avanti e indietro.
LEGS = (
    ((62, 106), (25, 106), (13, 131), 6.4, 5),
    ((64, 118), (32, 122), (22, 150), 6.8, 6.5),
    ((78, 126), (52, 132), (46, 156.5), 7, 7),
)


def legs(index, side):
    """Le tre zampe di un lato, dalla più alta: vicine fuori tempo, coscia e punta di ognuna."""
    out = []
    for order, (root, knee, tip, thick, reach) in enumerate(LEGS):
        dx, lift = foot(index, 0.5 * ((order + side) % 2), reach, 12)
        dx = dx if side == 0 else -dx
        (rx, ry), (kx, ky), (tx, ty) = root, (knee[0] + dx * 0.5, knee[1] - lift * 0.75), (tip[0] + dx, tip[1] - lift)
        thigh = path(
            "M", rx, ry - thick, "L", kx + 2, ky - thick, "Q", kx - thick - 1, ky - thick, kx - thick, ky + 2,
            "Q", kx - 1, ky + thick + 2, kx + thick, ky + thick, "L", rx, ry + thick, "Z",
        )
        shin = path(
            "M", kx - thick, ky, "Q", (kx + tx) / 2 - thick - 2, (ky + ty) / 2 + 2, tx, ty,
            "Q", (kx + tx) / 2 + thick + 1, (ky + ty) / 2 + 3, kx + thick, ky + 2, "Q", kx, ky - 3, kx - thick, ky, "Z",
        )
        out.append((thigh, shin, (kx, ky), (tx, ty)))
    return out


def claw(d, colours, lift, opening):
    """Una chela, disegnata a sinistra; `opening` apre il dito che si muove."""
    turn = rotate(opening, 44, 90)
    skin = d.linear(18, 54, 40, 98, (0, colours["light"]), (0.45, colours["main"]), (1, colours["deep"]))
    with d.group(transform=rotate(lift, 52, 98)):
        d.outline(PALM, (FINGER, turn), "M42 92 C46 98 50 102 58 104 L64 96 C56 95 52 92 49 86 Z")
        d.fill("M42 92 C46 98 50 102 58 104 L64 96 C56 95 52 92 49 86 Z", colours["deep"])
        d.fill(PALM, skin)
        with d.group(inside=PALM):
            d.line("M8 84 C16 96 30 101 48 95", colours["dark"], 6, 0.35)
            d.line("M15 76 C14 66 16 59 20 56", colours["rim"], 3, 0.85)
            d.dots(colours["spot"], 0.7, (22, 80, 2), (29, 86, 1.5), (18, 70, 1.4))
        with d.group(transform=turn):
            d.shape(FINGER, skin, 3)
            with d.group(inside=FINGER):
                d.line("M36 60 C31 68 31 78 37 88", colours["deep"], 4.5, 0.75)
                d.line("M41 61 C46 66 48 72 47.5 79", colours["rim"], 2.6, 0.8)


def frame(index, demonic):
    colours = DEMON if demonic else CALM
    d = Drawing()
    bob = -5 + 1.6 * wave(2 * index % 8, 0.25)
    # Le zampe, dietro al guscio.
    for side in (0, 1):
        with d.group(transform=MIRROR.replace("192", "194") if side else None):
            for thigh, shin, (kx, ky), (tx, ty) in legs(index, side):
                d.outline(thigh, shin, width=OUTLINE - 0.5)
                d.fill(thigh, d.linear(kx, 0, 60, 0, (0, colours["deep"]), (1, colours["dark"])))
                d.shape(shin, d.linear(kx, ky, tx, ty, (0, colours["main"]), (0.5, colours["main"]), (1, colours["light"])), 2.4)
                with d.group(inside=shin):
                    d.line(path("M", kx - 2.6, ky + 3, "Q", (kx + tx) / 2 - 3.4, (ky + ty) / 2, tx - 0.4, ty - 8), colours["rim"], 1.8, 0.7)
    with d.group(transform=f"translate(0 {bob:.2f})"):
        # I peduncoli degli occhi.
        sway = 1.6 * wave(index, 0.1)
        eyes = [(76 + sway, 50), (120 + sway, 50)]
        for (x, y), base in zip(eyes, (82, 114)):
            stalk = path("M", base - 6, 86, "C", base - 5, 74, x - 4, y + 16, x - 4, y + 8, "H", x + 5, "C", x + 5, y + 16, base + 6, 74, base + 7, 86, "Z")
            d.shape(stalk, d.linear(base - 6, 0, base + 7, 0, (0, colours["light"]), (1, colours["deep"])))
        # Le chele.
        claw(d, colours, 6 * wave(index), 10 + 15 * wave(index, 0.15))
        with d.group(transform=MIRROR.replace("192", "194")):
            claw(d, colours, 6 * wave(index, 0.5) + 2, 10 + 15 * wave(index, 0.65))
        # Il guscio.
        skin = d.radial(88, 88, 66, (0, colours["light"]), (0.5, colours["main"]), (0.85, colours["main"]), (1, colours["deep"]))
        d.outline(SHELL, "M75 90 H121 L114 76 H82 Z")
        d.fill(SHELL, skin)
        d.fill("M77 84 C78 79 79 76 79.5 73 H87 L88 80 H108 L109 73 H116.5 C117 76 118 79 120 84 Z", colours["main"], 0.001)
        with d.group(inside=SHELL):
            d.fill("M40 118 C60 137 134 137 154 118 V150 H40 Z", colours["deep"], 0.85)
            d.fill("M40 124 C62 141 132 141 154 124 V150 H40 Z", colours["dark"], 0.45)
            d.line("M60 97 C67 84 80 79 96 79", colours["rim"], 3.6, 0.85)
            d.line("M106 79.5 Q112 80 117 82", colours["rim"], 3.2, 0.7)
            d.line("M58 115 Q56 109 58 104 M136 116 Q138 110 136 104", colours["dark"], 2.2, 0.35)
            if demonic:
                d.fill("M97 115 l6 5 -6 7 -6 -7 Z M76 112 l5 5 -5 6.5 -5 -6.5 Z M118 112 l5 5 -5 6.5 -5 -6.5 Z", colours["deep"], 0.75)
                d.line("M92.8 119.4 L97 116 M72.8 116.4 L76 113.4 M114.8 116.4 L118 113.4", colours["rim"], 1.8, 0.6)
            else:
                d.dots(colours["spot"], 0.75, (70, 107, 3), (79, 114, 2.1), (124, 106, 3), (116, 114, 2.2), (97, 116, 2.8), (88, 109, 1.5), (106, 109, 1.6), (62, 104, 1.5), (132, 113, 1.6))
        # Il muso.
        if demonic:
            for (x, y), side in zip(eyes, (-1, 1)):
                d.horn(x + side * 7, y - 11, 0.82, side * 10, EMBER, flip=side > 0)
                d.angry_eye(x, y, 13.6, 13.6, -side * 24, colours["main"], look=2.5)
                d.line(path("M", x - 6, y - 9.6, "Q", x, y - 12.5, x + 6, y - 9.6), colours["rim"], 2, 0.65)
            grin = "M73 88 Q97 100 121 88 Q115 111 97 111 Q79 111 73 88 Z"
            with d.group(inside=grin):
                d.fill(grin, "#3a1038")
                d.oval(97, 110, 13, 5.5, "#d8324a")
                d.fill("M70 84 L79 101 L86 93 L91.5 103.5 L97 95 L102.5 103.5 L108 93 L115 101 L124 84 Z", "#fff6e4")
            d.line(grin, INK, 2.8)
            d.line("M70.5 86 L74 89 M123.5 86 L120 89", INK, 2.8)
        else:
            for x, y in eyes:
                d.ball_eye(x, y, 14)
            d.cheek(72, 92)
            d.cheek(122, 92)
            d.fill("M89 88.5 Q97 92 105 88.5 Q104 98 97 98 Q90 98 89 88.5 Z", "#6d1a35")
            d.oval(97, 96, 4.2, 2.4, "#ff7f9b")
            d.line("M89 88.5 Q97 92 105 88.5 Q104 98 97 98 Q90 98 89 88.5 Z", INK, 2.6)
            d.line("M85.5 86.5 L88.5 88.4 M108.5 86.5 L105.5 88.4", INK, 2.6)
    return d
