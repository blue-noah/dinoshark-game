"""Le cose che bosco e neve hanno in comune: la casetta, il mulino, i sassi, le file di alberi."""

from beach.kit import WIDTH, Sheet, blob, oval, points, shape, stroke
from rig import drifts, glimmers


def quad(*pairs):
    """Un contorno a spigoli, chiuso."""
    return f"M{points(pairs[:1])}L{points(pairs[1:])}Z"


def symbol(sheet, name, markup):
    """Un disegno da ripetere con `put`."""
    sheet.defs.append(f'<g id="{name}">{markup}</g>')


def put(sheet, name, x, y, scale, half, flip=False):
    """Mette il disegno `name` con la base in (x, y); se esce da un bordo rientra dall'altro."""
    across = -scale if flip else scale
    sheet.around(
        x - half * scale, x + half * scale,
        f'<use href="#{name}" transform="translate({x:.1f} {y:.1f}) scale({across:.3f} {scale:.3f})"/>',
    )


def row(dice, start, stop, step):
    """Punti sparsi tra `start` e `stop`, a circa `step` l'uno dall'altro."""
    x = start
    while x < stop - step * 0.5:
        yield x + dice.uniform(-0.18, 0.18) * step
        x += step * dice.uniform(0.85, 1.15)


# Dove stanno il laghetto e la casetta sul piano degli alberi piccoli, lontano dai tronchi grandi: il
# bosco e la neve lasciano libera la stessa radura.
CLEARING = (1225, 1560)
CABIN = (1492, 104)
POND = (1340, 124)


def cabin(sheet, snowy):
    """La casetta di tronchi del quadro. La finestra è di vetro scuro: la luce la accende il gioco."""
    x, foot = CABIN
    wall = sheet.linear(foot - 30, foot, (0, "#c99767"), (1, "#a8744f"))
    side = sheet.linear(foot - 30, foot, (0, "#a97752"), (1, "#8d6047"))
    roof = ("#ffffff", "#cfe0ee") if snowy else ("#c07a55", "#9c5d49")
    top = sheet.linear(foot - 58, foot - 24, (0, roof[0]), (1, roof[1]))
    parts = [
        oval(x + 6, foot + 1, 56, 5, "#7fa9c4" if snowy else "#4f8a55", 0.35),
        # Il camino, dietro il tetto.
        shape(quad((x + 20, foot - 40), (x + 20, foot - 64), (x + 31, foot - 64), (x + 31, foot - 40)), "#a2705a"),
        shape(quad((x + 18, foot - 63), (x + 18, foot - 68), (x + 33, foot - 68), (x + 33, foot - 63)),
              "#ffffff" if snowy else "#8a5b4c"),
        # Il fianco lungo, a destra, e la facciata a punta.
        shape(quad((x - 6, foot), (x - 6, foot - 30), (x + 44, foot - 30), (x + 44, foot)), side),
        shape(quad((x - 40, foot), (x - 40, foot - 27), (x - 23, foot - 48), (x - 5, foot - 27), (x - 5, foot)), wall),
    ]
    for step in range(1, 5):
        y = foot - 6 * step
        parts += [stroke(f"M{points([(x - 39, y)])}H{x - 6}", "#8f6146", 0.9, 0.65),
                  stroke(f"M{points([(x - 4, y)])}H{x + 43}", "#7a5240", 0.9, 0.6)]
    parts += [
        # Il tetto: la falda lunga e il bordo della facciata.
        shape(quad((x - 23, foot - 54), (x + 36, foot - 54), (x + 50, foot - 27), (x - 3, foot - 27)), top),
        shape(quad((x - 23, foot - 54), (x - 46, foot - 26), (x - 41, foot - 24), (x - 22, foot - 47),
                   (x - 4, foot - 24), (x + 1, foot - 27)), roof[0]),
        stroke(f"M{points([(x - 3, foot - 26.4)])}H{x + 49}", roof[1], 2.2, 0.9),
        # Porta, finestrella tonda e finestra.
        shape(quad((x - 29, foot), (x - 29, foot - 17), (x - 17, foot - 17), (x - 17, foot)), "#7b4f40"),
        oval(x - 19.4, foot - 8, 1, 1, "#f1cf86"),
        oval(x - 23, foot - 33, 3.4, 3.4, "#7b5a50"),
        shape(quad((x + 12, foot - 9), (x + 12, foot - 21), (x + 31, foot - 21), (x + 31, foot - 9)), "#e9d3b0"),
        shape(quad((x + 13.6, foot - 10.6), (x + 13.6, foot - 19.4), (x + 29.4, foot - 19.4), (x + 29.4, foot - 10.6)),
              "#7d97a6"),
        stroke(f"M{x + 21.5} {foot - 19.4}V{foot - 10.6}M{x + 13.6} {foot - 15}H{x + 29.4}", "#e9d3b0", 1.3),
    ]
    if snowy:
        parts += [stroke(f"M{points([(x - 20, foot - 53)])}H{x + 34}", "#ffffff", 4.5),
                  oval(x - 34, foot, 16, 4, "#f7fbfe"), oval(x + 32, foot + 1, 22, 4.5, "#f7fbfe")]
    else:
        for step in range(1, 4):
            y = foot - 27 - 6.6 * step
            parts.append(stroke(f"M{points([(x - 3 - 5 * step, y)])}H{x + 49 - 3.4 * step}", "#8a4f42", 0.9, 0.5))
        parts += [oval(x + dx, foot + 0.5, r, r * 0.62, tone) for dx, r, tone in
                  [(-42, 6, "#6aa45c"), (-34, 4.5, "#82b965"), (36, 7, "#6aa45c"), (46, 5, "#82b965")]]
    sheet.add(*parts)


# La bocca del camino, sul piano della casetta.
CHIMNEY = (CABIN[0] + 25.5, CABIN[1] - 69)


def living(rig, name):
    """Il fumo del camino, a sbuffi che salgono e si allargano, e i riflessi del laghetto."""
    rig.kind(f"{name}_SMOKE")
    puff = rig.sheet.radial((0, "#ffffff", 0.75), (0.55, "#ffffff", 0.5), (1, "#ffffff", 0))
    for index in range(6):
        markup = oval(0, 0, 11, 10, puff) + oval(-5, 2, 7, 6, puff) + oval(6, 1.5, 6.5, 6, puff)
        rig.piece(markup, (-13, -11, 14, 11), (0, 0), drifts(20 + 5 * (index % 3), -46, 7.5, index / 6, grow=(0.25, 1.15)))
    rig.kind(f"{name}_LAKE")
    for index, (dx, dy, half) in enumerate([(-60, 5, 20), (-8, 2, 26), (44, 6, 18), (18, 11, 16), (76, 0, 12), (-34, -3, 13), (30, -5, 15)]):
        line = shape(f"M{dx - half} {dy}Q{dx} {dy - 1.7} {dx + half} {dy}Q{dx} {dy + 1.7} {dx - half} {dy}Z", "#ffffff", ' fill-opacity="0.9"')
        rig.piece(line, (dx - half - 1, dy - 2, dx + half + 1, dy + 2), (dx, dy), glimmers(0.16 + 0.025 * (index % 4), index * 0.29))


def window_glow(note):
    """La luce calda della finestra, che si accende di sera: va sopra la finestra della casetta."""
    sheet = Sheet((-32, -32, 64, 64), note)
    halo = sheet.radial((0, "#ffd97a", 0.75), (0.45, "#ffc25e", 0.3), (1, "#ffb14a", 0))
    pane = sheet.linear(-6, 6, (0, "#fff3b8"), (1, "#ffcf69"))
    sheet.add(oval(0, 0, 31, 27, halo), shape(quad((-7.9, 4.4), (-7.9, -4.4), (7.9, -4.4), (7.9, 4.4)), pane),
              stroke("M0 -4.4V4.4M-7.9 0H7.9", "#c98a4c", 1.3))
    return sheet


# La finestra, rispetto alla base della casetta: il centro del vetro.
WINDOW = (CABIN[0] + 21.5, CABIN[1] - 15)


def mill(sheet, x, foot):
    """La torre del mulino a vento, senza le pale: quelle girano nel gioco."""
    wall = sheet.linear(0, 0, (0, "#f7ecd9"), (0.5, "#ead9c4"), (1, "#c3b2aa"), x0=x - 12, x1=x + 12)
    sheet.add(
        oval(x, foot, 20, 3, "#5f947a", 0.4),
        shape(quad((x - 12, foot), (x - 8, foot - 32), (x + 8, foot - 32), (x + 12, foot)), wall),
        shape(f"M{points([(x - 10, foot - 31)])}Q{points([(x - 8, foot - 44), (x, foot - 46)])}"
              f"Q{points([(x + 8, foot - 44), (x + 10, foot - 31)])}Z", "#b9796a"),
        shape(f"M{points([(x - 3.4, foot)])}V{foot - 7}Q{points([(x, foot - 11), (x + 3.4, foot - 7)])}V{foot}Z", "#94705f"),
        oval(x, foot - 19, 2.4, 2.8, "#8ea3a8"),
    )


def mill_sails(note):
    """Le quattro pale del mulino, attorno al perno."""
    sheet = Sheet((-32, -32, 64, 64), note)
    for quarter in range(4):
        lattice = "".join(stroke(f"M1.4 {-y}H8", "#b79f8e", 0.8) for y in (11, 16, 21, 26))
        sheet.add(
            f'<g transform="rotate({quarter * 90 + 20})">'
            + shape("M1 -7L8.4 -7L8.4 -30L1 -30Z", "#fbf3e4") + lattice
            + stroke("M0 0V-30", "#94705f", 1.9) + "</g>"
        )
    sheet.add(oval(0, 0, 3, 3, "#94705f"), oval(-0.8, -0.8, 1.1, 1.1, "#d9b49a"))
    return sheet


def stone(x, y, r, snow="#ffffff"):
    """Un sasso tondo con il suo cappuccio di neve."""
    at = lambda *ring: blob([(x + dx * r, y + dy * r) for dx, dy in ring])
    return (
        oval(x + r * 0.2, y + r * 0.1, r * 1.25, r * 0.2, "#8fb0cc", 0.4)
        + shape(at((-1, -0.05), (-0.92, -0.42), (-0.5, -0.76), (0.1, -0.82), (0.66, -0.6), (1, -0.2), (0.96, 0.08), (0, 0.16)), "#93a9bb")
        + shape(at((-0.95, -0.1), (-0.86, -0.44), (-0.5, -0.7), (0, -0.74), (0.3, -0.4), (0.1, -0.02), (-0.4, 0.08)), "#b4c6d3")
        + shape(at((-0.93, -0.4), (-0.52, -0.82), (0.1, -0.92), (0.7, -0.68), (0.94, -0.3), (0.4, -0.42),
                   (-0.3, -0.5)), snow)
    )


def ridge(pairs, bottom):
    """Un profilo per punti, che comincia e finisce alla stessa altezza, con i fianchi spigolosi."""
    line = [(pairs[-2][0] - WIDTH, pairs[-2][1]), *pairs, (pairs[1][0] + WIDTH, pairs[1][1])]
    body = "".join(
        f"Q{points([((a[0] + b[0]) / 2, (a[1] + b[1]) / 2 + (3 if index % 2 else -3)), b])}"
        for index, (a, b) in enumerate(zip(line, line[1:]))
    )
    return f"M{points(line[:1])}{body}V{bottom}H{line[0][0]}Z"
