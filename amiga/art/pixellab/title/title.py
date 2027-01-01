"""La schermata iniziale dell'Amiga (ADR 0063): dai disegni di PixelLab ai 256 colori e ai posti vivi.

    python3 title.py             scrive beach/src/art/title.bin e title.rs, e picture.png
    python3 title.py --frame 60  picture.png com'è, più o meno, al quadro 60

Il fondale è quello di PixelLab, punto per punto. Le lettere hanno lo stesso scheletro, le stesse
misure e gli stessi colori di quelle per computer (`tools/title/letters.py`), disegnate direttamente a
punti netti: alone, contorno, spessore e filo di luce. Il loro interno è un colore solo per lettera, che il
copper cambia a ogni riga.

Le lettere ondeggiano: `letters.bin` dice, per ogni lettera e ogni passo di un punto, quali parole dei
bitplane cambiano. Sono differenze (xor): la stessa vale per salire e per scendere.
"""

import re
import subprocess
import sys
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
W, H = 320, 256
SWAY = 2  # di quanti punti sale e scende una lettera
SWAY_FRAMES = 140

# I posti della tavolozza: 0–31 vivi, cambiati dal copper riga per riga.
SKY = 0
LETTERS = 1  # nove lettere; in basso, le cinque di START
SEA = 10  # tre toni
LETTERING = 13  # i colori fermi dei bordi delle lettere: vicini agli interni, così cambiano meno bitplane
RAINBOW = 32  # sei fasce di cinque righe
SPRITES = 64
MEADOW, MEADOW_STEPS = 80, 16
GLINTS, GLINT_STEPS = 96, 16
STILL, STILL_COLOURS = 112, 141
ALARM = 253  # la croce del suono spento
INK, PAPER = 254, 255  # le scritte per i grandi: contorno e lettere

# Per ogni colore, come nelle lettere per computer: chiaro in cima, pieno, pieno sotto la metà, scuro in
# fondo, spessore e filo di luce.
TONES = {
    "red": ("ff6b72", "f23c4c", "cf2648", "b01e46", "7c1240", "ff929a"),
    "orange": ("ffb04a", "f98d2b", "ee6c20", "d9531c", "a83414", "ffc879"),
    "yellow": ("fff27a", "ffe23e", "ffc02c", "f9a223", "d46a16", "fff8b4"),
    "green": ("a5ea62", "74d14a", "46b850", "2f9f52", "187048", "c9f88c"),
    "blue": ("62d3dc", "35b0c8", "267fb4", "2168a4", "174684", "90eef0"),
    "purple": ("b07be8", "9354d2", "7238b4", "5e2c9e", "421a7c", "cfa2fb"),
    "pink": ("ff7f8e", "f94c68", "d92a5a", "b61f52", "801548", "ffacb6"),
    "gold": ("fff06a", "ffd21e", "ff9a14", "ff7e12", "c23c3a", "fff5a8"),
}
STOPS = (0, 0.2, 0.5, 0.56, 0.82, 1)
INKED, HALO = "2a0a4e", "b55fe6"
LETTER_HUES = ["red", "orange", "yellow", "green", "blue", "purple", "pink", "orange", "yellow"]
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


def lettering():
    """I colori fermi delle lettere: inchiostro, alone, riflesso, e di ogni tinta il filo di luce e lo
    spessore."""
    hues = list(TONES)
    return [rgb(INKED), rgb(HALO), rgb("ffffff"), *(rgb(TONES[hue][5]) for hue in hues), *(rgb(TONES[hue][4]) for hue in hues)]


def shade(hue, at):
    """Il colore di una lettera al punto `at`, da 0 in cima a 1 in fondo: due toni netti."""
    light, full, low, dark = (rgb(c) for c in TONES[hue][:4])
    stops = np.array([light, full, full, low, low, dark])
    return np.stack([np.interp(at, STOPS, stops[:, c]) for c in range(3)], -1)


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
# I buchi, che riempie l'inchiostro: qui come fili dello scheletro.
HOLES = {"D": "M8 14V62M18 14V62M26 24V52", "O": "M27 14V62M20 24V52M34 24V52", "A": "M28 26V46M22 46H34", "R": "M8 12H26M8 28H26M8 20H34"}
BODY, INK_EDGE, HALO_EDGE = 27, 15, 22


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


def write(text, hues, middle, top, scale, gap, bend, first):
    """Disegna `text` centrato su `middle`, con le misure per computer moltiplicate per `scale`.

    Restituisce i colori fermi e i posti vivi su un foglio trasparente, a quale lettera appartiene ogni
    punto e le righe di ogni lettera."""
    whole = sum(SHAPES[c][1] for c in text) + gap * (len(text) - 1)
    x = -whole / 2
    pen = BODY / 2 * scale
    placed = []
    for char in text:
        path, wide, shine = SHAPES[char]
        centre = x + wide / 2
        side = centre / (whole / 2)
        turn, drop = side * bend[0], side * side * bend[1]

        def place(point):
            u, v = point[0] - wide / 2, point[1] - 38
            return (
                middle + scale * (centre + u * np.cos(turn) - v * np.sin(turn)),
                top + scale * (drop + 38 + u * np.sin(turn) + v * np.cos(turn)),
            )

        lines = lambda path: away([(place(a), place(b)) for a, b in segments(path)])
        placed.append((lines(path), lines(HOLES[char]) if char in HOLES else np.full((H, W), 1e9), lines(shine)))
        x += wide + gap
    down = lambda mask, by: np.vstack([np.zeros((by, W), bool), mask[: H - by]])
    colour, place_of = np.full((H, W, 3), np.nan), np.full((H, W), -1)
    deep = round(7 * scale)
    # Prima tutti gli aloni, poi tutto l'inchiostro, poi i corpi: il contorno è uno solo.
    ink = np.any([(b <= pen + INK_EDGE / 2 * scale) | (hole <= 4.5 * scale) for b, hole, _ in placed], 0)
    for by in range(1, deep + 1):
        ink |= np.any([down(b <= pen + INK_EDGE / 2 * scale, by) for b, _, _ in placed], 0)
    around = ink.copy()
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        around |= np.roll(ink, (dy, dx), (0, 1))
    colour[around], colour[ink] = rgb(HALO), rgb(INKED)
    lines = []
    for number, ((body, _, glare), hue) in enumerate(zip(placed, hues)):
        inside = body <= pen
        for by in range(1, round(5 * scale) + 1):
            colour[down(inside, by)] = rgb(TONES[hue][4])
    for number, ((body, _, glare), hue) in enumerate(zip(placed, hues)):
        inside = body <= pen
        colour[inside], place_of[inside] = np.nan, first + number
        rim = inside & (body > pen - 1.05)
        for part, tone in ((rim, rgb(TONES[hue][5])), (inside & ~rim & (glare <= 2.4 * scale), 255)):
            colour[part], place_of[part] = tone, -1
        ys = np.where(inside)[0]
        lines.append((ys.min(), ys.max()))
    owner = np.argmin([b for b, _, _ in placed], 0)
    spots = [tuple(int(v) for v in np.argwhere((g <= 2.4 * scale) & (b <= pen - 1.05))[0][::-1]) for b, _, g in placed]
    print(text, "righe", [tuple(map(int, line)) for line in lines], "riflessi", spots)
    return colour, place_of, owner, lines


title = write("DINOSHARK", LETTER_HUES, 159.5, 36, 0.405, 39, (0.12, 46), LETTERS)
start = write("START", ["gold"] * 5, 159.5, 207, 0.29, 34, (0, 0), LETTERS)
# Le righe che una lettera può toccare salendo e scendendo.
spans = [(top - SWAY, bottom + SWAY) for top, bottom in title[3]]
start_spans = start[3]

still = index < 0
palette = np.zeros((256, 3))
chosen = clusters(true[still], STILL_COLOURS)
palette[STILL : STILL + len(chosen)] = chosen
edges = np.array(lettering())
palette[LETTERING : LETTERING + len(edges)] = edges
index[still] = STILL + nearest(true[still], chosen)
error = np.sqrt(((palette[index[still]] - true[still]) ** 2).sum(1))
print(f"posti fermi: {still.sum()} punti, errore medio {error.mean():.1f}, 95% {np.percentile(error, 95):.1f}")


def stamp(picture, sheet, moved=0):
    """`picture` con sopra le lettere di `sheet`, spostate in basso di `moved` punti."""
    colour, places = (np.roll(part, moved, 0) for part in sheet[:2])
    out = picture.copy()
    fixed = ~np.isnan(colour[..., 0])
    out[fixed] = LETTERING + nearest(colour[fixed], edges)
    out[places >= 0] = places[places >= 0]
    return out


index = stamp(index, start)
bare = index
swayed = [stamp(bare, title, moved) for moved in range(-SWAY, SWAY + 1)]
index = swayed[SWAY].copy()


def steps():
    """Per ogni lettera e ogni passo in giù, le parole dei bitplane che cambiano: il posto e la
    differenza. Vanno riga per riga dall'alto, così il disegno resta davanti al pennello.
    Ogni punto segue la lettera più vicina."""
    blob, starts = [], [0]
    for letter in range(len(LETTER_HUES)):
        for before, after in zip(swayed, swayed[1:]):
            change = np.where(title[2] == letter, before ^ after, 0)
            words = np.frombuffer(planar(change), ">u2").reshape(8, H, W // 16)
            for y, plane, x in np.argwhere(words.transpose(1, 0, 2)):
                blob += [(plane * H + y) * (W // 16) + x, words[plane, y, x]]
            starts.append(len(blob) // 2)
    return blob, starts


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
KEY_M = """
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
# Il tasto S e l'ingranaggio delle impostazioni (ADR 0074): non cambiano mai, stanno nell'immagine.
SETTINGS = (246, 5, 32, 15)
KEY_S = """
.##########.
############
####oooo####
###oo##oo###
###oo#######
####oooo####
#######oo###
###oo##oo###
####oooo####
############
.##########.
""".split()
GEAR = """
....###....
.#..###..#.
###########
.#########.
.###...###.
####...####
####...####
.###...###.
.#########.
###########
.#..###..#.
....###....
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


def icon(place, key, rows):
    """Un tasto e che cosa fa, sul cielo."""
    left, top, wide, high = place
    zone = index[top : top + high, left : left + wide].copy()
    drawn = np.full((high, wide), ".")
    for x, picture in ((1, key), (16, rows)):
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


icons = [icon(ICON, KEY_M, SPEAKER), icon(ICON, KEY_M, SILENT)]
index[SETTINGS[1] : SETTINGS[1] + SETTINGS[3], SETTINGS[0] : SETTINGS[0] + SETTINGS[2]] = icon(SETTINGS, KEY_S, GEAR)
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
    tones = lambda hue: f"[{row([rgb(c) for c in TONES[hue][:4]])}]"
    blob, starts = steps()
    (art / "letters.bin").write_bytes(np.array(blob, ">u2").tobytes())
    print("passi delle lettere:", 2 * len(blob), "byte, il più lungo", 4 * max(np.diff(starts)))
    sway = [round(-SWAY * np.sin(2 * np.pi * t / SWAY_FRAMES)) for t in range(SWAY_FRAMES)]
    whole = lambda pairs: ", ".join(f"({int(top)}, {int(bottom) + 1})" for top, bottom in pairs)
    swell = [int(y / (1.6 + (y - 139) / 77 * 4.5) * 256 / 2 / np.pi) % 256 for y in range(139, 216)]
    ship = ", ".join(f'"{line}"' for line in boat_rows)
    text = f"""//! La schermata iniziale, scritta da `art/pixellab/title/title.py`: non si cambia a mano.

/// Le righe con il cielo, dall'alto, e i loro colori.
pub const SKY: [u32; {SKY_LINES}] = [{row(sky_rows[:SKY_LINES])}];
/// I colori fermi, dal posto {STILL} in poi.
pub const STILL: [u32; {256 - STILL}] = [{row(palette[STILL:])}];
/// I colori fermi dei bordi delle lettere, dal posto {LETTERING} in poi.
pub const LETTERING: [u32; {len(edges)}] = [{row(edges)}];
/// Chiaro, pieno, pieno sotto la metà e scuro di ogni lettera del titolo, e di START.
pub const LETTER_TONES: [[u32; 4]; 9] = [{", ".join(tones(hue) for hue in LETTER_HUES)}];
pub const START_TONES: [u32; 4] = {tones("gold")};
/// Quanto sale e scende una lettera, e a che altezza è in ogni quadro del giro.
pub const SWAY: i32 = {SWAY};
pub const SWAY_AT: [i32; {SWAY_FRAMES}] = {sway};
/// Dove comincia in `letters.bin`, in coppie di parole, ogni passo di ogni lettera, e dove finisce l'ultimo.
pub const STEP_AT: [usize; {len(starts)}] = {starts};
/// La prima riga di ogni lettera e quella dopo l'ultima, quando sale e quando scende.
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
    subprocess.run(["rustfmt", "--edition", "2024", art / "title.rs"], check=True)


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
            c = shade(hue, (y - top) / (bottom - top))
            s = shine((y * 1.0 + i * 17 - frame * 2.4) % 330 - 165)
            table[y, LETTERS + i] = c + (255 - c) * s * 0.8
    for i, (top, bottom) in enumerate(start_spans):
        for y in range(int(top), int(bottom) + 1):
            c = shade("gold", (y - top) / (bottom - top))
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
