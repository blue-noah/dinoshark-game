"""Gli attrezzi per disegnare i piani della spiaggia: fogli che si ripetono, curve, sfumature."""

import math

WIDTH = 2048


def num(value):
    """Un numero corto: un decimale basta, a 64 unità per casella."""
    text = f"{value:.1f}"
    return text[:-2] if text.endswith(".0") else text


def points(pairs):
    return " ".join(f"{num(x)} {num(y)}" for x, y in pairs)


def spline(pairs, closed=False):
    """Una curva morbida che passa per tutti i punti (Catmull-Rom), senza il primo `M`."""
    count = len(pairs)

    def at(index):
        return pairs[index % count] if closed else pairs[min(max(index, 0), count - 1)]

    parts = []
    for index in range(count if closed else count - 1):
        a, b, c, d = (at(index + step) for step in (-1, 0, 1, 2))
        first = (b[0] + (c[0] - a[0]) / 6, b[1] + (c[1] - a[1]) / 6)
        second = (c[0] - (d[0] - b[0]) / 6, c[1] - (d[1] - b[1]) / 6)
        parts.append("C" + points([first, second, c]))
    return "".join(parts)


def blob(pairs):
    """Il contorno chiuso e morbido che passa per i punti."""
    return f"M{points(pairs[:1])}{spline(pairs, closed=True)}Z"


def cubic(curve, t):
    """Il punto e la direzione a `t` di una curva di Bézier."""
    (x0, y0), (x1, y1), (x2, y2), (x3, y3) = curve
    s = 1 - t
    x = s**3 * x0 + 3 * s * s * t * x1 + 3 * s * t * t * x2 + t**3 * x3
    y = s**3 * y0 + 3 * s * s * t * y1 + 3 * s * t * t * y2 + t**3 * y3
    dx = s * s * (x1 - x0) + 2 * s * t * (x2 - x1) + t * t * (x3 - x2)
    dy = s * s * (y1 - y0) + 2 * s * t * (y2 - y1) + t * t * (y3 - y2)
    length = math.hypot(dx, dy) or 1
    return (x, y), (dx / length, dy / length)


class Profile:
    """Un profilo che dopo `WIDTH` unità ricomincia uguale: somma di onde con periodo intero."""

    def __init__(self, base, *waves):
        self.base, self.waves = base, waves

    def __call__(self, x):
        turn = 2 * math.pi * x / WIDTH
        return self.base + sum(a * math.sin(k * turn + phase) for k, a, phase in self.waves)

    def line(self, shift=0, step=32):
        """I punti del profilo, un po' oltre i due bordi: così anche i tratti si ripetono."""
        return [(x, self(x) + shift) for x in range(-step, WIDTH + 2 * step, step)]

    def path(self, shift=0):
        line = self.line(shift)
        return f"M{points(line[:1])}{spline(line)}"

    def area(self, bottom, shift=0):
        """Tutto quello che sta sotto il profilo, fino a `bottom`."""
        return f"{self.path(shift)}V{num(bottom)}H-32Z"


class Sheet:
    """Un disegno SVG: sfumature e forme, nell'ordine in cui si dipingono."""

    def __init__(self, box, note):
        self.box, self.note = box, note
        self.defs, self.parts = [], []

    def linear(self, y0, y1, *stops, x0=0, x1=0):
        """Una sfumatura dritta tra due punti del foglio; ogni tappa è (dove, colore, opacità)."""
        name = f"g{len(self.defs)}"
        self.defs.append(
            f'<linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="{num(x0)}" x2="{num(x1)}" '
            f'y1="{num(y0)}" y2="{num(y1)}">{self._stops(stops)}</linearGradient>'
        )
        return f"url(#{name})"

    def radial(self, *stops, at=(0.5, 0.5), radius=0.5):
        """Una sfumatura tonda, misurata sulla forma che riempie."""
        name = f"g{len(self.defs)}"
        self.defs.append(
            f'<radialGradient id="{name}" cx="{at[0]}" cy="{at[1]}" r="{radius}">'
            f"{self._stops(stops)}</radialGradient>"
        )
        return f"url(#{name})"

    def clip(self, shape):
        name = f"g{len(self.defs)}"
        self.defs.append(f'<clipPath id="{name}">{shape}</clipPath>')
        return f"url(#{name})"

    @staticmethod
    def _stops(stops):
        return "".join(
            f'<stop offset="{offset}" stop-color="{color}"'
            + (f' stop-opacity="{more[0]}"' if more else "")
            + "/>"
            for offset, color, *more in stops
        )

    def add(self, *markup):
        self.parts.extend(markup)

    def around(self, left, right, markup):
        """Una forma tra `left` e `right`: se esce da un bordo rientra dall'altro."""
        self.add(markup)
        for shift, crosses in ((WIDTH, left < 0), (-WIDTH, right > WIDTH)):
            if crosses:
                self.add(f'<g transform="translate({shift} 0)">{markup}</g>')

    def svg(self):
        x, y, width, height = self.box
        # Il gioco legge i disegni da 0 0: chi parte più in basso sposta tutto in su.
        body = "\n".join(self.parts)
        if (x, y) != (0, 0) and width == WIDTH:
            body = f'<g transform="translate({-x} {-y})">\n{body}\n</g>'
            x = y = 0
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x} {y} {width} {height}">\n'
            f"<!-- {self.note} -->\n<defs>\n" + "\n".join(self.defs) + f"\n</defs>\n{body}\n</svg>\n"
        )


def shape(d, fill, more=""):
    return f'<path d="{d}" fill="{fill}"{more}/>'


def stroke(d, color, width, opacity=1.0):
    return (
        f'<path d="{d}" fill="none" stroke="{color}" stroke-width="{num(width)}" '
        f'stroke-linecap="round" stroke-linejoin="round"'
        + (f' stroke-opacity="{opacity}"' if opacity < 1 else "")
        + "/>"
    )


def oval(x, y, rx, ry, fill, opacity=1.0):
    return f'<ellipse cx="{num(x)}" cy="{num(y)}" rx="{num(rx)}" ry="{num(ry)}" fill="{fill}"' + (
        f' fill-opacity="{opacity}"/>' if opacity < 1 else "/>"
    )


def blade(x, y, dx, dy, width, bend, fill):
    """Un filo d'erba o una fogliolina: larga alla base, a punta in cima, piegata di `bend`."""
    length = math.hypot(dx, dy) or 1
    nx, ny = -dy / length, dx / length
    half = width / 2
    mid = (x + dx * 0.55 + nx * bend, y + dy * 0.55 + ny * bend)
    tip = (x + dx, y + dy)
    a, b = (x + nx * half, y + ny * half), (x - nx * half, y - ny * half)
    c = (mid[0] + nx * half * 0.9, mid[1] + ny * half * 0.9)
    d = (mid[0] - nx * half * 0.9, mid[1] - ny * half * 0.9)
    return shape(f"M{points([a])}Q{points([c, tip])}Q{points([d, b])}Z", fill)
