"""Gli attrezzi comuni dei disegni: l'SVG che si compone a strati, gli occhi, le guance, le ruote
del movimento. Le misure sono in unità: un punto dello sprite dell'Amiga sono 4 unità."""

import math
from contextlib import contextmanager

INK = "#2b2c4a"
# Le corna dei demoniaci: chiare in punta, scure alla base.
EMBER = ("#ff9a8c", "#d8324a", "#7a2048")
OUTLINE = 5.5
STEPS = 8
WIDTH, HEIGHT = 192, 160


def wave(index, offset=0.0):
    """Il seno del ciclo al fotogramma `index`, spostato di `offset` giri."""
    return math.sin(math.tau * (index / STEPS + offset))


def foot(index, offset, reach, lift):
    """Un piede nel ciclo del passo: metà a terra, spinto indietro, e metà in aria, in avanti."""
    phase = (index / STEPS + offset) % 1
    if phase < 0.5:
        return reach * (1 - 4 * phase), 0.0
    swing = (phase - 0.5) * 2
    return -reach * math.cos(math.pi * swing), lift * math.sin(math.pi * swing)


def num(value):
    """Un numero corto: due decimali bastano."""
    return f"{round(value, 2) + 0:g}"


def path(*parts):
    """Una stringa `d` da lettere e numeri mescolati."""
    return " ".join(part if isinstance(part, str) else num(part) for part in parts)


def smooth(points, closed=False):
    """Una curva morbida per tutti i `points` (Catmull-Rom)."""
    count = len(points)

    def at(index):
        return points[index % count] if closed else points[min(max(index, 0), count - 1)]

    out = [f"M{num(points[0][0])} {num(points[0][1])}"]
    for index in range(count if closed else count - 1):
        before, start, end, after = (at(index + step) for step in (-1, 0, 1, 2))
        out.append(
            "C"
            + " ".join(
                num(value)
                for value in (
                    start[0] + (end[0] - before[0]) / 6,
                    start[1] + (end[1] - before[1]) / 6,
                    end[0] - (after[0] - start[0]) / 6,
                    end[1] - (after[1] - start[1]) / 6,
                    *end,
                )
            )
        )
    return " ".join(out) + (" Z" if closed else "")


def rotate(angle, x, y):
    return f"rotate({num(angle)} {num(x)} {num(y)})"


MIRROR = f"matrix(-1 0 0 1 {WIDTH} 0)"


class Drawing:
    """Un fotogramma che si compone dal fondo verso chi guarda."""

    def __init__(self):
        self.defs = []
        self.parts = []
        self.count = 0

    def name(self):
        self.count += 1
        return f"d{self.count}"

    def _stops(self, stops):
        out = []
        for offset, colour, *opacity in stops:
            see = f' stop-opacity="{num(opacity[0])}"' if opacity else ""
            out.append(f'<stop offset="{num(offset)}" stop-color="{colour}"{see}/>')
        return "".join(out)

    def linear(self, x1, y1, x2, y2, *stops):
        """Una sfumatura dritta, con coordinate fisse nel disegno; dà il riempimento."""
        name = self.name()
        self.defs.append(
            f'<linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="{num(x1)}" y1="{num(y1)}" '
            f'x2="{num(x2)}" y2="{num(y2)}">{self._stops(stops)}</linearGradient>'
        )
        return f"url(#{name})"

    def radial(self, cx, cy, radius, *stops):
        name = self.name()
        self.defs.append(
            f'<radialGradient id="{name}" gradientUnits="userSpaceOnUse" cx="{num(cx)}" cy="{num(cy)}" '
            f'r="{num(radius)}">{self._stops(stops)}</radialGradient>'
        )
        return f"url(#{name})"

    def add(self, text):
        self.parts.append(text)

    @contextmanager
    def group(self, transform=None, inside=None, opacity=None):
        """Un gruppo spostato, ritagliato dentro la sagoma `inside`, o in trasparenza."""
        given = ""
        if inside is not None:
            name = self.name()
            self.defs.append(f'<clipPath id="{name}"><path d="{inside}"/></clipPath>')
            given += f' clip-path="url(#{name})"'
        if opacity is not None:
            given += f' opacity="{num(opacity)}"'
        # Il ritaglio si muove con il gruppo: la sagoma è scritta nelle sue coordinate.
        if transform:
            given += f' transform="{transform}"'
        self.add(f"<g{given}>")
        yield
        self.add("</g>")

    def shape(self, d, fill, width=OUTLINE, transform=None):
        """Una forma con il contorno scuro."""
        move = f' transform="{transform}"' if transform else ""
        self.add(
            f'<path d="{d}" fill="{fill}" stroke="{INK}" stroke-width="{num(width)}" '
            f'stroke-linejoin="round" stroke-linecap="round"{move}/>'
        )

    def edge(self, d, width=OUTLINE):
        """Solo il contorno, da passare sopra i dettagli già disegnati."""
        self.line(d, INK, width)

    def horn(self, x, y, size, turn, colours, width=OUTLINE - 1, flip=False):
        """Un corno curvo con la base tonda in `(x, y)`; la punta guarda a destra, o a sinistra."""
        d = path(
            "M", -9, 0, "C", -15, -10, -13, -22, 1, -30, "Q", 5, -31, 5, -27, "C", 4, -19, 7, -12, 11, -3, "C", 7, 4, -5, 5, -9, 0, "Z"
        )
        move = f"translate({num(x)} {num(y)}) rotate({num(turn)}) scale({num(-size if flip else size)} {num(size)})"
        with self.group(transform=move):
            self.fill(d, self.linear(-8, -26, 7, 2, (0, colours[0]), (0.45, colours[1]), (1, colours[2])))
            with self.group(inside=d):
                self.line(path("M", -12, -4, "Q", 0, 3, 11, -6, "M", -11, -11, "Q", -1, -5, 8, -12, "M", -8, -18, "Q", 0, -13, 5, -19), colours[2], 1.9, 0.65)
                self.line(path("M", -6.6, -6, "C", -9, -13, -6.4, -19, -1, -23.4), "#ffffff", 2, 0.65)
            self.edge(d, width / size)

    def outline(self, *shapes, width=OUTLINE):
        """Il contorno di più forme insieme: tra una e l'altra non resta la riga. Ogni forma è la
        sua `d`, o la coppia con la sua trasformazione."""
        for one in shapes:
            d, transform = one if isinstance(one, tuple) else (one, None)
            self.shape(d, INK, width, transform)

    def fill(self, d, fill, opacity=None, transform=None):
        see = f' opacity="{num(opacity)}"' if opacity is not None else ""
        move = f' transform="{transform}"' if transform else ""
        self.add(f'<path d="{d}" fill="{fill}"{see}{move}/>')

    def line(self, d, colour, width, opacity=None):
        see = f' opacity="{num(opacity)}"' if opacity is not None else ""
        self.add(
            f'<path d="{d}" fill="none" stroke="{colour}" stroke-width="{num(width)}" '
            f'stroke-linecap="round" stroke-linejoin="round"{see}/>'
        )

    def oval(self, cx, cy, rx, ry, fill, stroke=0, turn=0, opacity=None):
        edge = f' stroke="{INK}" stroke-width="{num(stroke)}"' if stroke else ""
        move = f' transform="{rotate(turn, cx, cy)}"' if turn else ""
        see = f' opacity="{num(opacity)}"' if opacity is not None else ""
        self.add(
            f'<ellipse cx="{num(cx)}" cy="{num(cy)}" rx="{num(rx)}" ry="{num(ry)}" fill="{fill}"{edge}{move}{see}/>'
        )

    def dots(self, colour, opacity, *dots):
        for x, y, radius in dots:
            self.oval(x, y, radius, radius, colour, opacity=opacity)

    def cheek(self, cx, cy, rx=10, ry=8):
        """Una guancia che sfuma, con due segni di luce."""
        glow = self.radial(0, 0, 1, (0, "#ee5f97", 0.95), (0.55, "#dd5a94", 0.7), (1, "#dd5a94", 0))
        with self.group(transform=f"translate({num(cx)} {num(cy)}) scale({num(rx)} {num(ry)})"):
            self.oval(0, 0, 1, 1, glow)
        self.line(
            path("M", cx - rx * 0.4, cy, "l 1.8 -2.8 M", cx + rx * 0.1, cy + 0.8, "l 1.8 -2.8"),
            "#ffe3ec",
            1.5,
            0.85,
        )

    def dark_eye(self, cx, cy, rx, ry, iris=("#6d9be0", "#33508f", "#1d1b36")):
        """L'occhio del dinoshark: iride che si accende in basso, pupilla, due riflessi."""
        glow = self.radial(
            cx, cy + ry * 0.75, ry * 1.5, (0, iris[0]), (0.5, iris[1]), (1, iris[2])
        )
        self.oval(cx, cy, rx, ry, glow, stroke=2.6)
        self.oval(cx + 0.3, cy - ry * 0.05, rx * 0.56, ry * 0.6, "#14122a")
        self.line(
            path("M", cx - rx * 0.55, cy + ry * 0.48, "Q", cx, cy + ry * 1.02, cx + rx * 0.58, cy + ry * 0.45),
            "#b5d6fa",
            max(1.3, rx * 0.17),
            0.75,
        )
        self.oval(cx + rx * 0.34, cy - ry * 0.42, rx * 0.36, ry * 0.33, "#ffffff")
        self.oval(cx - rx * 0.38, cy + ry * 0.35, rx * 0.17, ry * 0.15, "#ffffff", opacity=0.9)

    def ball_eye(self, cx, cy, radius, look=(3.5, 0.5), iris=("#7fb2ea", "#3b62a8", "#22224a")):
        """Un occhio tondo e bianco che sporge, con l'iride girata verso `look`."""
        white = self.radial(
            cx - radius * 0.25, cy - radius * 0.3, radius * 1.4, (0, "#ffffff"), (0.6, "#fbfbff"), (1, "#c3c4de")
        )
        self.oval(cx, cy, radius, radius, white, stroke=OUTLINE - 0.7)
        self.dark_eye(cx + look[0], cy + look[1], radius * 0.56, radius * 0.62, iris)

    def angry_eye(self, cx, cy, rx, ry, tilt, lid, look=0.0, stroke=OUTLINE - 0.7, cover=0.18, brow=0):
        """Un occhio giallo da demonietto: la palpebra pesante `lid` scende inclinata di `tilt` gradi,
        la pupilla è una fessura. Con `brow` l'occhio non sporge: sopra c'è un sopracciglio spesso
        così, e niente palpebra."""
        glow = self.radial(cx, cy + ry * 0.2, max(rx, ry) * 1.2, (0, "#fff08a"), (0.5, "#ffd23f"), (1, "#f07a2c"))
        ball = path(
            "M", cx - rx, cy, "A", rx, ry, "0 1 1", cx + rx, cy, "A", rx, ry, "0 1 1", cx - rx, cy, "Z"
        )
        edge = cy - ry * cover
        if brow:
            # Sotto il sopracciglio, inclinato, c'è solo la metà bassa dell'occhio.
            lean = math.radians(tilt)
            ux, uy = math.cos(lean), math.sin(lean)
            far = 3 * max(rx, ry)
            below = path(
                "M", cx - ux * far, edge - uy * far, "L", cx + ux * far, edge + uy * far,
                "L", cx + ux * far - uy * far, edge + uy * far + ux * far, "L", cx - ux * far - uy * far, edge - uy * far + ux * far, "Z",
            )
            with self.group(inside=below):
                self.oval(cx, cy, rx, ry, INK, stroke=stroke)
        else:
            self.oval(cx, cy, rx, ry, INK, stroke=stroke)
        with self.group(inside=below if brow else ball), self.group(inside=ball):
            self.fill(ball, glow)
            self.oval(cx + look, cy + ry * 0.12, rx * 0.24, ry * 0.72, "#7a1236")
            self.oval(cx + look, cy + ry * 0.12, rx * 0.12, ry * 0.58, "#2a0a24")
            self.oval(cx + look + rx * 0.36, cy + ry * 0.3, rx * 0.16, ry * 0.16, "#ffffff", opacity=0.95)
            if not brow:
                with self.group(transform=rotate(tilt, cx, edge)):
                    self.fill(path("M", cx - 3 * rx, edge - 4 * ry, "H", cx + 3 * rx, "V", edge, "H", cx - 3 * rx, "Z"), lid)
                    self.line(path("M", cx - 3 * rx, edge, "H", cx + 3 * rx), INK, 3.6)
        if brow:
            long = rx + 4
            with self.group(transform=rotate(tilt, cx, edge)):
                self.fill(
                    path("M", cx - long, edge, "Q", cx - long, edge - brow * 1.5, cx, edge - brow, "Q", cx + long, edge - brow * 0.9, cx + long, edge, "Q", cx + long, edge + brow * 0.5, cx + rx * 0.6, edge + brow * 0.35, "L", cx - rx * 0.6, edge + brow * 0.35, "Q", cx - long, edge + brow * 0.5, cx - long, edge, "Z"),
                    INK,
                )

    def svg(self, note):
        body = "\n  ".join(self.parts)
        defs = "\n    ".join(self.defs)
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {HEIGHT}">\n'
            f"  <!-- {note} -->\n  <defs>\n    {defs}\n  </defs>\n  {body}\n</svg>\n"
        )
