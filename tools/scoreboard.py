#!/usr/bin/env python3
"""Genera i disegni del riepilogo della sera in assets/art/score/ (ADR 0055).

Le dieci cifre, il cesto dei cibi, il cuore degli animaletti, il sole e i due cartelli: quello chiaro di oggi e
quello notturno del totale. I cartelli si allargano a qualunque misura: gli angoli, larghi 40 unità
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


def basket():
    """Un cesto di vimini colmo: mela, banana, uva e una carota."""
    defs = gradient("wicker", (0, 78, 0, 138), (0, "#f0bd72"), (0.6, "#d38f45"), (1, "#a5632c"))
    defs += gradient("rim", (0, 66, 0, 84), (0, "#ffdc9a"), (1, "#d8964a"))
    defs += glow("apple", 48, 42, 34, (0, "#ff8570"), (0.5, "#e2374a"), (1, "#a01f3e"))
    defs += glow("grape", 0, 0, 1, (0, "#c79bff"), (0.6, "#8748d6"), (1, "#5a2a9c")).replace(
        'gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1"', 'cx="0.35" cy="0.3" r="0.75"'
    )
    defs += gradient("banana", (70, 20, 100, 74), (0, "#fff08a"), (0.6, "#ffce3a"), (1, "#e09a24"))
    defs += gradient("leaf", (0, 8, 0, 30), (0, "#8fd957"), (1, "#3f9a43"))
    pot = "M22 78 H138 L127 128 C125 135 121 138 114 138 H46 C39 138 35 135 33 128 Z"
    defs += f'    <clipPath id="pot"><path d="{pot}"/></clipPath>\n'
    handle = "M30 76 C30 -8 130 -8 130 76"
    body = stroke(handle, INK, 17) + stroke(handle, "#d8964a", 8)
    body += stroke(handle, "#ffdc9a", 3, ' stroke-dasharray="7 9"')
    body += shape("M88 14 C98 26 100 50 82 80 L62 80 C76 62 84 38 78 18 Z", "url(#banana)")
    for x, y in ((104, 52), (120, 54), (97, 66), (112, 68), (126, 69)):
        body += (
            f'  <circle cx="{x}" cy="{y}" r="10.5" fill="url(#grape)" stroke="{INK}" stroke-width="4.5"/>\n'
            f'  <circle cx="{x - 3.5}" cy="{y - 4}" r="2.4" fill="#fff" opacity="0.85"/>\n'
        )
    body += shape(
        "M56 38 C66 28 82 36 81 54 C80 72 68 84 56 82 C44 84 32 72 31 54 C30 36 46 28 56 38 Z",
        "url(#apple)",
    )
    body += stroke("M56 38 C56 31 58 27 62 23", INK, 5)
    body += shape("M60 28 C66 16 78 16 84 20 C80 31 70 34 60 28 Z", "url(#leaf)", 4)
    body += stroke("M40 52 C40 46 43 43 47 41", "#ffffff", 5, ' opacity="0.8"')
    body += shape(pot, "url(#wicker)")
    body += '  <g clip-path="url(#pot)">\n'
    for row in range(3):
        y = 94 + 15 * row
        for column in range(-1, 9):
            x = 18 + 16 * column + (8 if row % 2 else 0)
            body += stroke(f"M{x} {y} q8 -7 16 0", "#8d5225", 3.4, ' opacity="0.75"')
            body += stroke(f"M{x + 2} {y - 4} q6 -5 12 0", "#ffdf9f", 2.4, ' opacity="0.65"')
    body += "  </g>\n"
    body += shape("M20 68 H140 C147 68 147 84 140 84 H20 C13 84 13 68 20 68 Z", "url(#rim)")
    for x in range(26, 140, 14):
        body += stroke(f"M{x} 79 l7 -6", "#a5632c", 3, ' opacity="0.7"')
    return svg(160, 144, defs, body)


def heart():
    """Un cuore contento con le alucce: gli animaletti tornati buoni."""
    defs = glow("red", 62, 44, 80, (0, "#ffb3cb"), (0.45, "#ff6f9d"), (1, "#d43a78"))
    defs += gradient("wing", (0, 30, 0, 84), (0, "#ffffff"), (1, "#cfdcff"))
    wing = "M44 78 C24 84 8 74 12 64 C2 60 0 46 10 44 C6 32 18 24 28 34 C38 40 44 54 46 66 Z"
    body = shape(wing, "url(#wing)", 5)
    body += shape(wing, "url(#wing)", 5, ' transform="translate(160 0) scale(-1 1)"')
    path = "M80 134 C34 104 26 78 28 58 C31 28 64 20 80 46 C96 20 129 28 132 58 C134 78 126 104 80 134 Z"
    body += shape(path, "url(#red)")
    body += stroke("M42 62 C42 50 48 43 56 41", "#ffffff", 7, ' opacity="0.85"')
    for x in (66, 94):
        body += f'  <ellipse cx="{x}" cy="74" rx="6" ry="7.5" fill="{INK}"/>\n'
        body += f'  <circle cx="{x - 2}" cy="71" r="2.4" fill="#fff"/>\n'
    for x in (54, 106):
        body += f'  <ellipse cx="{x}" cy="86" rx="6.5" ry="4.5" fill="#ff3f7c" opacity="0.55"/>\n'
    body += stroke("M70 87 Q80 98 90 87", INK, 5)
    return svg(160, 144, defs, body)


def sun():
    """Il sole che fa capolino dal cartello di oggi: il viso sta nella metà di sopra."""
    defs = glow("face", 70, 58, 62, (0, "#fff6b0"), (0.5, "#ffd84d"), (1, "#ff9f2e"))
    defs += gradient("ray", (0, 4, 0, 40), (0, "#ffd84d"), (1, "#ff8f2b"))
    body = ""
    for index in range(12):
        height, half = (4, 11) if index % 2 == 0 else (14, 9)
        body += shape(
            f"M{80 - half} 38 Q{80 - half / 3:.1f} 22 80 {height} Q{80 + half / 3:.1f} 22 {80 + half} 38 Z",
            "url(#ray)",
            5,
            f' transform="rotate({30 * index} 80 80)"',
        )
    body += f'  <circle cx="80" cy="80" r="45" fill="url(#face)" stroke="{INK}" stroke-width="5.5"/>\n'
    body += stroke("M46 72 C48 58 56 49 67 45", "#ffffff", 6, ' opacity="0.85"')
    for x in (65, 95):
        body += f'  <ellipse cx="{x}" cy="68" rx="5" ry="6.5" fill="{INK}"/>\n'
        body += f'  <circle cx="{x - 1.6}" cy="65.5" r="2" fill="#fff"/>\n'
    for x in (54, 106):
        body += f'  <ellipse cx="{x}" cy="78" rx="6" ry="4" fill="#ff6a3c" opacity="0.55"/>\n'
    body += stroke("M72 78 Q80 87 88 78", INK, 4.5)
    return svg(160, 160, defs, body)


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
    drawings |= {"basket": basket(), "heart": heart(), "sun": sun(), "today": today(), "total": total()}
    for name, text in drawings.items():
        (OUT / f"{name}.svg").write_text(text)
    print(f"{len(drawings)} disegni in {OUT}")
