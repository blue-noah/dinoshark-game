#!/usr/bin/env python3
"""Genera assets/art/ground/<mondo>/ground_NN.svg: le caselle di terra di ogni mondo (ADR 0053).

Ricalcano quelle dell'Amiga, da Sunny Land: l'erba chiara che gocciola, una crosta di sassi in luce
lungo i lati liberi e, dentro, la terra scura con pochi sassi che affondano.

NN è la maschera dei lati liberi: 1 sopra, 2 a destra, 4 sotto, 8 a sinistra. Ogni casella ha due
varianti, `ground_NN.svg` e `ground_NN_b.svg`, che il gioco alterna in modo irregolare. I sassi a
cavallo tra due caselle sono gli stessi in tutte, così le caselle si uniscono senza giunture. Le luci
sono nel disegno, da in alto a sinistra: niente volume calcolato.

Rilanciarlo dopo aver cambiato un disegno: `python3 tools/ground_tiles.py`.
"""

import math
import random
from pathlib import Path

from beach.kit import Sheet, blade, blob, num, oval, points, shape, spline, stroke

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "ground"
NOTE = "Generato da tools/ground_tiles.py: non modificarlo a mano."
TOP, RIGHT, BOTTOM, LEFT = 1, 2, 4, 8
SIZE = 128
OUTSIDE = 24
INSET = 3
RADIUS = 30

# `deep` è la terra in fondo; `stone` va dall'ombra alla luce; `grass` da sotto a sopra.
PALETTES = {
    "beach": dict(
        deep="#80514f", line="#54323f", gap="#683f46",
        stone=("#98594f", "#bd7a58", "#d99c6b", "#f0c48d"),
        grass_line="#3b7a44", grass=("#4f9f4a", "#86c653", "#bfe26c", "#e2f59b"),
    ),
    "forest": dict(
        deep="#6a4a49", line="#432c38", gap="#553a40",
        stone=("#774a44", "#97634c", "#b5805b", "#d3a677"),
        grass_line="#235a3d", grass=("#327a45", "#58a54c", "#8dcb5e", "#c0e888"),
    ),
    "snow": dict(
        deep="#61718f", line="#43506f", gap="#52617f",
        stone=("#7488a8", "#90a5c3", "#afc2da", "#d6e4f2"),
        grass_line="#7f9cc4", grass=("#a9c3e2", "#dfebf8", "#f8fcff", "#ffffff"),
    ),
}

# Le gocce dell'erba: (dove, quanto scende). La prima e l'ultima sono la stessa, a metà tra due caselle.
DRIPS = {
    "grass": [
        [(0, 15), (20, 7), (40, 17), (62, 8), (83, 13), (106, 6), (128, 15)],
        [(0, 15), (24, 10), (45, 5), (67, 18), (90, 9), (109, 14), (128, 15)],
    ],
    "snow": [
        [(0, 14), (34, 24), (68, 9), (99, 19), (128, 14)],
        [(0, 14), (28, 10), (63, 22), (97, 12), (128, 14)],
    ],
}
GRASS = 26
SNOW = 31

# I sassi nella terra scura, lontano dai lati liberi: (x, y, raggio).
SUNK = [
    [(30, 26, 14), (92, 56, 16), (42, 90, 12), (68, 112, 7), (104, 98, 9), (76, 20, 7), (22, 58, 6),
     (57, 52, 5), (110, 22, 8), (14, 84, 6)],
    [(88, 24, 13), (34, 58, 15), (104, 86, 13), (56, 96, 10), (56, 34, 6), (18, 112, 8), (72, 70, 7),
     (22, 22, 8), (110, 48, 6), (82, 118, 5)],
]


def mix(a, b, amount):
    one, two = (tuple(int(c[i : i + 2], 16) for i in (1, 3, 5)) for c in (a, b))
    return "#" + "".join(f"{round(p + (q - p) * amount):02x}" for p, q in zip(one, two))


def box(mask):
    return (
        INSET if mask & LEFT else -OUTSIDE,
        INSET if mask & TOP else -OUTSIDE,
        SIZE - INSET if mask & RIGHT else SIZE + OUTSIDE,
        SIZE - INSET if mask & BOTTOM else SIZE + OUTSIDE,
    )


def body(mask):
    """Il contorno della casella: esce dal disegno dai lati chiusi, tondo dove due sono liberi."""
    x0, y0, x1, y1 = box(mask)

    def corner(a, b):
        return RADIUS if mask & a and mask & b else 0

    def arc(r, x, y):
        return f"A{r} {r} 0 0 1 {x} {y}" if r else f"L{x} {y}"

    tl, tr = corner(TOP, LEFT), corner(TOP, RIGHT)
    br, bl = corner(BOTTOM, RIGHT), corner(BOTTOM, LEFT)
    return (
        f"M{x0 + tl} {y0}H{x1 - tr}{arc(tr, x1, y0 + tr)}V{y1 - br}{arc(br, x1 - br, y1)}"
        f"H{x0 + bl}{arc(bl, x0, y1 - bl)}V{y0 + tl}{arc(tl, x0 + tl, y0)}Z"
    )


def depth(mask, x, y, cover):
    """Quanto un punto è lontano dal lato libero più vicino: sopra si conta da sotto l'erba."""
    near = [999]
    if mask & TOP:
        near.append(y - cover - 6)
    if mask & BOTTOM:
        near.append(SIZE - INSET - y)
    if mask & LEFT:
        near.append(x - INSET)
    if mask & RIGHT:
        near.append(SIZE - INSET - x)
    return min(near)


def shared(mask, cover):
    """I sassi a cavallo dei lati chiusi: uguali in ogni casella, quindi continuano nella vicina."""
    sides = []
    if mask & TOP:
        sides += [(cover + 24, 13), (cover + 47, 8)]
    if mask & BOTTOM:
        sides += [(SIZE - 18, 12)]
    out = [(x, y, r) for x, closed in ((0, LEFT), (SIZE, RIGHT)) if not mask & closed for y, r in sides]
    ends = []
    if mask & LEFT:
        ends += [(18, 13), (40, 7)]
    if mask & RIGHT:
        ends += [(SIZE - 18, 13), (SIZE - 40, 7)]
    out += [(x, y, r) for y, closed in ((0, TOP), (SIZE, BOTTOM)) if not mask & closed for x, r in ends]
    return out


def pack(mask, variant, cover):
    """I sassi della casella: fitti lungo i lati liberi, radi e piccoli più dentro."""
    dice = random.Random(97 * mask + 13 * variant + 5)
    stones = shared(mask, cover)

    def fits(x, y, r, gap):
        inside = all(
            mask & side or room >= r * 1.2 + 1
            for side, room in ((LEFT, x), (RIGHT, SIZE - x), (TOP, y), (BOTTOM, SIZE - y))
        )
        # I sassi sono più larghi che alti: la distanza si misura schiacciata allo stesso modo.
        return inside and all(
            math.hypot((x - a) / 1.12, (y - b) / 0.94) > r + c + gap for a, b, c in stones
        )

    for r in (15, 13, 11, 9, 7, 5.5, 4):
        for _ in range(500):
            x, y = dice.uniform(2, SIZE - 2), dice.uniform(2, SIZE - 2)
            deep = depth(mask, x, y, cover)
            if r * 0.7 < deep < 40 - r * 0.4 and fits(x, y, r, 1.2):
                stones.append((x, y, r))
    for x, y, r in SUNK[variant]:
        if depth(mask, x, y, cover) > 44 and fits(x, y, r, 6):
            stones.append((x, y, r))
    return stones


def stone(sheet, x, y, r, sink, colors):
    """Un sasso tondo in luce da in alto a sinistra; `sink` da 0 a 1 lo spegne nella terra."""
    # La forma dipende dal posto dentro la casella: i sassi a cavallo sono uguali dai due lati.
    dice = random.Random(round(x % SIZE * 31 + y % SIZE * 57 + r * 7))
    turn = dice.uniform(0, math.tau)

    def outline(scale, dx=0.0, dy=0.0):
        return blob([
            (x + dx + math.cos(turn + math.tau * k / 7) * r * 1.12 * scale * wobble,
             y + dy + math.sin(turn + math.tau * k / 7) * r * 0.94 * scale * wobble)
            for k, wobble in enumerate(wobbles)
        ])

    wobbles = [dice.uniform(0.9, 1.08) for _ in range(7)]
    dark, base, light, shine = (mix(c, colors["deep"], sink) for c in colors["stone"])
    if dice.random() < 0.35:
        base, light = mix(base, dark, 0.35), mix(light, base, 0.35)
    sheet.add(shape(outline(1.1, r * 0.06, r * 0.12), mix(colors["gap"], colors["deep"], sink * 0.7)))
    sheet.add(shape(outline(1), dark))
    sheet.add(shape(outline(0.86, -r * 0.08, -r * 0.1), base))
    sheet.add(shape(outline(0.58, -r * 0.2, -r * 0.24), light))
    if r > 6:
        sheet.add(oval(x - r * 0.38, y - r * 0.46, r * 0.26, r * 0.15, shine, 0.9))


def soil(sheet, mask, variant, cover, colors):
    """La terra tra i sassi: zolle appena più chiare o più scure e qualche granello."""
    dice = random.Random(29 * mask + 7 * variant + 1)
    for index in range(7):
        r = dice.uniform(12, 24)
        x, y = dice.uniform(r + 2, SIZE - r - 2), dice.uniform(r, SIZE - r)
        if mask & TOP and y - r < cover:
            continue
        clod = [(x + math.cos(math.tau * k / 6) * r * dice.uniform(0.75, 1),
                 y + math.sin(math.tau * k / 6) * r * dice.uniform(0.4, 0.6)) for k in range(6)]
        tone = mix(colors["deep"], colors["stone"][1] if index % 2 else colors["line"], 0.16)
        sheet.add(shape(blob(clod), tone))
    for index in range(9):
        x, y = dice.uniform(4, SIZE - 4), dice.uniform(4, SIZE - 4)
        if not mask & TOP or y > cover + 20:
            tone = mix(colors["deep"], colors["stone"][2] if index % 3 else colors["line"], 0.45)
            sheet.add(oval(x, y, dice.uniform(1.4, 2.6), dice.uniform(1.1, 1.8), tone))


def fringe(mask, drips, base, soft, shift=0.0, longer=0.0):
    """Il bordo di sotto dell'erba, da destra a sinistra: gocce tonde, più lunghe sui lati liberi."""
    x0, _, x1, _ = box(mask)
    low = base + shift + longer
    # Oltre i bordi il motivo continua, così anche la curva è la stessa nella casella vicina.
    ends = [(-22, 9), *drips, (SIZE + 22, 9)]
    line = []
    for index, (x, drop) in enumerate(ends):
        if index:
            line.append(((ends[index - 1][0] + x) / 2, base + shift))
        # La neve scende in gocce tonde: due punti in fondo invece di uno.
        line += [(x - soft, low + drop), (x + soft, low + drop)] if soft else [(x, low + drop)]
    if mask & LEFT:
        line = [(x0, low + 19), (x0 + 5, low + 18)] + [p for p in line if p[0] > 14 + soft]
    if mask & RIGHT:
        line = [p for p in line if p[0] < SIZE - 14 - soft] + [(x1 - 5, low + 18), (x1, low + 19)]
    return line[::-1]


def turf(sheet, mask, variant, colors, snowy):
    """L'erba, o la neve: la frangia scura dietro, il prato chiaro davanti, i fili e la luce."""
    x0, y0, x1, _ = box(mask)
    base = SNOW if snowy else GRASS
    drips = DRIPS["snow" if snowy else "grass"][variant]
    soft = 7 if snowy else 0
    tl = RADIUS if mask & LEFT else 0
    tr = RADIUS if mask & RIGHT else 0
    dark, body_color, light, shine = colors["grass"]

    def cover(low):
        top = f"M{x0} {num(y0 + tl)}" + (f"A{tl} {tl} 0 0 1 {x0 + tl} {y0}" if tl else "")
        top += f"H{x1 - tr}" + (f"A{tr} {tr} 0 0 1 {x1} {y0 + tr}" if tr else "")
        return f"{top}L{points(low[:1])}{spline(low)}Z"

    back = fringe(mask, drips, base, soft, 3, 4)
    front = fringe(mask, drips, base, soft)
    # L'ombra dell'erba sui sassi, poi la frangia con il suo contorno.
    sheet.add(shape(cover([(x, y + 6) for x, y in back]), colors["line"], ' fill-opacity="0.45"'))
    sheet.add(shape(cover(back), dark, f' stroke="{colors["grass_line"]}" stroke-width="4" '
                                       'stroke-linejoin="round"'))
    lawn = sheet.linear(y0, base + 16, (0, light), (0.45, mix(light, body_color, 0.45)), (1, body_color))
    sheet.add(shape(cover(front), lawn))
    dice = random.Random(41 * variant + 3)
    if snowy:
        # Le gobbe della neve: un'ombra azzurra appena sopra il bordo e qualche cristallo.
        for x, drop in drips[1:-1]:
            sheet.add(oval(x + 3, base + drop * 0.55, 9, 3.5, dark, 0.35))
        for _ in range(5):
            sheet.add(oval(dice.uniform(14, 114), dice.uniform(18, 32), 1.7, 1.7, dark, 0.7))
    else:
        for x, drop in drips[1:-1]:
            # Un filo scuro che divide i ciuffi e uno chiaro che scende nella goccia.
            sheet.add(blade(x + 5, base + drop * 0.6, -2.5, -13 - drop * 0.3, 3.4, 1, dark))
            sheet.add(blade(x - 2, base + drop - 3, 1, -11, 3.6, -1, light))
        for x in range(12, 120, 13):
            x += dice.uniform(-3, 3)
            sheet.add(blade(x, y0 + 20 + dice.uniform(-2, 3), dice.uniform(-3, 3), -8, 3, 1,
                            mix(body_color, dark, 0.35)))
    edge = f"M{x0 + tl * 0.45 + (0 if tl else -4)} {num(y0 + 5 + tl * 0.16)}"
    if tl:
        edge += f"Q{x0 + tl * 0.7} {y0 + 5.5} {x0 + tl + 6} {y0 + 5}"
    sheet.add(stroke(edge + f"H{x1 - tr - 2}", shine, 4.5, 0.95))


def tile(mask, colors, variant, snowy):
    sheet = Sheet((0, 0, SIZE, SIZE), NOTE)
    outline = body(mask)
    cover = SNOW if snowy else GRASS
    inside = sheet.clip(shape(outline, "#fff"))
    sheet.add(f'<g clip-path="{inside}">', shape(outline, colors["deep"]))
    soil(sheet, mask, variant, cover, colors)
    for x, y, r in sorted(pack(mask, variant, cover), key=lambda s: -s[2]):
        away = depth(mask, x, y, cover)
        sink = 0.62 if away > 44 else max(0.0, (away - 14) / 26) * 0.5
        stone(sheet, x, y, r, sink, colors)
    if mask & BOTTOM:
        shade = sheet.linear(70, SIZE, (0, colors["line"], 0), (1, colors["line"], 0.5))
        sheet.add(f'<rect x="0" y="70" width="{SIZE}" height="58" fill="{shade}"/>')
    sheet.add("</g>")
    sheet.add(f'<path d="{outline}" fill="none" stroke="{colors["line"]}" stroke-width="5"/>')
    if mask & TOP:
        turf(sheet, mask, variant, colors, snowy)
        # Il bordo su cui si cammina: netto, dello stesso verde della frangia.
        x0, y0, x1, _ = box(mask)
        tl = RADIUS if mask & LEFT else 0
        tr = RADIUS if mask & RIGHT else 0
        rim = f"M{x0} {y0 + tl + 12 if tl else y0}"
        rim += f"V{y0 + tl}A{tl} {tl} 0 0 1 {x0 + tl} {y0}" if tl else ""
        rim += f"H{x1 - tr}" + (f"A{tr} {tr} 0 0 1 {x1} {y0 + tr}v12" if tr else "")
        sheet.add(stroke(rim, colors["grass_line"], 4.5))
    return sheet.svg()


def main():
    for place, colors in PALETTES.items():
        (OUT / place).mkdir(parents=True, exist_ok=True)
        for mask in range(16):
            for variant, suffix in enumerate(["", "_b"]):
                path = OUT / place / f"ground_{mask:02}{suffix}.svg"
                path.write_text(tile(mask, colors, variant, place == "snow"))
    print(f"{32 * len(PALETTES)} disegni in {OUT}")


if __name__ == "__main__":
    main()
