# /// script
# requires-python = ">=3.14"
# dependencies = ["pillow"]
# ///
"""Gli effetti della spiaggia sull'Amiga: stelline, spruzzi, bolla, e il dinoshark che dorme (ADR 0065).

Scrive beach/src/art/effects.rs ed effects.bin, con i colori degli sprite, e con --sheet FILE li mostra ingranditi.
Stelline, corona d'acqua, cuffia e zeta vengono da PixelLab, in art/pixellab/effects (ADR 0085).
Si lancia da amiga/: uv run art/effects/effects.py [--sheet FILE]
"""
import math
import re
import subprocess
import sys
from pathlib import Path

from PIL import Image

INK, WHITE, NAVY, SKIN, RED, MAROON, LILAC, SHADE = "1", "3", "4", "5", "7", "8", "d", "e"
DRAWINGS = Path("beach/src/art/drawings.rs").read_text()


def drawing(name):
    body = re.search(r"\b" + name + r"\b[^=]*= \[(.*?)\];", DRAWINGS, re.S)[1]
    return [list(row) for row in re.findall(r'"([^"]*)"', body)]


PIXELLAB = Path("art/pixellab/effects")
# I colori chiesti a PixelLab, e quelli degli sprite: il giallo delle stelline è quello che si tinge.
TONES = {
    (0x32, 0x2C, 0x43): INK, (0xFF, 0xFF, 0xFF): WHITE, (0x34, 0x54, 0x87): NAVY, (0x98, 0xCA, 0xD6): SKIN,
    (0xD8, 0x32, 0x4A): RED, (0x7A, 0x20, 0x48): MAROON, (0xDD, 0xD8, 0xE8): SHADE, (0xFF, 0xD2, 0x3F): "m",
}  # fmt: skip


def picture(name):
    """Il disegno `name` di PixelLab, tagliato intorno, ogni punto nel colore più vicino."""
    image = Image.open(PIXELLAB / f"original-{name}.png").convert("RGBA")
    image = image.crop(image.getbbox())

    def tone(point):
        if point[3] < 128:
            return "."
        return TONES[min(TONES, key=lambda known: sum((a - b) ** 2 for a, b in zip(known, point)))]

    return [[tone(image.getpixel((x, y))) for x in range(image.width)] for y in range(image.height)]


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


def around(centre, radius, count, start=90):
    """`count` punti in cerchio, il primo verso l'alto."""
    x, y = centre
    turns = [math.radians(start + 360 * index / count) for index in range(count)]
    return [(round(x + radius * math.cos(turn)), round(y - radius * math.sin(turn))) for turn in turns]


# --- le stelline di quando mangia: `m` prende il colore del cibo -------------------------------
STARS = [
    picture("stella-0"),
    # La stellina 15, con il cuore bianco in mezzo.
    ["....11....", "...1mm1...", ".111mm111.", "1mmm33mmm1", "1mm3333mm1", "11mm33mm11", ".1mmmmmm1.", ".1mm11mm1.", ".111..111."],
    ["..m..", "..m..", "mm3mm", "..m..", "..m.."],
    [".m.", "m3m", ".m."],
]


def burst():
    frames = []
    for star, radius, fall in ((1, 9, 0), (0, 14, 0), (1, 16, 1), (2, 18, 2), (3, 19, 4)):
        art = blank(48, 48)
        for x, y in around((24, 22), radius, 6):
            shape = STARS[star]
            stamp(art, x - len(shape[0]) // 2, y - len(shape) // 2 + fall, shape)
        frames.append(art)
    return frames


# --- gli spruzzi: una corona d'acqua che si apre e ricade -------------------------------------
DROPS = [["..1..", ".151.", "15351", "15551", ".111."], [".1.", "151", "151", ".1."], ["5", "5"]]


def crown(frame):
    """Un quadro della corona di PixelLab, senza la riga nera su cui poggia e con le goccioline chiare."""
    rows = picture(f"splash-{frame}")[:-1]
    art = blank(64, 40)
    stamp(art, 32 - len(rows[0]) // 2, 38 - len(rows), rows)
    left = {(x, y) for y in range(40) for x in range(64) if art[y][x] != "."}
    while left:
        # I puntini scuri rimasti soli diventano gocce.
        piece, edge = set(), {left.pop()}
        while edge:
            x, y = edge.pop()
            piece.add((x, y))
            near = {(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)} & left
            left -= near
            edge |= near
        if all(art[y][x] in (INK, NAVY) for x, y in piece):
            for x, y in piece:
                art[y][x] = WHITE if len(piece) > 2 else SKIN
    return art


def splash():
    frames = [crown(frame) for frame in range(5)] + [blank(64, 40)]
    # Alla base, al posto della riga nera, la schiuma: si allarga, e alla fine resta solo lei.
    for art, half in zip(frames, (19, 21, 23, 25, 26, 27)):
        for x in range(-half, half + 1):
            dot(art, 32 + x, 39, WHITE)
            if abs(x) < half - 2:
                dot(art, 32 + x, 38, WHITE)
    for x in range(-22, 23):
        if math.cos(x * math.pi / 9) < 0.1:
            dot(frames[-1], 32 + x, 37, WHITE)
    for x, up in ((-25, 6), (25, 6), (-13, 9), (13, 9)):
        stamp(frames[-1], 32 + x, 39 - up, DROPS[2])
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
                # Il contorno scuro degli altri disegni, poi il vetro: azzurro in luce, lilla in ombra.
                if out(-0.5) > 1:
                    art[y][x] = INK
                elif out(-1.5) > 1:
                    art[y][x] = SKIN if turn < 215 else LILAC
                elif out(-2.5) > 1 and 20 < turn < 200:
                    art[y][x] = WHITE
        # Il riflesso: un arco spesso in alto a sinistra.
        for turn in range(118, 156):
            for deep in (5, 6):
                a = math.radians(turn)
                dot(art, round(23.5 + (wide - deep) * math.cos(a)), round(23.5 - (tall - deep) * math.sin(a)), WHITE)
        # E uno piccolo in basso a destra, dal lato opposto.
        for turn in range(308, 328):
            a = math.radians(turn)
            dot(art, round(23.5 + (wide - 4) * math.cos(a)), round(23.5 - (tall - 4) * math.sin(a)), SHADE)
        frames.append(art)
    # Scoppia: gocce tutto intorno, grandi e piccole.
    pop = blank(48, 48)
    for index, (x, y) in enumerate(around((23.5, 23.5), 20, 8, 67)):
        shape = DROPS[1 - index % 2]
        stamp(pop, x - len(shape[0]) // 2, y - len(shape) // 2, shape)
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


CAP = picture("cuffia-46")
ZEDS = [picture("stella-46"), picture("stella-37")]


def nightcap():
    art = blank(48, 16)
    stamp(art, 0, 0, CAP)
    return [art]


def dream():
    frames = []
    for big, small in ((None, (12, 18)), ((13, 12), None), ((18, 5), (9, 18)), ((23, 0), (13, 14))):
        art = blank(48, 28)
        if big:
            stamp(art, *big, ZEDS[0])
        if small:
            stamp(art, *small, ZEDS[1])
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

    page = Image.new("RGB", (6 * 66, 6 * 52), (112, 190, 214))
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
