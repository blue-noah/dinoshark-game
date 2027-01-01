"""Un disegno smontato in pezzi che il gioco muove uno per uno: fronde, rami, foglie, fili d'erba.

Ogni pezzo ha il suo perno e può stare attaccato a un altro, come una foglia al ramo. I pezzi finiscono
su un foglio solo (`svg`), e dove stanno e come si muovono in una tabella per il gioco (`rust`).
"""

from beach.kit import Sheet, num

# Spazio vuoto attorno a ogni pezzo sul foglio: i vicini non devono affacciarsi, nemmeno sfocati.
GAP = 3


def real(value):
    """Un numero decimale come lo scrive rustfmt."""
    text = f"{round(value, 3) + 0.0:.3f}".rstrip("0")
    return text + "0" if text.endswith(".") else text


def sways(sway, pace, phase, lean=0.0):
    """Ondeggia di `sway` radianti, `pace` volte al secondo; il vento lo piega di `lean`."""
    return f"Stir::Sways {{ sway: {real(sway)}, pace: {real(pace)}, phase: {real(phase % 1)}, lean: {real(lean)} }}"


def glimmers(pace, phase):
    """Brilla e si spegne."""
    return f"Stir::Glimmers {{ pace: {real(pace)}, phase: {real(phase % 1)} }}"


def drifts(x, y, seconds, phase, share=1.0, grow=(1.0, 1.0)):
    """Se ne va di (x, y) e ricomincia ogni `seconds`; si muove solo per una parte `share` del tempo."""
    return (f"Stir::Drifts {{ by: Vec2::new({real(x)}, {real(-y)}), seconds: {real(seconds)}, phase: {real(phase % 1)}, "
            f"share: {real(share)}, grow: ({real(grow[0])}, {real(grow[1])}) }}")


def roams(x, y, seconds, phase):
    """Gira qui intorno, al massimo a (x, y) dal suo posto."""
    return f"Stir::Roams {{ reach: Vec2::new({real(x)}, {real(y)}), seconds: {real(seconds)}, phase: {real(phase % 1)} }}"


def flaps(pace, phase):
    """Si chiude e si riapre, come l'ala di una farfalla."""
    return f"Stir::Flaps {{ pace: {real(pace)}, phase: {real(phase % 1)} }}"


STILL = "Stir::Still"


class Rig:
    """I pezzi di un foglio. Le coordinate di ogni disegno partono dalla sua base: x a destra, y in giù."""

    def __init__(self, note):
        self.sheet = Sheet((0, 0, 0, 0), note)
        self.pieces, self.kinds = [], []

    def kind(self, name):
        """Comincia un disegno nuovo: i prossimi pezzi sono suoi, dal più lontano al più vicino."""
        self.kinds.append((name, len(self.pieces)))

    def drawn(self, draw, *details):
        """Quello che `draw` aggiungerebbe al foglio, da mettere in un pezzo."""
        before = len(self.sheet.parts)
        draw(self.sheet, *details)
        markup = "".join(self.sheet.parts[before:])
        del self.sheet.parts[before:]
        return markup

    def piece(self, markup, box, pivot, stir=STILL, parent=None, hour="Any"):
        """Aggiunge un pezzo che sta in `box` (sinistra, alto, destra, basso) e gira attorno a `pivot`."""
        self.pieces.append((markup, box, pivot, stir, parent, hour))
        return len(self.pieces) - 1 - self.kinds[-1][1]

    def _pack(self):
        """Un posto sul foglio per ogni pezzo: file di pezzi alti uguali, dai più alti."""
        sizes = [(int(box[2] - box[0]) + 1, int(box[3] - box[1]) + 1) for _, box, *_ in self.pieces]
        area = sum((w + GAP) * (h + GAP) for w, h in sizes)
        width = max(int(area**0.5 * 1.08), *(w + 2 * GAP for w, _ in sizes))
        x, y, row, spots = GAP, GAP, 0, {}
        for index in sorted(range(len(sizes)), key=lambda index: -sizes[index][1]):
            w, h = sizes[index]
            if x + w + GAP > width:
                x, y, row = GAP, y + row + GAP, 0
            spots[index] = (x, y)
            x, row = x + w + GAP, max(row, h)
        return sizes, spots, (width, y + row + GAP)

    def svg(self):
        sizes, spots, (width, height) = self._pack()
        self.sheet.box = (0, 0, width, height)
        self.sheet.parts = [
            f'<g transform="translate({num(spots[index][0] - box[0])} {num(spots[index][1] - box[1])})">{markup}</g>'
            for index, (markup, box, *_) in enumerate(self.pieces)
        ]
        return self.sheet.svg()

    def rust(self):
        """Le tabelle dei disegni, una per nome."""
        sizes, spots, _ = self._pack()
        out = []
        ends = [start for _, start in self.kinds[1:]] + [len(self.pieces)]
        for (name, start), end in zip(self.kinds, ends):
            rows = []
            for index in range(start, end):
                _, box, pivot, stir, parent, hour = self.pieces[index]
                (x, y), (w, h) = spots[index], sizes[index]
                home = self.pieces[start + parent][2] if parent is not None else (0, 0)
                rows.append(
                    f"Piece {{ spot: [{real(x)}, {real(y)}, {real(w)}, {real(h)}], "
                    f"pivot: Vec2::new({real((pivot[0] - box[0]) / w - 0.5)}, {real(0.5 - (pivot[1] - box[1]) / h)}), "
                    f"at: Vec2::new({real(pivot[0] - home[0])}, {real(home[1] - pivot[1])}), "
                    f"parent: {'None' if parent is None else f'Some({parent})'}, stir: {stir}, hour: Hour::{hour} }},"
                )
            out.append(f"pub const {name}: &[Piece] = &[\n" + "\n".join(rows) + "\n];\n")
        return "\n".join(out)


def around(points, margin):
    """Il riquadro che contiene i punti, con un margine."""
    xs, ys = [x for x, _ in points], [y for _, y in points]
    return min(xs) - margin, min(ys) - margin, max(xs) + margin, max(ys) + margin
