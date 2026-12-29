"""Il folletto: vola battendo le ali. Quello buono è un angioletto con le ali di piume e
l'aureola, il demoniaco un diavoletto con le ali da pipistrello, le corna e la coda a freccia."""

import math

from .kit import INK, OUTLINE, Drawing, path, rotate, wave

CALM = {"skin": ("#fffae8", "#f7e3b0", "#dfa86c"), "deep": "#c98f58", "rim": "#ffffff", "far": ("#e9c88e", "#c98f58")}
DEMON = {"skin": ("#ff7a72", "#d8324a", "#8f1f42"), "deep": "#6a1238", "rim": "#ffc0b4", "far": ("#a3263f", "#6a1238")}
BONE = ("#fffdf0", "#f7e3b0", "#c98f58")
BODY = "M107 47 C132 47 151 66 152.5 92 C153 118 134 142 107 142 C82 142 63 120 64 94 C65 67 82 47 107 47 Z"


def feathers(d, near):
    """Un'ala di piume, disegnata a sinistra: la spalla in (70, 92), la punta in alto a sinistra."""
    # Tre ordini di piume, dal più lungo al più corto, ognuno sopra la radice del primo.
    back = "M72 86 C58 74 32 74 13 50 C7 62 9 74 15 80 C13 84 16 90 22 92 C21 97 27 102 34 101 C36 107 46 109 52 105 C60 108 70 104 74 98 Z"
    middle = "M72 87 C58 79 42 79 27 71 C25 79 30 86 36 87 C36 92 43 96 49 94 C53 98 62 98 66 95 L74 94 Z"
    short = "M73 88 C64 83 54 83 45 80 C45 86 50 90 55 90 C59 93 66 93 74 92 Z"
    white = d.linear(24, 56, 58, 108, (0, "#ffffff"), (0.55, "#f6f8ff"), (1, "#b9c3e6" if near else "#a4aed6"))
    d.shape(back, white)
    with d.group(inside=back):
        d.line("M15 80 C24 80 34 82 42 86 M22 92 C30 90 40 91 48 94 M34 101 C40 97 48 97 56 99 M52 105 C57 101 62 100 68 100", "#7d9bd0", 2.2, 0.75)
        d.line("M14 56 C24 70 44 75 62 81", "#ffffff", 4, 0.95)
    d.edge(back)
    d.fill(middle, d.linear(34, 72, 58, 98, (0, "#ffffff"), (1, "#d3dcf4")))
    d.line("M27 71 C25 79 30 86 36 87 C36 92 43 96 49 94 C53 98 62 98 66 95", "#6f8cc4", 2.4, 0.85)
    d.fill(short, "#ffffff")
    d.line("M45 80 C45 86 50 90 55 90 C59 93 66 93 72 92", "#98cad6", 2.2, 0.95)


# L'ala da pipistrello in tre pose: alzata, a metà, abbassata. Per ognuna il polso, le punte delle
# tre dita e l'attacco basso della membrana; la spalla resta ferma dietro la schiena.
SHOULDER = (82, 68)
POSES = (
    ((47, 32), (13, 9), (16, 47), (34, 74), (74, 98)),
    ((38, 54), (7, 62), (14, 93), (38, 104), (74, 106)),
    ((32, 70), (8, 118), (31, 124), (52, 120), (76, 114)),
)


def joints(up):
    """I punti dell'ala da `up` 1, alzata, a -1, abbassata: una curva liscia per le tre pose."""
    weights = (up * (up + 1) / 2, 1 - up * up, up * (up - 1) / 2)
    return [
        tuple(sum(weight * pose[one][axis] for weight, pose in zip(weights, POSES)) for axis in (0, 1))
        for one in range(5)
    ]


def between(one, two, share):
    return tuple(a + (b - a) * share for a, b in zip(one, two))


def leather(d, up, near):
    """Un'ala da pipistrello a membrana larga, disegnata a sinistra."""
    wrist, first, second, third, low = joints(up)

    def scallop(one, two, depth=0.34):
        return between(between(one, two, 0.5), wrist, depth)

    arm = between(SHOULDER, wrist, 0.55)
    arm = (arm[0] + 3, arm[1] + 5)
    lead = between(wrist, first, 0.45)
    lead = (lead[0] - 2, lead[1] - 5)
    skin = path(
        "M", *SHOULDER, "Q", *arm, *wrist, "Q", *lead, *first, "Q", *scallop(first, second), *second,
        "Q", *scallop(second, third), *third, "Q", *scallop(third, low, 0.2), *low, "Z",
    )
    d.shape(skin, d.linear(*wrist, *between(second, third, 0.6), (0, "#b52a4c" if near else "#96244a"), (0.55, "#8f1f42" if near else "#771a40"), (1, "#641238")))
    with d.group(inside=skin):
        # Ogni telo prende luce accanto al dito che lo regge.
        for one, two in ((first, second), (second, third), (third, low)):
            d.fill(path("M", *wrist, "L", *between(wrist, one, 0.94), "Q", *between(between(one, two, 0.3), wrist, 0.35), *wrist, "Z"), "#d8405c", 0.5)
            vein = between(one, two, 0.56)
            d.line(path("M", *between(wrist, vein, 0.3), "L", *between(wrist, vein, 0.66)), "#4d0f30", 1.7, 0.45)
            d.line(path("M", *between(wrist, vein, 0.46), "L", *between(between(wrist, vein, 0.68), two, 0.16)), "#4d0f30", 1.4, 0.4)
        bones = (
            path("M", *SHOULDER, "Q", *arm, *wrist, "Q", *lead, *first),
            path("M", *wrist, "L", *second),
            path("M", *wrist, "L", *third),
        )
        for bone, width in zip(bones, (9.5, 4, 4)):
            d.line(bone, "#4d0f30", width + 2.6, 0.5)
            d.line(bone, "#e8465a", width)
        d.line(path("M", *between(wrist, second, 0.08), "L", *between(wrist, second, 0.7)), "#ffa79c", 1.3, 0.75)
        d.line(path("M", *between(wrist, third, 0.08), "L", *between(wrist, third, 0.7)), "#ffa79c", 1.3, 0.75)
    d.edge(skin)
    # L'artiglio sul polso.
    x, y = wrist
    d.shape(path("M", x - 5, y - 1, "Q", x - 5, y - 8, x + 1, y - 13, "Q", x + 6, y - 6, x + 5, y + 1, "Z"), "#f7e3b0", 3)


def beat(index):
    """Il battito: quanto è alzata l'ala, da 1 a -1, giù veloce e su piano."""
    phase = index / 8
    return math.cos(math.tau * (phase + 0.07 * math.sin(math.tau * phase)))


def frame(index, demonic):
    colours = DEMON if demonic else CALM
    d = Drawing()
    up = beat(index)
    bob = 2.2 * wave(index, 0.05)
    swing = 5 * wave(index, 0.3)
    light, main, deep = colours["skin"]
    far = d.linear(0, 134, 0, 156, (0, colours["far"][1]), (1, colours["far"][0]))
    with d.group(transform=f"translate(0 {bob - 1.5:.2f})"):
        # Le ali di piume girano sulla spalla e si schiacciano a metà del battito.
        turn, wide, tall = -24 + 26 * up, 0.88, 0.78 + 0.12 * abs(up)
        x, y = (70, 92)
        beating = f"translate({x} {y}) rotate({turn:.2f}) scale({wide:.3f} {tall:.3f}) translate({-x} {-y})"

        def wing(mirror):
            # Quella lontana è un po' più piccola, dietro la spalla destra.
            if demonic:
                with d.group(transform="translate(189.5 4) scale(-0.56 0.95)" if mirror else None):
                    leather(d, up, near=not mirror)
            else:
                with d.group(transform=("translate(190 11) scale(-0.56 0.88) " if mirror else "") + beating):
                    feathers(d, near=not mirror)

        wing(True)
        if demonic:
            # La coda, che dondola e finisce a freccia.
            w = 6 * wave(index, 0.1)
            curve = path("M", 84, 128, "C", 74, 146, 54, 146, 44, 140 - w * 0.4, "C", 38, 137 - w * 0.6, 34, 136 - w, 32, 134 - w)
            d.line(curve, INK, 12.5)
            d.line(curve, "#a3263f", 7)
            d.line(curve, "#e8566a", 2.2, 0.7)
            arrow = path("M", 36, 141 - w, "C", 32, 144 - w, 30, 146 - w, 29, 150 - w, "C", 24, 142 - w, 21, 134 - w, 18, 126 - w, "C", 28, 126 - w, 38, 126 - w, 47, 128 - w, "C", 42, 131 - w, 39, 135 - w, 36, 141 - w, "Z")
            with d.group(transform=rotate(-w * 1.6, 36, 136 - w)):
                d.shape(arrow, d.linear(20, 126, 38, 148, (0, "#ff7a72"), (0.5, "#d8324a"), (1, "#8f1f42")), OUTLINE - 0.8)
                d.line(path("M", 23.5, 129.4 - w, "Q", 31, 129 - w, 38, 130 - w), colours["rim"], 1.8, 0.8)
        # I piedini penzolano.
        for x, late in ((86, 0.0), (121, 0.16)):
            kick = swing + 4 * wave(index, 0.3 + late)
            with d.group(transform=rotate(kick * 0.9, x, 134)):
                d.shape(path("M", x - 9, 130, "C", x - 10, 142, x - 10, 148, x - 7, 153, "Q", x - 3, 157.5, x + 3, 155, "C", x + 9, 150, x + 10, 142, x + 10, 130, "Z"), far)
        # La manina lontana.
        d.shape("M148 106 C157 108 161 116 158 124 C154 129 146 127 143 121 Z", d.linear(146, 106, 156, 126, (0, main), (1, deep)))
        wing(False)
        if demonic:
            d.horn(86, 58, 1.12, -14, BONE, width=OUTLINE)
            d.horn(136, 57, 1.06, 16, BONE, width=OUTLINE, flip=True)
        if not demonic:
            # L'aureola, un anello d'oro che dondola.
            float_ = 1.8 * wave(index, 0.3)
            with d.group(transform=f"translate(0 {float_:.2f}) {rotate(2.5 * wave(index, 0.15), 108, 28)}"):
                glow = d.radial(0, 0, 1, (0, "#fff3a8", 0), (0.5, "#ffe98f", 0.6), (1, "#ffe27a", 0))
                with d.group(transform="translate(108 26.5) scale(47 23)"):
                    d.oval(0, 0, 1, 1, glow)
                gold = d.linear(80, 18, 136, 36, (0, "#fff6b8"), (0.4, "#ffd23f"), (1, "#e08a2a"))
                hole = "M108 13.5 C127 13.5 138 19 138 26.5 C138 34 127 39.5 108 39.5 C89 39.5 78 34 78 26.5 C78 19 89 13.5 108 13.5 Z M108 22 C96 22 88.5 23.8 88.5 26.4 C88.5 29.2 96 31 108 31 C120 31 127.5 29.2 127.5 26.4 C127.5 23.8 120 22 108 22 Z"
                d.add(f'<path d="{hole}" fill="{gold}" fill-rule="evenodd" stroke="{INK}" stroke-width="4" stroke-linejoin="round"/>')
                d.line("M84 24 C88 19.4 97 17.4 106 17.2", "#ffffff", 2.4, 0.9)
                d.line("M98 35.4 Q112 36.4 124 33.4", "#fff3a8", 1.8, 0.8)
        d.outline(BODY)
        d.fill(BODY, d.radial(94, 74, 82, (0, light), (0.45, main), (0.8, main), (1, deep)))
        with d.group(inside=BODY):
            d.fill("M60 112 C76 138 130 142 156 108 V150 H60 Z", deep, 0.45)
            d.fill("M66 124 C86 142 126 142 148 122 V150 H66 Z", colours["deep"], 0.35)
            d.line("M72 82 C76 66 88 55 104 53", colours["rim"], 4.6, 0.8)
            d.line("M113 53 Q119 54 124 57", colours["rim"], 4, 0.65)
            if demonic:
                d.dots("#8f1f42", 0.45, (78, 104, 2.4), (84, 111, 1.7), (76, 94, 1.5), (142, 74, 2), (136, 68, 1.5))
            else:
                d.oval(112, 122, 30, 14, d.radial(112, 122, 30, (0, light, 0.8), (1, light, 0)))
        # La manina vicina, sul fianco.
        arm = "M72 104 C65 109 63 118 67 124 C73 129 82 125 85 116"
        d.fill(arm + " C84 108 78 103 72 104 Z", d.linear(66, 104, 82, 126, (0, light), (1, main)))
        d.line(arm, INK, OUTLINE - 1)
        d.line("M70 110 Q67.4 115 69 119.6", colours["rim"], 2, 0.75)
        # Il muso.
        if demonic:
            d.angry_eye(103, 88, 9.4, 11, 22, None, look=1.6, stroke=3, cover=0.35, brow=5)
            d.angry_eye(138, 88, 8, 11, -22, None, look=0, stroke=3, cover=0.35, brow=5)
            grin = "M105 104 Q122 113 140 104 Q136 122 122 122 Q109 122 105 104 Z"
            with d.group(inside=grin):
                d.fill(grin, "#3a0f2c")
                d.oval(122, 122, 10, 5, "#ff7f8b")
                d.fill("M107 102 L112.6 116 L118 107 Z M127 107 L132.6 116 L138.6 102 Z", "#fff6e4")
                d.fill("M117 106 l2.6 3 2.4 -2.6 2.4 2.6 2.6 -3 Z", "#fff6e4")
            d.line(grin, INK, 2.8)
            d.line("M102.4 102.4 L105.4 104.4 M142.6 102.4 L139.6 104.4", INK, 2.8)
        else:
            d.dark_eye(105, 86, 8.4, 10.4)
            d.dark_eye(138, 86, 7.4, 10.2)
            d.cheek(98, 101, 9.4, 6.6)
            d.cheek(144, 101, 6.6, 6.2)
            d.fill("M115 98.5 Q122.5 101.6 130 98.5 Q129 107.6 122.5 107.6 Q116 107.6 115 98.5 Z", "#6d1a35")
            d.oval(122.5, 106, 4, 2.4, "#ff7f9b")
            d.line("M113 97.4 L115 98.5 Q122.5 101.6 130 98.5 L132 97.4 M115 98.5 Q116 107.6 122.5 107.6 Q129 107.6 130 98.5", INK, 2.5)
    return d
