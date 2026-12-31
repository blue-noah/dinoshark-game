"""La schermata iniziale dell'Amiga (ADR 0063): dai disegni di PixelLab ai 256 colori e ai posti vivi.

    python3 title.py             scrive beach/src/art/title.bin e title.rs, e picture.png
    python3 title.py --frame 60  picture.png com'è, più o meno, al quadro 60

Le lettere sono quelle del titolo di PixelLab, rese lisce: qui si calcolano contorno e smusso a otto
volte la risoluzione, poi ogni punto sceglie una cosa sola. Di sfumato c'è un passo solo, tra
l'interno delle lettere e il contorno. Il loro interno è un colore solo per lettera, che il copper
cambia a ogni riga.
"""

import sys
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).parent
W, H, S = 320, 256, 8
LOGO_AT = (2, -8)
START_AT = (66, 200)
OUTLINE = np.array([38, 8, 70.0])
BEVEL_STEPS = 2

# I posti della tavolozza: 0–31 vivi, cambiati dal copper riga per riga.
SKY = 0
LETTERS = 1  # nove lettere; in basso, le cinque di START
SEA = 10  # tre toni
HALO = 13  # il bordo morbido dell'arcobaleno sul cielo
RAINBOW, RAINBOW_STEPS = 32, 32
SPRITES = 64
MEADOW, MEADOW_STEPS = 80, 16
GLINTS, GLINT_STEPS = 96, 16
STILL, STILL_COLOURS = 112, 142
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
CYCLE = ["ff4a4a", "ff9a2e", "ffee4a", "6fe04e", "38a8f0", "8a5cf0", "e05ad8"]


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


def blur(a, sigma):
    r = int(3 * sigma)
    k = np.exp(-np.arange(-r, r + 1) ** 2 / 2 / sigma**2)
    k /= k.sum()
    for axis in (0, 1):
        a = np.apply_along_axis(lambda v: np.convolve(v, k, "same"), axis, a)
    return a


def big(mask, at, sigma=0.95):
    """La maschera sullo schermo a `S` volte la risoluzione, con i gradini lisciati."""
    ys, xs = np.where(mask)
    pad = 5
    y0, y1, x0, x1 = ys.min() - pad, ys.max() + pad + 1, xs.min() - pad, xs.max() + pad + 1
    small = np.zeros((y1 - y0, x1 - x0))
    small[ys - y0, xs - x0] = 1
    smooth = blur(np.kron(small, np.ones((S, S))), sigma * S)
    full = np.zeros((H * S, W * S))
    top, left = (y0 + at[1]) * S, (x0 + at[0]) * S
    v0, u0 = max(0, -top), max(0, -left)
    v1, u1 = min(smooth.shape[0], H * S - top), min(smooth.shape[1], W * S - left)
    full[top + v0 : top + v1, left + u0 : left + u1] = smooth[v0:v1, u0:u1]
    return full


def distance(mask, reach):
    """La distanza da `mask` in punti dello schermo, fino a `reach`."""
    r = int(reach * S) + 1
    far = float(r + 1)
    flat = np.where(mask, 0.0, far)
    for direction in (1, -1):
        row = flat[:, ::direction]
        for x in range(1, row.shape[1]):
            row[:, x] = np.minimum(row[:, x], row[:, x - 1] + 1)
    best = np.full(mask.shape, far**2)
    for d in range(-r, r + 1):
        moved = np.full(mask.shape, far)
        if d >= 0:
            moved[d:] = flat[: flat.shape[0] - d]
        else:
            moved[:d] = flat[-d:]
        best = np.minimum(best, moved**2 + d * d)
    return np.sqrt(best) / S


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

# Le nuvole del titolo stanno sul fondale, dietro alle lettere; la palma ci passa davanti.
logo = np.array(Image.open(HERE / "logo.png").convert("RGBA")).astype(int)
solid = logo[..., 3] > 127
dark = solid & (logo[..., :3].sum(2) < 230)
parts = sorted(components(solid & ~dark), key=lambda p: -p.sum())
cloud_parts = parts[1:3]
letters = sorted(parts[3:12], key=lambda p: np.where(p)[1].min())
palm_zone = backdrop[80:150, :38].copy()
r, g, b = (palm_zone[..., i] for i in range(3))
palm = ((g > r + 12) & (g > b + 8)) | (palm_zone.sum(2) < 230) | ((r > b + 35) & (palm_zone.sum(2) < 420))
for part in cloud_parts:
    cloud = np.zeros((136, 320), bool)
    tint = np.zeros((136, 320, 3), int)
    cloud[:, LOGO_AT[0] : LOGO_AT[0] + 316] = part
    tint[:, LOGO_AT[0] : LOGO_AT[0] + 316] = logo[..., :3]
    # Dentro la nuvola restano pezzi di arcobaleno e di alone viola: prendono il bianco vicino.
    stray = cloud & ((tint.max(2) - tint.min(2) > 75) | (tint.sum(2) < 480))
    tint[stray] = 255
    left = np.where(cloud)[1].min() < 160
    edge = np.where(cloud.any(0))[0].min() if left else np.where(cloud.any(0))[0].max()
    for x in range(0, edge) if left else range(edge + 1, W):
        cloud[:, x], tint[:, x] = cloud[:, edge], tint[:, edge]
    # Sotto le lettere la nuvola continua un po', perché il contorno liscio non scopra buchi.
    for _ in range(6):
        for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            moved = np.roll(cloud, (dy, dx), (0, 1))
            under = np.zeros_like(cloud)
            under[:, LOGO_AT[0] : LOGO_AT[0] + 316] = dark | np.any(letters, 0)
            fresh = moved & ~cloud & under
            tint[fresh] = np.roll(tint, (dy, dx), (0, 1))[fresh]
            cloud |= fresh
    ys, xs = np.where(cloud)
    keep = ys + LOGO_AT[1] >= 0
    ys, xs = ys[keep], xs[keep]
    backdrop[ys + LOGO_AT[1], xs] = tint[ys, xs]
    sky[ys + LOGO_AT[1], xs] = False
backdrop[80:150, :38][palm] = palm_zone[palm]
code = (backdrop << np.array([16, 8, 0])).sum(2)

is_code = lambda *codes: np.isin(code, [int(c, 16) for c in codes])
yy, xx = np.mgrid[:H, :W]
sea_zone = (yy >= 139) & (yy < 216)
deep = sea_zone & is_code("0782b3", "0298c1")
mid = sea_zone & is_code("05c0d6", "0cbcc9", "08a9c2", "0ba0bf")
bright = sea_zone & is_code("63ebef", "41c8c7")
foam = sea_zone & is_code("f2fefd") & (yy < 214)
meadow = is_code("8fd043") & (yy >= 178)

# Il fondale resta com'è, a punti netti: levigato sembrava sfocato.
whole = lambda a: np.repeat(np.repeat(a, S, 0), S, 1)
crisp = np.where(sky[..., None], sky_rows[:, None], backdrop.astype(float))
fine, fine_sky = whole(crisp), whole(sky)

# --- arcobaleno e lettere, a otto volte la risoluzione ----------------------------------------

Y, X = (np.mgrid[: H * S, : W * S] + 0.5) / S
CENTRE, OUTER, THICK = (159.0, 178.0), 173.0, 40.0
radius = np.hypot(X - CENTRE[0], Y - CENTRE[1])
across = (OUTER - radius) / THICK
bow = (across >= 0) & (across < 1) & fine_sky & (Y < 100)
halo = (((radius - OUTER > 0) & (radius - OUTER < 1.6)) | ((across >= 1) & (across < 1 + 1.6 / THICK))) & fine_sky & (Y < 100)
# Con i colori che scorrono l'antialias dell'arcobaleno sta nei suoi passi, larghi poco più di un punto.
bow_step = np.clip((across * RAINBOW_STEPS).astype(int), 0, RAINBOW_STEPS - 1)
cycle = ramp(CYCLE + CYCLE[:1], np.arange(RAINBOW_STEPS) / RAINBOW_STEPS)
fine[halo] = fine[halo] * 0.5 + 255 * 0.5
fine[bow] = cycle[bow_step[bow]]

fill = np.zeros((H * S, W * S), np.uint8)  # 0 niente, 1–9 la lettera


def letter_ramp(hue, top, bottom, y):
    return ramp(RAMPS[hue], (y - top) / (bottom - top))


def write(masks, picture, at, hues, thick, drop, rim):
    """Scrive le lettere: ombra, contorno, smusso e riflessi in `fine`, l'interno in `fill`."""
    shapes = [big(mask, at) > 0.5 for mask in masks]
    every = np.any(shapes, 0)
    out = distance(every, thick + drop)
    edge = out <= thick
    for d in range(1, int(drop * S) + 1):
        edge[d:] |= out[:-d] <= thick
    fine[edge] = OUTLINE
    fill[edge] = 0
    lum = picture[..., :3].sum(2)
    spans, glares = [], np.zeros((H * S, W * S), bool)
    for index, (shape, mask, hue) in enumerate(zip(shapes, masks, hues)):
        ys, xs = np.where(shape)
        box = np.s_[max(ys.min() - S * 6, 0) : ys.max() + S * 6, max(xs.min() - S * 6, 0) : xs.max() + S * 6]
        top, bottom = ys.min() / S, ys.max() / S
        spans.append((top, bottom))
        inside = distance(~shape[box], rim + 3)
        soft = blur(np.minimum(inside, rim + 1.5), S * 0.8)
        gy, gx = np.gradient(soft)
        size = np.maximum(np.hypot(gx, gy), 1e-6)
        light = (gx * 0.45 + gy * 0.9) / size
        body = letter_ramp(hue, top, bottom, Y[box])
        lit = np.round(np.clip(light, 0, 1) * 2)[..., None] / 2
        shaded = np.round(np.clip(-light, 0, 1) * 2)[..., None] / 2
        # Lo smusso a gradini netti, come lo disegnerebbe una mano.
        depth = (np.ceil(np.clip(1.15 - inside / rim, 0, 1) * BEVEL_STEPS) / BEVEL_STEPS)[..., None]
        colour = body + (np.array([255, 255, 240.0]) - body) * lit * 0.62 * depth
        colour = colour + (rgb(RAMPS[hue][2]) * 0.72 - colour) * shaded * 0.85 * depth
        here = shape[box]
        fine[box][here] = colour[here]
        core = here & (inside >= rim)
        fill[box][core] = index + 1
        fill[box][here & ~core] = 0
        shine = mask & (lum >= 700)
        if shine.sum() >= 3:
            glare = big(shine, at, 0.6)[box] > 0.42
            glare &= here & (inside > 0.8)
            fine[box][glare] = 255
            glares[box] |= glare
            fill[box][glare] = 0
    return spans, (edge | every, every, glares)


spans, written = write(letters, logo, LOGO_AT, LETTER_HUES, 2.9, 2.6, 2.4)
start = np.array(Image.open(HERE / "start.png").convert("RGBA")).astype(int)
solid_start = (start[..., 3] > 127) & (start[..., :3].sum(2) >= 260)
start_letters = sorted(sorted(components(solid_start), key=lambda p: -p.sum())[:5], key=lambda p: np.where(p)[1].min())
start_spans, start_written = write(start_letters, start, START_AT, ["gold"] * 5, 2.6, 2.4, 2.0)

# --- dai punti fini ai posti della tavolozza ----------------------------------------------------

block = lambda a: a.reshape(H, S, W, S)
true = crisp.copy()


def settle(at, inside, glares):
    """Dà a ogni punto delle scritte un colore solo: riflesso, interno o contorno."""
    share = lambda mask: block(mask).mean((1, 3))
    out, body, light = share(at) >= 0.5, share(inside), share(glares)
    plain = (inside & ~glares).astype(float)
    many = np.maximum(block(plain).sum((1, 3)), 1)
    mean = (fine * plain[..., None]).reshape(H, S, W, S, 3).sum((1, 3)) / many[..., None]
    true[out] = OUTLINE
    # L'unico passo sfumato: dove la curva taglia il punto quasi a metà.
    half = out & (body >= 0.3) & (body < 0.5)
    true[half] = mean[half] * 0.45 + OUTLINE * 0.55
    true[out & (body >= 0.5)] = mean[out & (body >= 0.5)]
    true[out & (light >= 0.5)] = 255


settle(*written)
settle(*start_written)
index = np.full((H, W), -1)
lettered = np.zeros((H * S, W * S), bool)
for part, _, _ in (written, start_written):
    lettered |= part
bare = block(lettered).mean((1, 3)) < 0.5
bow_part, halo_part = block(bow).mean((1, 3)), block(halo).mean((1, 3))
sky_near = sky
index[bare & sky] = SKY
index[bare & sky_near & (halo_part > 0.3)] = HALO
pure_bow = bare & sky_near & (bow_part >= 0.5)
centre_step = np.clip(((OUTER - np.hypot(xx + 0.5 - CENTRE[0], yy + 0.5 - CENTRE[1])) / THICK * RAINBOW_STEPS).astype(int), 0, RAINBOW_STEPS - 1)
index[pure_bow] = RAINBOW + centre_step[pure_bow]
free = bare & ~sky
index[free & deep], index[free & mid] = SEA, SEA + 1
index[free & bright] = SEA + 2
noise = np.random.default_rng(7)
# Ogni tratto di schiuma lampeggia tutto insieme, e i tratti vicini uno dopo l'altro.
foam_free = foam & free
for y in range(H):
    x = 0
    while x < W:
        if foam_free[y, x]:
            stop = x
            while stop < W and foam_free[y, stop]:
                stop += 1
            for start_x in range(x, stop, 6):
                step = (start_x // 7 + y * 5 + int(noise.integers(0, 4))) % GLINT_STEPS
                index[y, start_x : min(start_x + 6, stop)] = GLINTS + step
            x = stop
        x += 1
wind = ((xx + (yy - 178) * 1.6 + noise.random((H, W)) * 5) / 9).astype(int) % MEADOW_STEPS
index[free & meadow] = (MEADOW + wind)[free & meadow]
for letter in range(1, 10):
    index[block(fill == letter).mean((1, 3)) >= 0.5] = LETTERS + letter - 1

still = index < 0
palette = np.zeros((256, 3))
chosen = clusters(true[still], STILL_COLOURS)
palette[STILL : STILL + len(chosen)] = chosen
index[still] = STILL + nearest(true[still], chosen)
error = np.sqrt(((palette[index[still]] - true[still]) ** 2).sum(1))
print(f"posti fermi: {still.sum()} punti, errore medio {error.mean():.1f}, 95% {np.percentile(error, 95):.1f}")
tops = [(int(np.where(index == LETTERS + i)[0].min()), int(np.where((index == LETTERS + i) & (yy < 120))[0].max())) for i in range(9)]
print("lettere", [tuple(round(v) for v in s) for s in spans], tops)
print("START", [tuple(round(v) for v in s) for s in start_spans])

palette[INK], palette[PAPER] = (38, 14, 60), (255, 246, 222)

# --- le scritte della difficoltà, in basso --------------------------------------------------------

LABEL = (80, 242, 112, 13)  # sinistra e larghezza a passi di 8 punti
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


ICON = (296, 6, 16, 14)
SPEAKER = """
......#.........
.....##..#......
....###...#.....
#######.#..#....
#######..#.#....
#######..#.#....
#######..#.#....
#######.#..#....
....###...#.....
.....##..#......
......#.........
""".split()
SILENT = """
......#.........
.....##.........
....###.........
#######.#...#...
#######..#.#....
#######...#.....
#######..#.#....
#######.#...#...
....###.........
.....##.........
......#.........
""".split()


def icon(rows):
    """L'altoparlante sul cielo."""
    left, top, wide, high = ICON
    zone = index[top : top + high, left : left + wide].copy()
    ink = np.zeros((high, wide), bool)
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c == "#":
                ink[y + 1, x + 1] = True
    around = np.zeros_like(ink)
    for dy in (-1, 0, 1, 2):
        for dx in (-1, 0, 1):
            around |= np.roll(ink, (dy, dx), (0, 1))
    zone[around], zone[ink] = INK, PAPER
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
/// Il giro dei colori dell'arcobaleno.
pub const RAINBOW_CYCLE: [u32; {len(CYCLE)}] = [{row([rgb(c) for c in CYCLE])}];
/// A che punto dell'onda, su 256, è ogni riga del mare.
pub const SWELL: [u8; {len(swell)}] = [{", ".join(map(str, swell))}];
/// La barca all'orizzonte.
pub const BOAT: [&str; {len(boat_rows)}] = [{ship}];
"""
    (art / "title.rs").write_text(text)


SKY_LINES = 134

# --- l'anteprima: più o meno i conti del copper --------------------------------------------------

SEA_TONES = ["0779b4", "08bcd6", "66ecf0"]


def shine(d):
    return max(0.0, 1 - abs(d) / 11)


def live(frame):
    """La tavolozza di ogni riga al quadro `frame`."""
    table = np.repeat(palette[None], H, 0)
    table[:, SKY] = sky_rows
    table[:, HALO] = sky_rows * 0.5 + 255 * 0.5
    turn = (np.arange(RAINBOW_STEPS) - frame / 3) % RAINBOW_STEPS
    table[:, RAINBOW : RAINBOW + RAINBOW_STEPS] = ramp(CYCLE + CYCLE[:1], turn / RAINBOW_STEPS)
    for i, (hue, (top, bottom)) in enumerate(zip(LETTER_HUES, spans)):
        for y in range(max(int(top), 0), int(bottom) + 1):
            c = letter_ramp(hue, top, bottom, y)
            s = shine((y * 1.0 + i * 17 - frame * 2.4) % 330 - 165)
            table[y, LETTERS + i] = c + (255 - c) * s * 0.8
    for i, (top, bottom) in enumerate(start_spans):
        for y in range(int(top), int(bottom) + 1):
            c = letter_ramp("gold", top, bottom, y)
            s = shine((y * 1.0 + i * 10 - frame * 1.6) % 110 - 55)
            pulse = 0.5 + 0.5 * np.sin(frame / 50 * np.pi * 2 / 1.4)
            c = c + (255 - c) * (s * 0.8 + 0.18 * pulse)
            table[y, LETTERS + i] = np.minimum(c, 255)
    for y in range(139, 216):
        far = (y - 139) / 77
        swell = np.sin(y / (1.6 + far * 4.5) - frame / 14) * 0.5 + 0.5
        for i, tone in enumerate(SEA_TONES):
            c = rgb(tone)
            lighter = c + (rgb("b8fbff") - c) * 0.30 * swell
            table[y, SEA + i] = lighter * (0.92 + 0.10 * far)
    phase = (np.arange(GLINT_STEPS) / GLINT_STEPS - frame / 70) % 1
    glow = np.clip(np.cos(phase * 2 * np.pi) * 0.5 + 0.5, 0, 1) ** 2
    table[:, GLINTS : GLINTS + GLINT_STEPS] = rgb("4fdcea") + (np.array([255, 255, 255.0]) - rgb("4fdcea")) * glow[:, None]
    phase = (np.arange(MEADOW_STEPS) / MEADOW_STEPS - frame / 110) % 1
    gust = (np.cos(phase * 2 * np.pi) * 0.5 + 0.5) ** 3
    table[:, MEADOW : MEADOW + MEADOW_STEPS] = rgb("86c83e") + (rgb("c2ec66") - rgb("86c83e")) * gust[:, None]
    return table.clip(0, 255).round().astype(np.uint8)


def view(frame):
    return live(frame)[yy, index]


if __name__ == "__main__":
    first = view(int(sys.argv[2]) if len(sys.argv) > 2 and sys.argv[1] == "--frame" else 0)
    Image.fromarray(first).save(HERE / "picture.png")
    export()
    print("colori insieme sullo schermo:", len(np.unique(first.reshape(-1, 3), axis=0)))
