"""Il pinguino: dondola da un piede all'altro con la sciarpa al vento. Il demoniaco ha le corna."""

from .kit import EMBER, INK, OUTLINE, Drawing, foot, path, rotate, wave

CALM = {
    "coat": ("#5f8bc9", "#3d62a0", "#2b4274"), "belly": ("#ffffff", "#fbfaff", "#c9c6de"), "scarf": ("#ff6a6e", "#d8324a", "#8f1f42"),
    "rim": "#a9cdf2", "beak": ("#ffc061", "#f5853f", "#c9552c"), "stripe": "#ffd0c8",
}
DEMON = {
    "coat": ("#8a4fb8", "#5b2a86", "#3a1a5e"), "belly": ("#b7a6cb", "#9384a8", "#66567f"), "scarf": ("#ffb057", "#f5853f", "#b34a26"),
    "rim": "#cfa0ee", "beak": ("#ffc061", "#f07a2c", "#b34a26"), "stripe": "#7a2048",
}
BODY = (
    "M106 18.5 C133 18.5 149.5 38 149 62 C149 73 151.5 80 152.5 93 C156 121 146 144 112 144 L88 144 "
    "C72 144 60 141 49.5 132 C58 128 59 116 57 102 C56 90 62 78 61.5 62 C61 38 79 18.5 106 18.5 Z"
)
FACE = (
    "M84 58 C84 44 94 39.5 104 41 C112 42 118 48 121.5 57 C124 47 130 40.5 138 42 C144 43.5 147 48 150 56 "
    "L152 76 C142 84 100 85 91 77 C86 72 84 66 84 58 Z"
)


def shoe(x, dx, lift, turn=0):
    """Il piede palmato, visto un po' da davanti."""
    f, b = x + dx, 157 - lift
    return path(
        "M", f - 8, b - 17, "C", f - 13, b - 12, f - 16, b - 6, f - 15, b - 2.4, "Q", f - 14, b, f - 10, b, "H", f + 11,
        "Q", f + 16, b, f + 15, b - 4, "C", f + 13.5, b - 11, f + 9, b - 15, f + 6, b - 17, "Z",
    )


def frame(index, demonic):
    colours = DEMON if demonic else CALM
    d = Drawing()
    light, main, deep = colours["coat"]
    sway = 3.4 * wave(index)
    bob = -1.8 * abs(wave(index))
    steps = [foot(index, offset, 5, 7) for offset in (0.0, 0.5)]
    # I piedi: uno dietro l'altro, con le dita segnate.
    for x, (dx, lift) in zip((77, 121), steps):
        d.shape(shoe(x, dx, lift), d.linear(0, 143 - lift, 0, 157 - lift, (0, colours["beak"][2]), (0.4, colours["beak"][1]), (1, colours["beak"][0])), 4.6)
        f, b = x + dx, 157 - lift
        d.line(path("M", f - 5, b - 1.5, "q -1 -4 0.6 -6 M", f + 4.5, b - 1.5, "q 0.4 -4 -1 -6"), INK, 2, 0.7)
    with d.group(transform=f"translate(0 {bob:.2f}) {rotate(sway, 104, 150)}"):
        # Il lembo della sciarpa, che sventola dietro.
        lift, curl = 7 * wave(index, 0.2), 6 * wave(index, 0.45)
        tail = path(
            "M", 66, 78, "C", 58, 76, 52, 80 - lift * 0.4, 44, 80 - lift, "C", 40, 79 - lift, 36, 82 - lift - curl * 0.5, 33, 84 - lift - curl,
            "L", 38, 90 - lift - curl * 0.8, "L", 35, 98 - lift - curl, "C", 44, 101 - lift, 54, 100 - lift * 0.4, 66, 93, "Z",
        )
        second = path(
            "M", 64, 84, "C", 58, 92, 54, 96, 45, 101 - lift * 0.7, "L", 43, 109 - lift * 0.8 + curl * 0.4, "L", 51, 109.5 - lift * 0.6, "L", 55, 114 - lift * 0.6 + curl * 0.3,
            "C", 63, 108, 68, 100, 72, 92, "Z",
        )
        cloth = d.linear(36, 0, 70, 0, (0, colours["scarf"][0]), (0.6, colours["scarf"][1]), (1, colours["scarf"][2]))
        d.shape(second, d.linear(46, 110, 66, 86, (0, colours["scarf"][1]), (1, colours["scarf"][2])), OUTLINE - 0.8)
        d.shape(tail, cloth, OUTLINE - 0.8)
        with d.group(inside=tail):
            d.line(path("M", 43, 76 - lift, "Q", 46, 90 - lift, 43, 104 - lift), colours["stripe"], 3.4, 0.6)
            d.line(path("M", 52, 76 - lift * 0.5, "Q", 55, 90 - lift * 0.5, 52, 104 - lift * 0.5), colours["stripe"], 3.4, 0.6)
        # L'ala lontana spunta davanti.
        flap = 9 * wave(index, 0.05)
        with d.group(transform=rotate(-8 - flap, 149, 98)):
            d.shape("M146 96 C156 98 163 110 163 123 C156 124 149 118 146 112 Z", d.linear(150, 96, 160, 122, (0, main), (1, deep)))
        # Il corpo, dalla testa alla coda.
        if demonic:
            d.horn(80, 35, 0.86, -18, EMBER, width=OUTLINE, flip=False)
            d.horn(132.5, 34, 0.82, 18, EMBER, width=OUTLINE, flip=True)
        d.outline(BODY)
        d.fill(BODY, d.linear(92, 20, 74, 146, (0, light), (0.35, main), (1, deep)))
        with d.group(inside=BODY):
            pale = d.radial(116, 104, 58, (0, colours["belly"][0]), (0.62, colours["belly"][1]), (1, colours["belly"][2]))
            belly = "M84 88 C76 104 77 126 90 139 C98 147 128 149 142 139 C152 130 156 110 152 88 Z"
            d.fill(belly, pale)
            with d.group(inside=belly):
                d.fill("M70 126 C96 142 132 142 156 118 V152 H70 Z", colours["belly"][2], 0.5)
            d.line("M66 54 C67 38 80 25 101 23", colours["rim"], 4, 0.75)
            d.line("M54 134 C66 142 78 143 90 143", colours["rim"], 2.2, 0.3)
            d.line("M148 100 C151 118 147 132 138 139", "#7d6f9a", 4.5, 0.3)
            # Il ciuffetto di piume sul petto.
            d.line("M108 112 q3 4 6 0 M116 119 q3 4 6 0 M103 121 q3 4 6 0 M112 128 q3 4 6 0", colours["belly"][2], 1.8, 0.9)
            face = d.radial(112, 56, 42, (0, colours["belly"][0]), (0.7, colours["belly"][1]), (1, colours["belly"][2]))
            d.fill(FACE, face)
            if not demonic:
                d.cheek(95, 70, 8.5, 6)
                d.cheek(144.5, 70, 6, 5.6)
        # L'ala vicina.
        with d.group(transform=rotate(6 + flap, 74, 96)):
            wing = "M66 92 C78 90 86 96 84 108 C80 120 70 127 58 129 C56 116 58 102 66 92 Z"
            d.shape(wing, d.linear(72, 92, 62, 128, (0, light), (0.5, main), (1, deep)), OUTLINE - 0.8)
            d.line("M65 98 C61 106 60.4 114 61 121", colours["rim"], 2.4, 0.7)
            d.line("M79 108 Q74 116 67 120 M74 104 Q71 111 66 114", INK, 1.8, 0.4)
        # La sciarpa attorno al collo, con il nodo.
        band = "M62 76 C76 87 128 92 152 77 C155 82 155.5 88 153.5 93 C130 106 82 102 60 91 C58 86 59 80 62 76 Z"
        d.shape(band, d.linear(0, 78, 0, 100, (0, colours["scarf"][0]), (0.45, colours["scarf"][1]), (1, colours["scarf"][2])), OUTLINE - 0.6)
        with d.group(inside=band):
            for x, lean in ((80, -2), (100, -1), (120, 1), (139, 3)):
                d.line(path("M", x, 76, "Q", x + lean + 1, 90, x + lean, 106), colours["stripe"], 3.6, 0.55)
            d.line("M66 82 C84 91 126 94 150 83", "#ffffff", 2, 0.4)
        knot = "M59 75 C66 71 74 75 74 84 C74 92 67 97 60 94 C54 91 53 80 59 75 Z"
        d.shape(knot, d.linear(56, 74, 72, 96, (0, colours["scarf"][0]), (1, colours["scarf"][1])), OUTLINE - 1)
        d.line("M61 80 Q65 78 69 81", "#ffffff", 2, 0.5)
        # Il muso.
        if demonic:
            d.angry_eye(103, 57, 9.6, 9.4, 24, None, look=1.6, stroke=3, cover=0.3, brow=4.6)
            d.angry_eye(138.5, 57, 7.6, 9.4, -24, None, look=-0.6, stroke=3, cover=0.3, brow=4.6)
        else:
            d.dark_eye(105, 56, 8.6, 10.6)
            d.dark_eye(139, 56, 6.9, 10.2)
        beak = "M116 64 C120 58.5 130 58.5 134 64 C135 69 130 74.5 125 75 C120 74.5 115 69 116 64 Z"
        d.shape(beak, d.linear(0, 59, 0, 75, (0, colours["beak"][0]), (0.55, colours["beak"][1]), (1, colours["beak"][2])), 3.4)
        d.line("M117.5 66.6 Q125 70.5 132.6 66.6", INK, 2)
        d.line("M121 62.6 Q125 61 128 62.4", "#fff0cf", 1.8, 0.85)
        if demonic:
            d.add('<path d="M120 68.4 l2 4.4 2 -3.8 Z M126.4 69 l2 3.8 2 -4.4 Z" fill="#fff6e4"/>')
    return d
