"""La schermata iniziale dell'Amiga (ADR 0063): dai disegni di PixelLab ai 256 colori e ai posti vivi.

    python3 title.py             scrive beach/src/art/title.bin e title.rs, e picture.png
    python3 title.py --frame 60  picture.png com'è, più o meno, al quadro 60

Il fondale è quello di PixelLab, punto per punto. Le lettere nascono dallo stesso scheletro di quelle
per computer (`tools/title/letters.py`), con un tratto più sottile, disegnate direttamente a punti
netti: contorno, spessore, un filo di luce e uno d'ombra. Il loro interno è un colore solo per lettera,
che il copper cambia a ogni riga.
"""

import re
import sys
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
W, H = 320, 256
OUTLINE = np.array([42, 10, 78.0])

# I posti della tavolozza: 0–31 vivi, cambiati dal copper riga per riga.
SKY = 0
LETTERS = 1  # nove lettere; in basso, le cinque di START
SEA = 10  # tre toni
RAINBOW = 32  # sei fasce di cinque righe
SPRITES = 64
MEADOW, MEADOW_STEPS = 80, 16
GLINTS, GLINT_STEPS = 96, 16
STILL, STILL_COLOURS = 112, 141
ALARM = 253  # la croce del suono spento
INK, PAPER = 254, 255  # le scritte per i grandi: contorno e lettere

# Ogni lettera: chiaro in alto, pieno in mezzo, scuro in basso.
RAMPS = {
    "red": ("ff8a7a", "f23a48", "a8123f"),
    "orange": ("ffc04a", "ff8420", "c83c10"),
    "yellow": ("fff48a", "ffd92e", "f09a10"),
    "green": ("c4f56a", "58cc3e", "128a4c"),
    "blue": ("7ceaf0", "22a8d8", "1a5cae"),
    "purple": ("d9a0ff", "9a4ee0", "5722a8"),
    "gold": ("fff27a", "ffc814", "f0700a"),
}
LETTER_HUES = ["red", "orange", "yellow", "green", "blue", "purple", "red", "orange", "yellow"]
BANDS = ["ff4f5e", "ff9632", "ffe53c", "7ddc4e", "36aee6", "8350d8"]
BAND_ROWS = 5


def rgb(text):
    return np.array([int(text[i : i + 2], 16) for i in (0, 2, 4)], float)


def ramp(colours, at):
    """Il colore al punto `at`, da 0 a 1, lungo `colours`."""
    stops = np.array([rgb(c) for c in colours])
    x = np.clip(np.asarray(at, float), 0, 1) * (len(stops) - 1)
    low = np.minimum(x.astype(int), len(stops) - 2)
    part = (x - low)[..., None]
    return stops[low] * (1 - part) + stops[low + 1] * part


def components(mask):
    seen, parts = np.zeros(mask.shape, bool), []
    for start in zip(*np.where(mask)):
        if seen[start]:
            continue
        seen[start], todo, part = True, deque([start]), []
        while todo:
            y, x = todo.popleft()
            part.append((y, x))
            for v, u in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                inside = 0 <= v < mask.shape[0] and 0 <= u < mask.shape[1]
                if inside and mask[v, u] and not seen[v, u]:
                    seen[v, u] = True
                    todo.append((v, u))
        out = np.zeros(mask.shape, bool)
        out[tuple(np.array(part).T)] = True
        parts.append(out)
    return parts


def clusters(colours, count, rounds=30):
    """I `count` colori che rendono meglio `colours`: k-medie con partenza ai più lontani."""
    weight = np.array([0.55, 0.77, 0.34])
    unique, many = np.unique(colours.round().astype(int), axis=0, return_counts=True)
    unique, many = unique.astype(float), many.astype(float)
    space = unique * weight
    centres = [space[many.argmax()]]
    near = ((space - centres[0]) ** 2).sum(1)
    while len(centres) < min(count, len(unique)):
        centres.append(space[(near * many**0.35).argmax()])
        near = np.minimum(near, ((space - centres[-1]) ** 2).sum(1))
    centres = np.array(centres)
    for _ in range(rounds):
        nearest = np.concatenate([((c[:, None] - centres[None]) ** 2).sum(2).argmin(1) for c in np.array_split(space, 40)])
        for i in range(len(centres)):
            chosen = nearest == i
            if chosen.any():
                centres[i] = np.average(space[chosen], axis=0, weights=many[chosen] ** 0.8)
    return (centres / weight).clip(0, 255).round()


def nearest(colours, palette):
    weight = np.array([0.55, 0.77, 0.34])
    return np.concatenate([(((c[:, None] - palette[None]) * weight) ** 2).sum(2).argmin(1) for c in np.array_split(colours, 200)])


# --- il fondale -------------------------------------------------------------------------------

backdrop = np.array(Image.open(HERE / "backdrop.png").convert("RGB")).astype(int)
code = (backdrop << np.array([16, 8, 0])).sum(2)


def flood(allowed, seeds):
    mask, todo = np.zeros(allowed.shape, bool), deque(s for s in seeds if allowed[s])
    for s in todo:
        mask[s] = True
    while todo:
        y, x = todo.popleft()
        for v, u in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= v < allowed.shape[0] and 0 <= u < allowed.shape[1] and allowed[v, u] and not mask[v, u]:
                mask[v, u] = True
                todo.append((v, u))
    return mask


sky_tones = set(code[0:128, 150:172].ravel())
allowed = np.isin(code, list(sky_tones))
allowed[134:] = False
sky = flood(allowed, [(0, x) for x in range(W)])
rows = np.array([backdrop[y, 145:176][sky[y, 145:176]].mean(0) if sky[y, 145:176].any() else [np.nan] * 3 for y in range(134)])
for c in range(3):
    hole = np.isnan(rows[:, c])
    rows[hole, c] = np.interp(np.where(hole)[0], np.where(~hole)[0], rows[~hole, c])
kernel = np.exp(-np.arange(-21, 22) ** 2 / 98.0)
kernel /= kernel.sum()
sky_rows = np.zeros((H, 3))
sky_rows[:134] = np.stack([np.convolve(np.pad(rows[:, c], 21, mode="edge"), kernel, "valid") for c in range(3)], 1)
sky_rows[134:] = sky_rows[133]

# La barca diventa uno sprite: al suo posto cielo, colline e mare come accanto.
BOAT = (255, 131, 273, 149)
x0, y0, x1, y1 = BOAT
for y in range(y0, y1):
    backdrop[y, x0:x1] = backdrop[y, x0 - 18 : x0]
code = (backdrop << np.array([16, 8, 0])).sum(2)

is_code = lambda *codes: np.isin(code, [int(c, 16) for c in codes])
yy, xx = np.mgrid[:H, :W]
sea_zone = (yy >= 139) & (yy < 216)
deep = sea_zone & is_code("0782b3", "0298c1")
mid = sea_zone & is_code("05c0d6", "0cbcc9", "08a9c2", "0ba0bf")
bright = sea_zone & is_code("63ebef", "41c8c7")
foam = sea_zone & is_code("f2fefd") & (yy < 214)
meadow = is_code("8fd043") & (yy >= 178)

true = np.where(sky[..., None], sky_rows[:, None], backdrop.astype(float))
index = np.full((H, W), -1)

# --- l'arcobaleno: sei fasce nette, sempre nello stesso ordine -----------------------------------

CENTRE, OUTER = (159.5, 178.5), 173.0
radius = np.hypot(xx - CENTRE[0], yy - CENTRE[1])
bow_row = np.floor(OUTER - radius).astype(int)
index[sky] = SKY
bow = sky & (bow_row >= 0) & (bow_row < len(BANDS) * BAND_ROWS) & (yy < 110)
index[bow] = RAINBOW + bow_row[bow]


def band_colour(row):
    """Ogni fascia è di un colore solo, con la prima riga più chiara."""
    colour = rgb(BANDS[row // BAND_ROWS])
    return colour + (255 - colour) * (0.38 if row % BAND_ROWS == 0 else 0)


# --- mare e prato --------------------------------------------------------------------------------

free = ~sky
index[free & deep], index[free & mid], index[free & bright] = SEA, SEA + 1, SEA + 2
noise = np.random.default_rng(7)
# Ogni tratto di schiuma lampeggia tutto insieme, e i tratti vicini uno dopo l'altro.
for y in range(H):
    x = 0
    while x < W:
        if foam[y, x]:
            stop = x
            while stop < W and foam[y, stop]:
                stop += 1
            for start_x in range(x, stop, 6):
                step = (start_x // 7 + y * 5 + int(noise.integers(0, 4))) % GLINT_STEPS
                index[y, start_x : min(start_x + 6, stop)] = GLINTS + step
            x = stop
        x += 1
# Sul prato si accendono solo dei fili d'erba, quando passa il vento: a riposo hanno il suo colore.
for y in range(180, 214, 3):
    for x in range(int(noise.integers(0, 9)), W - 3, 9):
        x, y0 = x + int(noise.integers(0, 5)), y + int(noise.integers(0, 3))
        step = (x + y0) // 6 % MEADOW_STEPS
        for dy, dx in ((0, 0), (1, 0), (1, 2), (2, 1)):
            if x + dx < W and meadow[y0 + dy, x + dx]:
                index[y0 + dy, x + dx] = MEADOW + step

# --- le lettere ----------------------------------------------------------------------------------

# Lo scheletro, alto 76, quanto è largo e il suo riflesso: gli stessi di `tools/title/letters.py`.
SHAPES = {
    "D": ("M0 0V76H15C60 76 60 0 15 0Z", 49, "M-6 9V2Q-5 -5 2 -6"),
    "I": ("M0 0V76", 0, "M-6 12V2Q-5 -5 1 -6"),
    "N": ("M0 76V0L43 76V0", 43, "M-6 12V2Q-5 -5 1 -6"),
    "O": ("M27 0C63 0 63 76 27 76C-9 76 -9 0 27 0Z", 54, "M1 20Q5 1 20 -5"),
    "S": ("M45 14C38 -6 3 -5 3 19C3 40 47 35 47 57C47 82 7 83 0 63", 48, "M-2 20Q-1 3 14 -4"),
    "H": ("M0 0V76M43 0V76M0 38H43", 43, "M-6 12V2Q-5 -5 1 -6"),
    "A": ("M0 76L28 0L56 76M10 55H46", 56, "M14 20L21 0Q24 -6 29 -6"),
    "R": ("M0 76V0H20C54 0 54 41 20 41H0M22 41L46 76", 46, "M-6 12V2Q-5 -5 2 -6H14"),
    "K": ("M0 0V76M43 0L3 43M15 32L45 76", 45, "M-6 12V2Q-5 -5 1 -6"),
    "T": ("M0 0H50M25 0V76", 50, "M-5 2Q-3 -6 4 -6H16"),
}


def segments(path):
    """I segmenti di un percorso SVG con comandi maiuscoli."""
    lines, here, first = [], None, None
    for command, numbers in re.findall(r"([MVHLCQZ])([^MVHLCQZ]*)", path):
        n = [float(v) for v in re.findall(r"-?[\d.]+", numbers)]
        if command == "M":
            here = first = np.array(n)
            continue
        if command == "Z":
            ends = [first]
        elif command == "V":
            ends = [np.array([here[0], n[0]])]
        elif command == "H":
            ends = [np.array([n[0], here[1]])]
        elif command == "L":
            ends = [np.array(n)]
        else:
            points = [here, *np.array(n).reshape(-1, 2)]
            ends = []
            for t in np.linspace(0, 1, 17)[1:]:
                level = points
                while len(level) > 1:
                    level = [a * (1 - t) + b * t for a, b in zip(level, level[1:])]
                ends.append(level[0])
        for end in ends:
            lines.append((here, end))
            here = end
    return lines


def away(lines):
    """Quanto è lontano ogni punto dello schermo dal più vicino dei segmenti."""
    best = np.full((H, W), 1e9)
    for (ax, ay), (bx, by) in lines:
        dx, dy = bx - ax, by - ay
        along = np.clip(((xx - ax) * dx + (yy - ay) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
        best = np.minimum(best, np.hypot(xx - ax - along * dx, yy - ay - along * dy))
    return best


def write(text, hues, middle, top, scale, pen, gap, bend, edge, deep_side):
    """Scrive `text` centrato su `middle`; `pen` è mezzo tratto. Restituisce le righe di ogni lettera."""
    sx, sy = scale
    x = middle - (sum(SHAPES[c][1] for c in text) * sx + gap * (len(text) - 1)) / 2
    reach = middle - x
    placed = []
    for char in text:
        path, wide, shine = SHAPES[char]
        centre = x + wide * sx / 2
        side = (centre - middle) / reach
        turn, drop = side * bend[0], side * side * bend[1]

        def place(point, small=1.0):
            # I riflessi escono dallo scheletro: lì contano in proporzione al tratto.
            u, v = (value * (size if value > 0 else small) for value, size in zip(point, (sx, sy)))
            u, v = u - wide * sx / 2, v - 38 * sy
            return centre + u * np.cos(turn) - v * np.sin(turn), top + drop + 38 * sy + u * np.sin(turn) + v * np.cos(turn)

        body = away([(place(a), place(b)) for a, b in segments(path)])
        glare = away([(place(a, pen / 13.5), place(b, pen / 13.5)) for a, b in segments(shine)])
        placed.append((body, glare))
        x += wide * sx + gap
    # Prima tutti i contorni e gli spessori, poi i corpi: nessuna lettera copre la vicina.
    down = lambda mask, by: np.vstack([np.zeros((by, W), bool), mask[: H - by]])
    for body, _ in placed:
        for by in range(deep_side + 1):
            ink = down(body <= pen + edge, by)
            true[ink], index[ink] = OUTLINE, -1
    for (body, _), hue in zip(placed, hues):
        for by in range(1, deep_side + 1):
            side = down(body <= pen, by)
            true[side] = rgb(RAMPS[hue][2]) * 0.62
    lines = []
    for number, ((body, glare), hue) in enumerate(zip(placed, hues)):
        inside = body <= pen
        gy, gx = np.gradient(body)
        rim, up = inside & (body > pen - 1.1), -0.9 * gy - 0.45 * gx
        light, dark = rgb(RAMPS[hue][0]), rgb(RAMPS[hue][2])
        index[inside] = LETTERS + number
        for part, colour in ((rim & (up > 0.35), light + (255 - light) * 0.45), (rim & (up < -0.35), dark), (inside & (glare <= 0.8), 255)):
            true[part], index[part] = colour, -1
        ys = np.where(inside)[0]
        lines.append((ys.min(), ys.max()))
    print("riflessi", [tuple(int(v) for v in np.argwhere((g <= 0.8) & (b <= pen))[0][::-1]) for b, g in placed])
    return lines


spans = write("DINOSHARK", LETTER_HUES, 159.5, 35, (0.42, 0.56), 4.5, 14.2, (0.15, 8), 2.0, 2)
start_spans = write("START", ["gold"] * 5, 159.5, 208, (0.30, 0.30), 3.1, 11.2, (0.0, 0), 2.0, 2)

still = index < 0
palette = np.zeros((256, 3))
chosen = clusters(true[still], STILL_COLOURS)
palette[STILL : STILL + len(chosen)] = chosen
index[still] = STILL + nearest(true[still], chosen)
error = np.sqrt(((palette[index[still]] - true[still]) ** 2).sum(1))
print(f"posti fermi: {still.sum()} punti, errore medio {error.mean():.1f}, 95% {np.percentile(error, 95):.1f}")
print("lettere", spans)
print("START", start_spans)

palette[INK], palette[PAPER] = (38, 14, 60), (255, 246, 222)
palette[ALARM] = (255, 70, 84)

# --- le scritte della difficoltà, in basso --------------------------------------------------------

LABEL = (104, 242, 112, 13)  # sinistra e larghezza a passi di 8 punti
# In inglese, come START: il gioco è per tutto il mondo.
LABELS = ["EASY", "NORMAL", "HARD"]
GLYPHS = {
    "A": ".###. ##.## ##.## ##### ##.## ##.## ##.##",
    "D": "####. ##.## ##.## ##.## ##.## ##.## ####.",
    "E": "##### ##... ##... ####. ##... ##... #####",
    "H": "##.## ##.## ##.## ##### ##.## ##.## ##.##",
    "L": "##... ##... ##... ##... ##... ##... #####",
    "M": "##...## ###.### ####### ##.#.## ##...## ##...## ##...##",
    "N": "##..## ###.## ###### ##.### ##..## ##..## ##..##",
    "O": ".###. ##.## ##.## ##.## ##.## ##.## .###.",
    "R": "####. ##.## ##.## ####. ####. ##.## ##.##",
    "S": ".#### ##... ##... .###. ...## ...## ####.",
    "Y": "##.## ##.## ##.## .###. ..#.. ..#.. ..#..",
}


def label(text):
    """La zona delle scritte con `text` tra due frecce, in posti della tavolozza."""
    left, top, wide, high = LABEL
    zone = index[top : top + high, left : left + wide].copy()
    glyphs = [GLYPHS[c].split() for c in text]
    long = sum(len(g[0]) + 1 for g in glyphs) - 1
    ink = np.zeros((high, wide), bool)
    x = (wide - long) // 2
    for side in (-1, 1):
        tip = wide // 2 + side * 48
        for d in range(4):
            ink[6 - d : 7 + d, tip - side * d] = True
    for glyph in glyphs:
        for y, row in enumerate(glyph):
            for dx, c in enumerate(row):
                ink[3 + y, x + dx] |= c == "#"
        x += len(glyph[0]) + 1
    around = np.zeros_like(ink)
    for dy in (-1, 0, 1, 2):
        for dx in (-1, 0, 1):
            around |= np.roll(ink, (dy, dx), (0, 1))
    zone[around], zone[ink] = INK, PAPER
    return zone


# L'icona del suono con accanto il suo tasto: si capisce che cosa premere senza leggere istruzioni.
ICON = (280, 5, 32, 15)
KEY = """
.##########.
############
##oo###oo###
##ooo#ooo###
##ooooooo###
##oo#o#oo###
##oo###oo###
##oo###oo###
##oo###oo###
############
.##########.
""".split()
SPEAKER = """
......#........
.....##...#....
....###....#...
#######..#..#..
#######...#.#..
#######...#.#..
#######...#.#..
#######..#..#..
....###....#...
.....##...#....
......#........
""".split()
SILENT = """
......#........
.....##........
....###........
#######.xx...xx
#######..xx.xx.
#######...xxx..
#######..xx.xx.
#######.xx...xx
....###........
.....##........
......#........
""".split()


def icon(rows):
    """Il tasto M e l'altoparlante, sul cielo."""
    left, top, wide, high = ICON
    zone = index[top : top + high, left : left + wide].copy()
    drawn = np.full((high, wide), ".")
    for x, picture in ((1, KEY), (16, rows)):
        for y, row in enumerate(picture):
            drawn[y + 1, x : x + len(row)] = list(row)
    ink = drawn != "."
    around = np.zeros_like(ink)
    for dy in (-1, 0, 1, 2):
        for dx in (-1, 0, 1):
            around |= np.roll(ink, (dy, dx), (0, 1))
    zone[around] = INK
    zone[drawn == "#"], zone[drawn == "x"] = PAPER, ALARM
    return zone


icons = [icon(SPEAKER), icon(SILENT)]
index[ICON[1] : ICON[1] + ICON[3], ICON[0] : ICON[0] + ICON[2]] = icons[0]
labels = [label(text) for text in LABELS]
index[LABEL[1] : LABEL[1] + LABEL[3], LABEL[0] : LABEL[0] + LABEL[2]] = labels[0]

# --- la barca, con i colori degli sprite -------------------------------------------------------------

# Ridisegnata a mano sopra a quella del fondale, che era confusa con il mare.
boat_rows = """
........177......
........17.......
.......313.......
......3313e......
......3313ee.....
.....33313ee.....
....333313eee....
....333313eeee...
...3333313eeee...
..33333313eeeee..
........1........
.ccccccccccccccc.
..bccccccccccccb.
...bbbbbbbbbbbb..
""".split()


def planar(zone):
    return b"".join(np.packbits((zone >> plane & 1).astype(np.uint8), axis=1).tobytes() for plane in range(8))


def export():
    art = HERE.parents[2] / "beach/src/art"
    (art / "title.bin").write_bytes(b"".join(planar(zone) for zone in (index, *labels, *icons)))
    hexa = lambda c: "0x{:02X}_{:02X}{:02X}".format(*(int(round(v)) for v in c))
    row = lambda colours: ", ".join(hexa(c) for c in colours)
    ramps = ", ".join(f"[{row([rgb(c) for c in RAMPS[hue]])}]" for hue in LETTER_HUES)
    whole = lambda pairs: ", ".join(f"({int(top)}, {int(bottom) + 1})" for top, bottom in pairs)
    swell = [int(y / (1.6 + (y - 139) / 77 * 4.5) * 256 / 2 / np.pi) % 256 for y in range(139, 216)]
    ship = ", ".join(f'"{line}"' for line in boat_rows)
    text = f"""//! La schermata iniziale, scritta da `art/pixellab/title/title.py`: non si cambia a mano.

/// Le righe con il cielo, dall'alto, e i loro colori.
pub const SKY: [u32; {SKY_LINES}] = [{row(sky_rows[:SKY_LINES])}];
/// I colori fermi, dal posto {STILL} in poi.
pub const STILL: [u32; {256 - STILL}] = [{row(palette[STILL:])}];
/// Chiaro, pieno e scuro di ogni lettera del titolo, e di START.
pub const LETTER_RAMPS: [[u32; 3]; 9] = [{ramps}];
pub const START_RAMP: [u32; 3] = [{row([rgb(c) for c in RAMPS["gold"]])}];
/// La prima riga di ogni lettera e quella dopo l'ultima.
pub const LETTER_LINES: [(usize, usize); 9] = [{whole(spans)}];
pub const START_LINES: (usize, usize) = ({int(min(t for t, _ in start_spans))}, {int(max(b for _, b in start_spans)) + 1});
/// I colori dell'arcobaleno, una riga dopo l'altra dall'esterno.
pub const RAINBOW: [u32; {len(BANDS) * BAND_ROWS}] = [{row([band_colour(r) for r in range(len(BANDS) * BAND_ROWS)])}];
/// A che punto dell'onda, su 256, è ogni riga del mare.
pub const SWELL: [u8; {len(swell)}] = [{", ".join(map(str, swell))}];
/// La barca all'orizzonte.
pub const BOAT: [&str; {len(boat_rows)}] = [{ship}];
"""
    (art / "title.rs").write_text(text)


SKY_LINES = 134

# --- l'anteprima: più o meno i conti del copper --------------------------------------------------

SEA_TONES = ["028cbc", "05c0d6", "63ebef"]


def shine(d):
    return max(0.0, 1 - abs(d) / 11)


def live(frame):
    """La tavolozza di ogni riga al quadro `frame`."""
    table = np.repeat(palette[None], H, 0)
    table[:, SKY] = sky_rows
    crest = 36 - frame // 2 % 110
    for row in range(len(BANDS) * BAND_ROWS):
        colour = band_colour(row)
        table[:, RAINBOW + row] = colour + (255 - colour) * max(0, 7 - abs(row - crest)) / 7 * 0.6
    for i, (hue, (top, bottom)) in enumerate(zip(LETTER_HUES, spans)):
        for y in range(max(int(top), 0), int(bottom) + 1):
            c = ramp(RAMPS[hue], (y - top) / (bottom - top))
            s = shine((y * 1.0 + i * 17 - frame * 2.4) % 330 - 165)
            table[y, LETTERS + i] = c + (255 - c) * s * 0.8
    for i, (top, bottom) in enumerate(start_spans):
        for y in range(int(top), int(bottom) + 1):
            c = ramp(RAMPS["gold"], (y - top) / (bottom - top))
            s = shine((y * 1.0 + i * 10 - frame * 1.6) % 110 - 55)
            pulse = 0.5 + 0.5 * np.sin(frame / 50 * np.pi * 2 / 1.4)
            c = c + (255 - c) * (s * 0.8 + 0.18 * pulse)
            table[y, LETTERS + i] = np.minimum(c, 255)
    for y in range(139, 216):
        far = (y - 139) / 77
        swell = np.sin(y / (1.6 + far * 4.5) - frame / 14) * 0.5 + 0.5
        for i, tone in enumerate(SEA_TONES):
            c = rgb(tone)
            lighter = c + (rgb("b8fbff") - c) * 0.14 * swell
            table[y, SEA + i] = lighter * (0.92 + 0.10 * far)
    phase = (np.arange(GLINT_STEPS) / GLINT_STEPS - frame / 70) % 1
    glow = np.clip(np.cos(phase * 2 * np.pi) * 0.5 + 0.5, 0, 1) ** 2
    table[:, GLINTS : GLINTS + GLINT_STEPS] = rgb("a8f6f8") + (np.array([255, 255, 255.0]) - rgb("a8f6f8")) * glow[:, None]
    phase = (np.arange(MEADOW_STEPS) / MEADOW_STEPS - frame / 110) % 1
    gust = (np.cos(phase * 2 * np.pi) * 0.5 + 0.5) ** 3
    table[:, MEADOW : MEADOW + MEADOW_STEPS] = rgb("8fd043") + (rgb("c8f272") - rgb("8fd043")) * gust[:, None]
    return table.clip(0, 255).round().astype(np.uint8)


def view(frame):
    return live(frame)[yy, index]


if __name__ == "__main__":
    first = view(int(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[1] == "--frame" else 0)
    Image.fromarray(first).save(HERE / "picture.png")
    export()
    print("colori insieme sullo schermo:", len(np.unique(first.reshape(-1, 3), axis=0)))
