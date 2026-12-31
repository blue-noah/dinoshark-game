"""Gli effetti della spiaggia sull'Amiga: stelline, spruzzi, bolla, e il dinoshark che dorme (ADR 0065).

Scrive beach/src/art/effects.rs ed effects.bin, con i colori degli sprite, e con --sheet FILE li mostra ingranditi.
Si lancia da amiga/: python3 art/effects/effects.py [--sheet FILE]
"""
import math
import re
import subprocess
import sys
from pathlib import Path

INK, WHITE, NAVY, SKIN, PINK, RED, MAROON, YELLOW, SHADE, PALE = "1", "3", "4", "5", "6", "7", "8", "a", "d", "e"
DRAWINGS = Path("beach/src/art/drawings.rs").read_text()


def drawing(name):
    body = re.search(r"\b" + name + r"\b[^=]*= \[(.*?)\];", DRAWINGS, re.S)[1]
    return [list(row) for row in re.findall(r'"([^"]*)"', body)]


def blank(width, rows):
    return [["."] * width for _ in range(rows)]


def dot(art, x, y, colour):
    if 0 <= y < len(art) and 0 <= x < len(art[0]):
        art[y][x] = colour


def stamp(art, left, top, rows):
    for y, row in enumerate(rows):
        for x, colour in enumerate(row):
            if colour != ".":
                dot(art, left + x, top + y, colour)


def outlined(rows):
    """Il disegno `rows` con il contorno scuro tutto intorno, un punto più grande per lato."""
    art = blank(len(rows[0]) + 2, len(rows) + 2)
    points = [(x + 1, y + 1, c) for y, row in enumerate(rows) for x, c in enumerate(row) if c != "."]
    for x, y, _ in points:
        for side, down in ((-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)):
            dot(art, x + side, y + down, INK)
    for x, y, colour in points:
        dot(art, x, y, colour)
    return art


def around(centre, radius, count, start=90):
    """`count` punti in cerchio, il primo verso l'alto."""
    x, y = centre
    turns = [math.radians(start + 360 * index / count) for index in range(count)]
    return [(round(x + radius * math.cos(turn)), round(y - radius * math.sin(turn))) for turn in turns]


# --- le stelline di quando mangia: `m` prende il colore del cibo -------------------------------
STARS = [
    ["....1....", "...1m1...", "...1m1...", ".111m111.", "1mm333mm1", ".111m111.", "...1m1...", "...1m1...", "....1...."],
    ["...1...", "..1m1..", ".11m11.", "1mm3mm1", ".11m11.", "..1m1..", "...1..."],
    ["..m..", "..m..", "mm3mm", "..m..", "..m.."],
    [".m.", "m3m", ".m."],
]


def burst():
    frames = []
    for star, radius, fall in ((0, 7, 0), (0, 12, 0), (1, 15, 1), (2, 17, 2), (3, 18, 4)):
        art = blank(48, 48)
        for x, y in around((24, 22), radius, 6):
            half = len(STARS[star]) // 2
            stamp(art, x - half, y - half + fall, STARS[star])
        frames.append(art)
    return frames


# --- gli spruzzi: una corona d'acqua che si apre e ricade -------------------------------------
DROPS = [["..1..", ".151.", "15351", "15551", ".111."], [".1.", "151", "151", ".1."], ["5", "5"]]


def splash():
    frames = []
    # Per ogni quadro: mezza larghezza e altezza della corona, e le gocce (da dove, quanto in alto).
    steps = [
        (7, 9, []),
        (11, 15, [(-13, 14, 1), (13, 14, 1), (0, 20, 0)]),
        (14, 11, [(-18, 19, 0), (18, 19, 0), (-7, 24, 1), (7, 24, 1)]),
        (17, 5, [(-22, 15, 1), (22, 15, 1), (-10, 19, 0), (10, 19, 0)]),
        (20, 2, [(-24, 6, 2), (24, 6, 2), (-13, 9, 1), (13, 9, 1)]),
    ]
    for half, height, drops in steps:
        art = blank(64, 32)
        top = {}
        for x in range(-half, half + 1):
            # Bassa in mezzo, alta verso i lati, e lì ricade in fretta: è una corona vista di fronte.
            side = abs(x) / half
            lip = 0.4 + 0.6 * (side / 0.72) ** 2 if side < 0.72 else max(0, 1 - ((side - 0.72) / 0.28) ** 1.6)
            wave = (2 if height > 6 else 0.7) * math.cos(x * math.pi / 3) * (1 - side)
            top[x] = max(0, round(height * lip + wave))
        for x, rise in top.items():
            for up in range(rise + 1):
                near = min(top.get(x - 1, 0), top.get(x + 1, 0))
                if (up == rise or up > near) and height > 6:
                    colour = INK if up > 1 else WHITE
                elif up >= rise - 2 or up < 2:
                    colour = WHITE
                else:
                    colour = SKIN
                dot(art, 32 + x, 31 - up, colour)
        for x, up, kind in drops:
            shape = DROPS[kind]
            stamp(art, 32 + x - len(shape[0]) // 2, 31 - up - len(shape) // 2, shape)
        frames.append(art)
    return frames


# --- la bolla: vetro sottile, un riflesso in alto a sinistra e uno piccolo in basso ------------
def bubble():
    frames = []
    for wide, tall in ((22, 21), (21, 22)):
        art = blank(48, 48)
        for y in range(48):
            for x in range(48):
                out = lambda grow: ((x - 23.5) / (wide + grow)) ** 2 + ((y - 23.5) / (tall + grow)) ** 2
                if out(0.5) > 1:
                    continue
                turn = math.degrees(math.atan2(23.5 - y, x - 23.5)) % 360
                if out(-0.5) > 1:
                    art[y][x] = SKIN if turn < 200 else NAVY
                elif out(-1.5) > 1:
                    art[y][x] = WHITE if turn < 190 else SKIN
        # Il riflesso: un arco spesso in alto a sinistra.
        for turn in range(118, 156):
            for deep in (5, 6):
                a = math.radians(turn)
                dot(art, round(23.5 + (wide - deep) * math.cos(a)), round(23.5 - (tall - deep) * math.sin(a)), WHITE)
        frames.append(art)
    # Scoppia: resta qualche tratto di vetro che si allontana.
    pop = blank(48, 48)
    for turn in range(0, 360, 45):
        a = math.radians(turn + 22)
        for far, colour in ((19, WHITE), (20, WHITE), (21, SKIN), (22, SKIN), (23, SKIN)):
            dot(pop, round(23.5 + far * math.cos(a)), round(23.5 - far * math.sin(a)), colour)
    frames.append(pop)
    return frames


# --- il dinoshark nel letto: 48 colonne come il letto, dalla sua riga 1 in giù ------------------
# La prima riga, colonna per colonna, dove comincia la coperta: da lì in giù si vede il letto.
def cover(x):
    if x < 21:
        return 26
    return max(25, 24 + (x - 24) // 2)


# L'occhio chiuso, al posto di quello aperto, che comincia da questa colonna e da questa riga.
EYELID = ["5555555", "5555555", "5155515", "5511155", "5555555"]
EYE = (29, 10)


def asleep():
    frames = []
    body = drawing("DINOSHARK_BREATHE")
    for breath in (0, 1):
        art = blank(48, 40)
        left, top, neck = -6, 7 + breath, 27
        face = [row[:] for row in body]
        stamp(face, *EYE, EYELID)
        for y, row in enumerate(face):
            for x, colour in enumerate(row):
                if colour != "." and x >= neck and y + top < cover(x + left):
                    dot(art, x + left, y + top, colour)
        # La schiena, che scende tonda sotto la coperta.
        crest = next(y for y, row in enumerate(face) if row[neck] == INK) + top
        ends = [(20, 0), (19, 1), (18, 2), (17, 3), (16, 5)]
        for index, (x, down) in enumerate(ends):
            following = ends[index + 1][1] if index + 1 < len(ends) else 40
            for line in range(crest + down, cover(x)):
                dot(art, x, line, INK if line < crest + max(down + 1, following) else SKIN)
        frames.append([row[:] for row in art[1:33]])
    return frames


CAP = [
    "......111111.....",
    "....1177777711...",
    "...177777777771..",
    "..18777777777771.",
    "..18717777777771.",
    ".11811eeeeeeeeee1",
    "1333113333333333e",
    "13331.1111111111.",
    "1ee1.............",
    ".11..............",
]
ZEDS = [["33333", "...3.", "..3..", ".3...", "33333"], ["3333", "..3.", ".3..", "3333"]]


def nightcap():
    art = blank(48, 16)
    stamp(art, 0, 0, CAP)
    return [art]


def dream():
    frames = []
    for big, small in ((None, (12, 21)), ((13, 14), None), ((17, 8), (12, 21)), ((22, 1), (14, 15))):
        art = blank(48, 28)
        if big:
            stamp(art, *big, outlined(ZEDS[0]))
        if small:
            stamp(art, *small, outlined(ZEDS[1]))
        frames.append(art)
    return frames


EFFECTS = [
    ("BURST", "Le stelline di quando mangia: `m` è il colore del cibo.", burst()),
    ("SPLASH", "Gli spruzzi di quando cade in acqua, con la superficie in fondo.", splash()),
    ("BUBBLE", "La bolla che lo salva: due quadri che tremano, e lo scoppio.", bubble()),
    ("ASLEEP", "Il dinoshark che dorme, allineato al letto: manca quello che sta sotto la coperta.", asleep()),
    ("NIGHTCAP", "La cuffia da notte.", nightcap()),
    ("DREAM", "Le zeta di chi dorme.", dream()),
]


WIDE = 64  # i punti di uno sprite


def words(art, inside):
    """Le parole con i punti di cui `inside(colore)` è vero, riga per riga: quattro per riga."""
    for y, row in enumerate(art):
        for half in range(WIDE // 16):
            points = (row + ["."] * WIDE)[16 * half : 16 * half + 16]
            yield y, half, sum(0x8000 >> x for x, c in enumerate(points) if c != "." and inside(c))


def packed(art):
    """Le parole non vuote di una coppia agganciata: il posto nei dati dei suoi due sprite, contati di
    seguito senza le parole di controllo, e la parola."""
    out = []
    for plane in range(4):
        for y, half, word in words(art, lambda c: int(c, 16) >> plane & 1):
            if word:
                out.append((plane // 2 * 8 * len(art) + 8 * y + 4 * (plane % 2) + half, word))
    return sorted(out)


def dyed(art):
    """Le stelline prendono il colore al volo: il posto, i punti da colorare, quelli scuri o bianchi, e
    quelli bianchi."""
    layers = zip(words(art, lambda c: c == "m"), words(art, lambda c: c in "13"), words(art, lambda c: c == "3"))
    return [(8 * y + half, m, dark, white) for (y, half, m), (_, _, dark), (_, _, white) in layers if m or dark]


def rust():
    out = ["//! Gli effetti della spiaggia, scritti da `art/effects/effects.py`: non si cambiano a mano.", ""]
    data = []
    for name, about, frames in EFFECTS:
        rows, starts = len(frames[0]), []
        pack = dyed if name == "BURST" else packed
        for frame in frames:
            starts.append(len(data))
            data += [word for entry in pack(frame) for word in entry]
        starts.append(len(data))
        out += [f"/// {about}", "/// Le righe, e dove comincia ogni quadro in `effects.bin`, in parole, e dove finisce l'ultimo."]
        out += [f"pub const {name}_ROWS: usize = {rows};", f"pub const {name}: [usize; {len(starts)}] = {starts};", ""]
    Path("beach/src/art/effects.bin").write_bytes(b"".join(int(word).to_bytes(2, "big") for word in data))
    return "\n".join(out[:-1]) + "\n"


def sheet(path):
    from PIL import Image

    def palette(name):
        body = re.search(name + r"[^=]*= \[(.*?)\];", DRAWINGS, re.S)[1]
        return [None] + [int(x.replace("_", ""), 16) for x in re.findall(r"0x[0-9A-F_]+", body)]

    sprites, scenery = palette("SPRITE_COLORS"), palette("SCENERY_COLORS")

    def put(image, art, left, top, colours):
        for y, row in enumerate(art):
            for x, c in enumerate(row):
                if c != ".":
                    v = colours[9 if c == "m" else int(c, 16)]
                    if 0 <= left + x < image.width and 0 <= top + y < image.height:
                        image.putpixel((left + x, top + y), (v >> 16, v >> 8 & 255, v & 255))

    page = Image.new("RGB", (5 * 66, 6 * 52), (112, 190, 214))
    for line, (name, _, frames) in enumerate(EFFECTS):
        for column, frame in enumerate(frames):
            left, top = column * 66 + 1, line * 52 + 2
            if name == "BUBBLE":
                put(page, drawing("DINOSHARK_STAND"), left, top + 10, sprites)
            if name in ("ASLEEP", "NIGHTCAP"):
                put(page, drawing("BED_0"), left, top, scenery)
            if name == "NIGHTCAP":
                put(page, asleep()[0], left, top + 1, sprites)
                put(page, frame, left + CAP_AT[0], top + CAP_AT[1], sprites)
                continue
            put(page, frame, left, top + (1 if name == "ASLEEP" else 0), sprites)
    page.resize((page.width * 5, page.height * 5), 0).save(path)


CAP_AT = (16, 8)
if __name__ == "__main__":
    Path("beach/src/art/effects.rs").write_text(rust())
    subprocess.run(["rustfmt", "--edition", "2024", "beach/src/art/effects.rs"], check=True)
    if "--sheet" in sys.argv:
        sheet(sys.argv[sys.argv.index("--sheet") + 1])
