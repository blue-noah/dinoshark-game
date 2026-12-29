"""Gli attrezzi comuni dei cibi, sopra quelli degli animaletti: la buccia con le luci già dentro,
le foglie, i piccioli, le bacche. Un punto dello sprite dell'Amiga sono 4 unità: 32 × 32 punti sono
128 × 128 unità."""

import math

from critters.kit import INK, STEPS, Drawing, num, path, rotate, smooth, wave

__all__ = [
    "BARK", "GREEN", "INK", "LEAF", "LIME", "STEPS", "Food", "breath", "path", "ring", "rotate", "scale", "smooth", "wave",
]

# La cornice intorno alle 128 unità: chi si allunga non deve uscire dal disegno.
VIEW = "-3 -6 134 134"
# Quanto è grande il disegno prima dei punti per unità: 96 unità, cioè 192 punti di lato.
DRAWN = 96
EDGE = 5
LEAF = ("#a8e05a", "#53b339", "#2a7d3c")
GREEN = ("#7ccb4a", "#3a9a40", "#1f6440")
LIME = ("#d9f28a", "#a6d84e", "#5fae3c")
BARK = ("#b9785a", "#7d4a44", "#4d2f3c")


def breath(index, offset=0.0):
    """Da 0 a 1 e ritorno, una volta per giro."""
    return math.sin(math.pi * (index / STEPS + offset)) ** 2


def scale(sx, sy, x=64, y=119):
    """Schiaccia o allunga tenendo fermo il punto `(x, y)`: di solito dove il cibo appoggia."""
    return f"translate({num(x)} {num(y)}) scale({num3(sx)} {num3(sy)}) translate({num(-x)} {num(-y)})"


def num3(value):
    """Un numero con quattro decimali: alle scale due non bastano."""
    return f"{round(value, 4):g}"


def ring(cx, cy, rx, ry=None):
    """Un'ellisse come `d`, per i contorni e i ritagli."""
    ry = rx if ry is None else ry
    return path("M", cx - rx, cy, "A", rx, ry, "0 1 1", cx + rx, cy, "A", rx, ry, "0 1 1", cx - rx, cy, "Z")


class Food(Drawing):
    """Il fotogramma di un cibo."""

    def skin(self, d, colours, cx, cy, radius, details=None, shade=0.4, rim=0.55, edge=EDGE):
        """Una buccia: luce in alto a sinistra, ombra dentro il bordo in basso a destra, un filo di
        luce sul bordo illuminato. `details` disegna quello che sta sulla buccia, sotto le luci."""
        light, main, deep = colours
        self.fill(
            d,
            self.radial(cx - radius * 0.38, cy - radius * 0.42, radius * 1.65, (0, light), (0.42, main), (0.72, main), (1, deep)),
        )
        with self.group(inside=d):
            if details:
                details()
            for size, see in ((0.42, 0.45), (0.2, 0.75)):
                with self.group(transform=f"translate({num(-radius * 0.05)} {num(-radius * 0.06)})", opacity=shade * see):
                    self.line(d, deep, radius * size)
            with self.group(transform="translate(4.4 4.6)", opacity=rim):
                self.line(d, light, 3)
        self.edge(d, edge)

    def gloss(self, x, y, size=1.0, turn=0, opacity=0.95):
        """Il riflesso lucido: un fagiolo bianco e una goccia sotto."""
        with self.group(transform=f"translate({num(x)} {num(y)}) rotate({num(turn)}) scale({num(size)})", opacity=opacity):
            self.fill("M-7 4 C-8 -4 -1 -11 7 -10.5 C10.5 -10 9.5 -6.5 6.5 -5.5 C1 -3.6 -1.5 0 -2.4 4 C-3.2 7.4 -6.7 7.4 -7 4 Z", "#ffffff")
            self.oval(-5.4, 12, 2, 2.9, "#ffffff", turn=8)

    def leaf(self, x, y, length, width, angle, colours=LEAF, edge=EDGE - 0.8, bend=0.0, veins=3, base=0.06, blunt=False):
        """Una foglia dalla base `(x, y)` verso `angle` gradi; `bend` la incurva, `blunt` le
        fa la punta tonda, a paletta."""
        l, w, b = length, width / 2, bend * length
        rib = path("M", 0, 0, "Q", l * 0.5, b, l, 0)
        upper = path("M", 0, -w * base, "C", l * 0.2, -w * 1.15 + b * 0.6, l * 0.62, -w * 1.25 + b * 0.8, l, 0)
        d = upper + path("C", l * 0.72, w * 1.1 + b * 0.8, l * 0.24, w * 1.25 + b * 0.6, 0, w * base, "Z")
        if blunt:
            d = smooth(
                [(0, -w * base), (l * 0.25, -w * 0.5), (l * 0.5, -w * 0.92), (l * 0.76, -w), (l * 0.95, -w * 0.6), (l, 0),
                 (l * 0.95, w * 0.6), (l * 0.76, w), (l * 0.5, w * 0.92), (l * 0.25, w * 0.5), (0, w * base)], closed=True)
        with self.group(transform=f"translate({num(x)} {num(y)}) rotate({num(angle)})"):
            light, main, deep = colours
            self.fill(d, self.linear(0, 0, l, 0, (0, deep), (0.35, main), (1, main)))
            with self.group(inside=d):
                # La metà di sopra prende la luce, quella di sotto è in ombra.
                lit = path("M", 0, 0, "Q", l * 0.5, b, l, 0, "L", l, -2 * w - abs(b), "L", 0, -2 * w - abs(b), "Z")
                dark = path("M", 0, 0, "Q", l * 0.5, b, l, 0, "L", l, 2 * w + abs(b), "L", 0, 2 * w + abs(b), "Z")
                facing = math.cos(math.radians(angle)) >= 0
                self.fill(lit if facing else dark, light, 0.55)
                self.fill(dark if facing else lit, deep, 0.5)
                for one in range(veins):
                    at = l * (0.24 + 0.52 * one / max(1, veins - 1))
                    mid = b * 2 * (at / l) * (1 - at / l)
                    self.line(
                        path("M", at + l * 0.12, mid - w * 0.8, "Q", at + l * 0.06, mid - w * 0.3, at, mid, "Q", at + l * 0.06, mid + w * 0.3, at + l * 0.12, mid + w * 0.8),
                        deep, 1.3, 0.55,
                    )
                self.line(rib, light, 2, 0.9)
            self.edge(d, edge)

    def tube(self, d, width, colours, shift=(-1, -0.6), edge=EDGE):
        """Un picciolo lungo la linea `d`: contorno, corpo e un filo di luce."""
        light, main, deep = colours
        self.line(d, INK, width + edge)
        self.line(d, deep, width)
        with self.group(transform=f"translate({num(shift[0] * width * 0.1)} {num(shift[1] * width * 0.1)})"):
            self.line(d, main, width * 0.72)
        with self.group(transform=f"translate({num(shift[0] * width * 0.2)} {num(shift[1] * width * 0.2)})"):
            self.line(d, light, width * 0.26, 0.85)

    def berry(self, x, y, r, colours, edge=3.4, shine=1.0, glow=None):
        """Una bacca tonda e lucida, con la luce che rimbalza in basso."""
        light, main, deep = colours
        self.oval(x, y, r, r, self.radial(x - r * 0.35, y - r * 0.4, r * 1.6, (0, light), (0.4, main), (1, deep)))
        self.line(
            path("M", x + r * 0.66, y + r * 0.2, "A", r * 0.7, r * 0.7, "0 0 1", x - r * 0.1, y + r * 0.7), glow or light, r * 0.13, 0.5
        )
        self.line(ring(x, y, r), INK, edge)
        if shine:
            self.oval(x - r * 0.36, y - r * 0.42, r * 0.26, r * 0.17, "#ffffff", turn=-35, opacity=0.92 * shine)
            self.oval(x - r * 0.6, y - r * 0.05, r * 0.08, r * 0.1, "#ffffff", opacity=0.8 * shine)

    def spark(self, x, y, size):
        """Una stella di luce a quattro punte."""
        if size > 0.4:
            k = size * 0.16
            self.fill(
                path("M", x, y - size, "Q", x + k, y - k, x + size, y, "Q", x + k, y + k, x, y + size, "Q", x - k, y + k, x - size, y, "Q", x - k, y - k, x, y - size, "Z"),
                "#ffffff",
            )

    def svg(self, note):
        body = super().svg(note).split("\n", 1)[1]
        return f'<svg xmlns="http://www.w3.org/2000/svg" width="{DRAWN}" height="{DRAWN}" viewBox="{VIEW}">\n{body}'
