#!/usr/bin/env python3
"""Genera i disegni del riepilogo della sera in assets/art/score/ (ADR 0055).

Le dieci cifre, il cesto dei cibi, il cuore degli animaletti e i due cartelli: quello chiaro di oggi e quello
notturno del totale. Il sole del cartello lo disegna tools/sun_art.py. I cartelli si allargano a qualunque misura: gli angoli, larghi 40 unità
su 256, restano interi e il resto si stira, quindi lì dentro ci sono solo tinte e linee dritte.
Rilanciarlo dopo aver cambiato un disegno: `python3 tools/scoreboard.py`.
"""

from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "score"
NOTE = "Generato da tools/scoreboard.py: non modificarlo a mano."
INK = "#2b2c4a"

# Il tratto di ogni cifra in un riquadro alto 100, e quanto il riquadro è largo.
DIGITS = [
    (72, "M36 19 C20 19 18 34 18 50 C18 66 20 81 36 81 C52 81 54 66 54 50 C54 34 52 19 36 19 Z"),
    (56, "M18 33 L35 20 V81"),
    (72, "M19 35 C19 13 53 13 53 35 C53 51 22 62 19 81 H54"),
    (72, "M19 27 C28 13 53 17 52 34 C51 45 43 48 34 48 C44 48 55 53 54 65 C53 85 27 86 18 72"),
    (74, "M48 81 V20 L18 62 H58"),
    (72, "M51 20 H25 L22 46 C33 38 54 43 54 62 C54 83 27 86 18 72"),
    (72, "M47 19 C30 23 18 42 18 62 C18 87 54 87 54 63 C54 43 25 43 19 60"),
    (68, "M17 20 H52 C42 37 34 58 31 81"),
    (72, "M36 48 C18 44 20 19 36 19 C52 19 54 44 36 48 C14 53 16 81 36 81 C56 81 58 53 36 48 Z"),
    (72, "M25 81 C42 77 54 58 54 38 C54 13 18 13 18 37 C18 57 47 57 53 40"),
]


def svg(width, height, defs, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}">\n'
        f"  <!-- {NOTE} -->\n  <defs>\n{defs}  </defs>\n{body}</svg>\n"
    )


def gradient(name, line, *stops):
    x1, y1, x2, y2 = line
    inside = "".join(f'<stop offset="{at}" stop-color="{color}"/>' for at, color in stops)
    return (
        f'    <linearGradient id="{name}" gradientUnits="userSpaceOnUse" '
        f'x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">{inside}</linearGradient>\n'
    )


def glow(name, cx, cy, r, *stops):
    inside = "".join(f'<stop offset="{at}" stop-color="{color}"/>' for at, color in stops)
    return (
        f'    <radialGradient id="{name}" gradientUnits="userSpaceOnUse" '
        f'cx="{cx}" cy="{cy}" r="{r}">{inside}</radialGradient>\n'
    )


def stroke(path, color, width, extra=""):
    return (
        f'  <path d="{path}" fill="none" stroke="{color}" stroke-width="{width}" '
        f'stroke-linecap="round" stroke-linejoin="round"{extra}/>\n'
    )


def shape(path, fill, width=5.5, extra=""):
    return (
        f'  <path d="{path}" fill="{fill}" stroke="{INK}" stroke-width="{width}" '
        f'stroke-linecap="round" stroke-linejoin="round"{extra}/>\n'
    )


def digit(width, path):
    """Una cifra tonda, crema e oro, con il contorno scuro: si legge sul chiaro e sul buio."""
    defs = gradient("gold", (0, 12, 0, 88), (0, "#fffdf0"), (0.45, "#ffe78f"), (1, "#ffab2e"))
    body = stroke(path, INK, 30, ' transform="translate(0 3)"')
    body += stroke(path, "#c8701c", 17.5, ' transform="translate(0 2)"')
    body += stroke(path, "url(#gold)", 16.5)
    body += stroke(path, "#ffffff", 3.6, ' opacity="0.8" stroke-dasharray="26 500" transform="translate(-3 -3)"')
    return svg(width, 100, defs, body)


def leaf(x, y, turn):
    return shape(
        "M0 0 C4 -11 17 -13 24 -8 C19 3 9 6 0 0 Z", "url(#leaf)", 4, f' transform="translate({x} {y}) rotate({turn})"'
    )


def basket():
    """Il cesto tondo scelto per le versioni a punti (ADR 0089): mela, pesca e banana nel vimini chiaro."""
    defs = gradient("wicker", (0, 88, 0, 140), (0, "#f0bd72"), (0.6, "#d38f45"), (1, "#a5632c"))
    defs += gradient("rim", (0, 76, 0, 98), (0, "#ffdc9a"), (1, "#d8964a"))
    defs += glow("apple", 49, 55, 34, (0, "#ff8570"), (0.5, "#e2374a"), (1, "#a01f3e"))
    defs += glow("peach", 90, 62, 26, (0, "#ffd3dc"), (0.55, "#f78fb0"), (1, "#d9608c"))
    defs += gradient("banana", (96, 34, 122, 76), (0, "#fff08a"), (0.6, "#ffce3a"), (1, "#e09a24"))
    defs += gradient("leaf", (0, -12, 0, 6), (0, "#8fd957"), (1, "#3f9a43"))
    pot = "M27 88 C28 116 36 139 56 139 H104 C124 139 132 116 133 88 Z"
    defs += f'    <clipPath id="pot"><path d="{pot}"/></clipPath>\n'
    handle = "M33 86 C28 -17 132 -17 127 86"
    body = stroke(handle, INK, 17) + stroke(handle, "#d8964a", 8)
    body += stroke(handle, "#ffdc9a", 3, ' stroke-dasharray="7 9"')
    body += shape("M114 25 C118 23 123 26 123 31 C132 58 122 82 108 96 L84 96 C98 82 108 58 110 32 Z", "url(#banana)")
    body += stroke("M117 40 C119 56 113 72 103 84", "#fff6b8", 3.5, ' opacity="0.8"')
    body += f'  <circle cx="88" cy="69" r="16" fill="url(#peach)" stroke="{INK}" stroke-width="5"/>\n'
    body += stroke("M85 61 C87 59 89 58 92 58", "#ffffff", 4, ' opacity="0.8"')
    body += leaf(84, 53, -14)
    body += shape(
        "M57 50 C66 41 81 49 80 66 C79 83 68 94 57 92 C46 94 35 83 34 66 C33 49 48 41 57 50 Z",
        "url(#apple)",
    )
    body += stroke("M57 50 C57 44 58 40 61 37", INK, 5)
    body += leaf(59, 42, 0)
    body += stroke("M42 64 C42 58 45 55 49 53", "#ffffff", 5, ' opacity="0.8"')
    body += shape(pot, "url(#wicker)")
    body += '  <g clip-path="url(#pot)">\n'
    for row in range(3):
        y = 108 + 13 * row
        for column in range(-1, 8):
            x = 24 + 16 * column + (8 if row % 2 else 0)
            body += stroke(f"M{x} {y} q8 -7 16 0", "#8d5225", 3.4, ' opacity="0.75"')
            body += stroke(f"M{x + 2} {y - 4} q6 -5 12 0", "#ffdf9f", 2.4, ' opacity="0.65"')
    body += "  </g>\n"
    body += stroke(pot, INK, 5.5)
    body += shape("M28 78 H132 C142 78 142 97 132 97 H28 C18 97 18 78 28 78 Z", "url(#rim)")
    for x in range(30, 130, 13):
        body += stroke(f"M{x} 91 l7 -7", "#a5632c", 3, ' opacity="0.7"')
    return svg(160, 144, defs, body)


def heart():
    """Il cuore che ride, con le ali e l'aureola degli animaletti tornati buoni (ADR 0089)."""
    defs = glow("red", 60, 62, 78, (0, "#ff8a78"), (0.42, "#e2374a"), (1, "#a01f3e"))
    defs += gradient("wing", (0, 36, 0, 104), (0, "#fffdf2"), (0.55, "#fff0cf"), (1, "#eebf86"))
    defs += gradient("halo", (0, 14, 0, 32), (0, "#fff08a"), (1, "#f5a92c"))
    flip = ' transform="translate(160 0) scale(-1 1)"'
    body = ""
    for extra in ("", flip):
        body += shape(
            "M48 66 C43 50 34 38 23 38 C12 39 7 50 10 59 C3 65 4 78 13 81 C10 91 17 100 26 96 C31 103 42 100 48 88 Z",
            "url(#wing)",
            5,
            extra,
        )
        body += stroke("M13 60 C18 59 24 61 28 65", "#d99a5c", 3.4, extra)
        body += stroke("M16 80 C21 78 26 78 31 80", "#d99a5c", 3.4, extra)
    body += f'  <ellipse cx="80" cy="22" rx="21" ry="7.5" fill="none" stroke="{INK}" stroke-width="13"/>\n'
    body += '  <ellipse cx="80" cy="22" rx="21" ry="7.5" fill="none" stroke="url(#halo)" stroke-width="5.5"/>\n'
    path = "M80 137 C50 116 33 96 34 72 C36 46 66 41 80 60 C94 41 124 46 126 72 C127 96 110 116 80 137 Z"
    body += shape(path, "url(#red)")
    body += stroke("M46 74 C46 63 51 57 60 55", "#ffc2a8", 6.5, ' opacity="0.9"')
    body += stroke("M102 56 C106 56 109 58 111 60", "#ffc2a8", 4.5, ' opacity="0.7"')
    # Il viso guarda un poco a destra, come nel disegno a punti.
    for x in (71, 102):
        body += stroke(f"M{x - 7} 81 Q{x} 66 {x + 7} 81", INK, 5)
    for x in (60, 112):
        body += f'  <ellipse cx="{x}" cy="91" rx="6.5" ry="4.5" fill="#ff9ab4" opacity="0.8"/>\n'
    mouth = "M77 89 H97 C98 102 93 109 87 109 C81 109 76 102 77 89 Z"
    defs += f'    <clipPath id="mouth"><path d="{mouth}"/></clipPath>\n'
    body += shape(mouth, "#5c1630", 4)
    body += '  <ellipse cx="87" cy="106" rx="8" ry="6" fill="#ff8fa8" clip-path="url(#mouth)"/>\n'
    body += stroke(mouth, INK, 4)
    return svg(160, 144, defs, body)


def star(x, y, r, color, opacity=1):
    q = r * 0.16
    path = (
        f"M{x} {y - r} Q{x + q} {y - q} {x + r} {y} Q{x + q} {y + q} {x} {y + r} "
        f"Q{x - q} {y + q} {x - r} {y} Q{x - q} {y - q} {x} {y - r} Z"
    )
    return f'  <path d="{path}" fill="{color}" opacity="{opacity}"/>\n'


def board(paper, border, shine, corners):
    """Un cartello: contorno, bordo in rilievo, foglio, e un dettaglio per angolo."""
    defs = gradient("paper", (0, 20, 0, 236), *paper)
    defs += gradient("border", (0, 4, 0, 252), *border)

    def panel(inset, radius, fill, extra=""):
        side = 256 - 2 * inset
        return (
            f'  <rect x="{inset}" y="{inset}" width="{side}" height="{side}" rx="{radius}" '
            f'fill="{fill}"{extra}/>\n'
        )

    body = panel(1, 38, INK) + panel(6, 33, "url(#border)")
    body += panel(8.5, 30.5, "none", f' stroke="{shine}" stroke-width="2.5" opacity="0.8"')
    body += panel(15, 25, INK, ' opacity="0.55"') + panel(17.5, 22.5, "url(#paper)")
    for x, y in ((31, 31), (225, 31), (31, 225), (225, 225)):
        body += corners(x, y)
    return svg(256, 256, defs, body)


def today():
    return board(
        ((0, "#fffbea"), (1, "#ffe6b4")),
        ((0, "#ffd873"), (0.5, "#ffb545"), (1, "#e98a2e")),
        "#fff6cf",
        lambda x, y: f'  <circle cx="{x}" cy="{y}" r="4" fill="#ffb545" opacity="0.7"/>\n',
    )


def total():
    return board(
        ((0, "#454b9a"), (1, "#2c2f6c")),
        ((0, "#a9b4ff"), (0.5, "#7a7fe0"), (1, "#4f50ab")),
        "#e6e9ff",
        lambda x, y: star(x, y, 8, "#fff3b8", 0.9),
    )


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    drawings = {f"digit_{index}": digit(*one) for index, one in enumerate(DIGITS)}
    drawings |= {"basket": basket(), "heart": heart(), "today": today(), "total": total()}
    for name, text in drawings.items():
        (OUT / f"{name}.svg").write_text(text)
    print(f"{len(drawings)} disegni in {OUT}")
