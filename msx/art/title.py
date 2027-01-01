# /// script
# requires-python = ">=3.14"
# dependencies = ["numpy", "pillow"]
# ///
"""La schermata iniziale per il V9968 (ADR 0076), dalla stessa dell'Amiga (ADR 0063).

    uv run title.py     scrive title.bin, title.pal e picture.png accanto a sé

Lo schermo è di 256 × 212 punti: il fondale è quello dell'Amiga ritagliato, punto per punto, e le lettere le
ridisegna lo stesso script, con lo stesso scheletro e più piccole.

`title.bin` è una pagina della VRAM: sotto le 212 righe ci sono i pezzi che cambiano, le tre difficoltà e
l'icona del suono. `title.pal` è la tavolozza, tre byte a colore da 0 a 31, e poi 16 blocchi da 256 byte: a ogni
passo dell'animazione il gioco ne manda uno ai posti da `LIVE` in su, e luccicano il mare, l'erba e START.
"""

import contextlib
import importlib.util
import io
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
AMIGA = HERE / "../../amiga/art/pixellab/title/title.py"
WIDE, HIGH = 256, 212
LEFT, TOP = 32, 20  # dove comincia il ritaglio
STEPS = 16
LIVE = 1  # i posti vivi: i riflessi del mare, i fili d'erba, le righe di START
GLINTS, MEADOW, START = LIVE, LIVE + 16, LIVE + 32
STILL = 64  # i posti fermi, fino ai gruppi degli sprite
LAST = 223
# L'ordine dei punti che si mescolano tra due toni del cielo, come in artgen/src/shade.rs.
ORDER = (np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) + 0.5) / 16


def amiga():
    """Lo script dell'Amiga intero, e il fondale di prima che ci metta le lettere."""
    spec = importlib.util.spec_from_file_location("amiga_title", AMIGA)
    whole = importlib.util.module_from_spec(spec)
    source = AMIGA.read_text()
    bare = {"__file__": str(AMIGA), "__name__": "amiga_backdrop"}
    with contextlib.redirect_stdout(io.StringIO()):
        spec.loader.exec_module(whole)
        exec(compile(source[: source.index("\ntitle = write(")], str(AMIGA), "exec"), bare)
    return whole, bare["index"], bare["true"]


a, index, true = amiga()
table = a.live(0).astype(float)
colours = np.where((index < 0)[..., None], true, table[a.yy, np.maximum(index, 0)])
places = np.zeros((a.H, a.W), int)
heaven = index == a.SKY
for first, live in ((a.GLINTS, GLINTS), (a.MEADOW, MEADOW)):
    mine = (index >= first) & (index < first + STEPS)
    places[mine] = index[mine] - first + live

with contextlib.redirect_stdout(io.StringIO()):
    title = a.write("DINOSHARK", a.LETTER_HUES, 159.5, 34, 0.33, 39, (0.12, 46), 0)
    start = a.write("START", ["gold"] * 5, 159.5, 186, 0.27, 34, (0, 0), 0)
start_top, start_bottom = start[3][0]
for sheet, hues in ((title, a.LETTER_HUES), (start, ["gold"] * 5)):
    fixed, owner, _, lines = sheet
    edge = ~np.isnan(fixed[..., 0])
    colours[edge], places[edge] = fixed[edge], 0
    heaven &= ~edge & (owner < 0)
    for letter, (hue, (top, bottom)) in enumerate(zip(hues, lines)):
        for y in range(int(top), int(bottom) + 1):
            row = owner[y] == letter
            colours[y, row] = a.shade(hue, (y - top) / (bottom - top))
            places[y, row] = START + y - start_top if sheet is start else 0
assert START + start_bottom - start_top < STILL


def sign(rows, high, wide, spots):
    """Un cartellino su fondo scuro: le scritte per i grandi e il suono."""
    zone = np.tile(np.array(a.palette[a.INK]), (high, wide, 1))
    for character, colour in spots.items():
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c == character:
                    zone[y, x] = colour
    return zone


PAPER, ALARM = a.palette[a.PAPER], a.palette[a.ALARM]


def label(text):
    """La difficoltà tra due frecce, 96 × 12."""
    glyphs = [a.GLYPHS[c].split() for c in text]
    rows = [list("." * 96) for _ in range(12)]
    x = (96 - sum(len(g[0]) + 1 for g in glyphs) + 1) // 2
    for glyph in glyphs:
        for y, row in enumerate(glyph):
            rows[y + 2][x : x + len(row)] = row
        x += len(glyph[0]) + 1
    for d in range(4):
        for y in range(5 - d, 6 + d):
            rows[y][4 + d] = rows[y][91 - d] = "#"
    return sign(rows, 12, 96, {"#": PAPER})


def sound(rows):
    """Il tasto M e l'altoparlante, 32 × 14."""
    lines = []
    for y in range(14):
        key = a.KEY_M[y - 1] if 1 <= y <= len(a.KEY_M) else "." * 12
        what = rows[y - 1] if 1 <= y <= len(rows) else "." * 15
        lines.append("." + key.replace("o", ".") + ".." + what)
    return sign(lines, 14, 32, {"#": PAPER, "x": ALARM})


page = np.zeros((256, WIDE, 3))
spots = np.zeros((256, WIDE), int)
page[:HIGH] = colours[TOP : TOP + HIGH, LEFT : LEFT + WIDE]
spots[:HIGH] = places[TOP : TOP + HIGH, LEFT : LEFT + WIDE]
labels = [label(text) for text in a.LABELS]
sounds = [sound(a.SPEAKER), sound(a.SILENT)]
for i, zone in enumerate(labels):
    page[212 + 12 * i : 224 + 12 * i, :96] = zone
for i, zone in enumerate(sounds):
    page[212 + 14 * i : 226 + 14 * i, 96:128] = zone
for (x, y), zone in (((80, 198), labels[0]), ((220, 4), sounds[0])):
    page[y : y + zone.shape[0], x : x + zone.shape[1]], spots[y : y + zone.shape[0], x : x + zone.shape[1]] = zone, 0

# I colori a 5 bit per canale, ridotti a quelli che stanno nei posti fermi.
# Il cielo sull'Amiga cambia colore a ogni riga; qui i toni sono pochi, e i punti si mescolano.
five = np.round(page / 255 * 31)
soft = np.zeros((256, WIDE), bool)
soft[:HIGH] = heaven[TOP : TOP + HIGH, LEFT : LEFT + WIDE]
for (x, y), zone in (((80, 198), labels[0]), ((220, 4), sounds[0])):
    soft[y : y + zone.shape[0], x : x + zone.shape[1]] = False
mixed = np.floor(page / 255 * 31 + np.tile(ORDER, (64, WIDE // 4))[..., None])
five[soft] = mixed[soft]
five *= 255 / 31
still = spots == 0
still[212:, 128:] = False
chosen = a.clusters(five[still], LAST - STILL + 1)
spots[still] = STILL + a.nearest(five[still], chosen)
palette = np.zeros((256, 3))
palette[STILL : STILL + len(chosen)] = chosen


def living(step):
    """I 63 posti vivi al passo `step`: ogni giro torna al punto di partenza."""
    out = np.zeros((STILL - LIVE, 3))
    wave = lambda count, sharp: (np.cos((np.arange(count) - step) / count * 2 * np.pi) * 0.5 + 0.5) ** sharp
    out[GLINTS - LIVE :][:16] = a.rgb("a8f6f8") + (255 - a.rgb("a8f6f8")) * wave(16, 2)[:, None]
    out[MEADOW - LIVE :][:16] = a.rgb("8fd043") + (a.rgb("c8f272") - a.rgb("8fd043")) * wave(16, 3)[:, None]
    rows = int(start_bottom - start_top) + 1
    pulse = 0.5 - 0.5 * np.cos(step / STEPS * 2 * np.pi)
    gold = np.array([a.shade("gold", y / (rows - 1)) for y in range(rows)])
    out[START - LIVE :][:rows] = gold + (255 - gold) * 0.45 * pulse
    return out


to_bytes = lambda c: np.round(np.clip(c, 0, 255) / 255 * 31).astype(np.uint8).tobytes()
palette[LIVE:STILL] = living(0)
(HERE / "title.bin").write_bytes(spots.astype(np.uint8).tobytes())
(HERE / "title.pal").write_bytes(to_bytes(palette) + b"".join(to_bytes(living(s)).ljust(256, b"\0") for s in range(STEPS)))
Image.fromarray((np.round(palette / 255 * 31) * 255 / 31).astype(np.uint8)[spots]).save(HERE / "picture.png")
error = np.sqrt(((palette[spots[still]] - page[still]) ** 2).sum(1))
print(f"{len(np.unique(spots))} colori, errore medio {error.mean():.1f}, righe di START {start_bottom - start_top + 1}")
