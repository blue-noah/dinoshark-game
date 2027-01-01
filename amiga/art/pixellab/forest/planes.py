"""Ricompone il quadro del bosco nei quattro piani dello sfondo dell'Amiga.

`uv run --with pillow python planes.py`, da questa cartella: legge `original-picture.png` e i tre tratti ridipinti
`original-joint-*.png`, e scrive `clouds.png`, `hills.png`, `woods.png` e `meadow.png`, grandi 512 x 256.
"""
from PIL import Image
import os

D = os.path.dirname(os.path.abspath(__file__)) + "/"
W, H = 512, 216
FLIP = Image.Transpose.FLIP_LEFT_RIGHT
load = lambda name: Image.open(D + f"original-{name}.png").convert("RGB")
picture = load("picture")

# Le due querce attraversano colline, alberi e prato, che scorrono a velocità diverse: si tiene il tratto in
# mezzo a loro, e lo si completa con pezzi specchiati. Dove i pezzi si toccano ha ridipinto PixelLab.
scene = Image.new("RGB", (W, H))
scene.paste(picture.crop((105, 0, 383, H)), (0, 0))
scene.paste(picture.crop((299, 0, 383, H)).transpose(FLIP), (278, 0))
scene.paste(picture.crop((105, 0, 255, H)).transpose(FLIP), (362, 0))
for name, (left, right, top), start in (("trees", (82, 180, 94), 318), ("right", (94, 162, 104), 244), ("left", (86, 170, 130), 470)):
    joint = load(f"joint-{name}")
    for x in range(left, right):
        scene.paste(joint.crop((x, top, x + 1, H)), ((start + x - left) % W, top))

# Di quanto salgono sullo schermo il quadro, le colline, che così restano fuori dalla foschia, e le nuvole.
UP, HILLS_UP, CLOUDS_UP = 14, 24, 18
# La riga del quadro dove finiscono le colline e cominciano gli alberi più alti, e quella del prato: lì cambia
# la velocità, quindi nessuna forma le attraversa.
TREETOPS, GRASS = 127, 191
MIST, MIST_ROWS = (0xA9, 0xCD, 0xC9), 11
ORDER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
SKY = [(0x79, 0xB9, 0xDE), (0x82, 0xBF, 0xDE), (0x8F, 0xC9, 0xDF), (0xA0, 0xD2, 0xE0), (0xAD, 0xD7, 0xDD), (0xB9, 0xDC, 0xDA), (0xCB, 0xE2, 0xD9)]
HILLS = [(0x8F, 0xBD, 0xB7), (0x85, 0xB2, 0xB5), (0xA9, 0xCD, 0xC9), (0x81, 0xAA, 0x9F), (0x8D, 0xB4, 0x9A), (0xB0, 0xA2, 0x94)]
CLOUD = [(0xF7, 0xEE, 0xD9), (0xEF, 0xE4, 0xD7), (0xE6, 0xDA, 0xD4), (0xD0, 0xBF, 0xCA)]
TREES = [(0x6D, 0x98, 0x6C), (0x5F, 0x86, 0x66), (0x77, 0x9C, 0x52), (0x9D, 0xB9, 0x57), (0x8D, 0xAE, 0x60), (0x67, 0x92, 0x57), (0x5D, 0x83, 0x55), (0x44, 0x6A, 0x56)]


def nearest(colour, *groups):
    far = lambda one: sum((a - b) ** 2 for a, b in zip(colour, one))
    return min((min(map(far, group)), index) for index, group in enumerate(groups))[1]


new = lambda: Image.new("RGBA", (W, 256))
clouds, hills, woods, meadow = new(), new(), new(), new()

# Le nuvole intere del quadro, lontane tra loro: dove comincia ognuna e dove va.
for box, left, turned in (((22, 30, 172, 93), 20, False), ((309, 24, 360, 46), 232, False), ((284, 61, 341, 93), 320, False), ((309, 24, 360, 46), 430, True)):
    part = picture.crop(box)
    if turned:
        part = part.transpose(FLIP)
    for y in range(part.height):
        for x in range(part.width):
            colour = part.getpixel((x, y))
            # accanto alla nuvola grande spunta la coda di un'altra
            tail = box[0] == 22 and x < 17 and y < 32
            if nearest(colour, SKY, CLOUD) == 1 and not tail:
                # le quattro tinte delle nuvole della spiaggia, che `dither` sfuma
                tone = CLOUD[nearest(colour, *[[one] for one in CLOUD])]
                tone = {CLOUD[1]: CLOUD[0], CLOUD[2]: (0xE4, 0xD9, 0xD2), CLOUD[3]: (0xCD, 0xBD, 0xC7)}.get(tone, tone)
                clouds.putpixel(((left + x) % W, box[1] + y - CLOUDS_UP), (*tone, 255))

for x in range(W):
    tree = False
    for y in range(95, H):
        colour, line = scene.getpixel((x, y)), y - UP
        if y < TREETOPS + HILLS_UP - UP:
            line = y - HILLS_UP
            tree = tree or nearest(colour, SKY + HILLS, TREES) == 1
            kind = nearest(colour, SKY, HILLS)
            # Ai piedi delle colline sale la foschia, fino a coprirle.
            fog = (line + UP - (TREETOPS - MIST_ROWS)) / (MIST_ROWS - 1) * 17
            if fog > ORDER[line % 4][x % 4] or tree:
                hills.putpixel((x, line), (*MIST, 255))
            elif kind:
                hills.putpixel((x, line), (*colour, 255))
        if y >= TREETOPS:
            line = y - UP
            tree = tree or nearest(colour, SKY + HILLS, TREES) == 1
            (woods if y < GRASS else meadow).putpixel((x, line), (*(colour if tree else MIST), 255))
    # Quando lo schermo sale i piani davanti scendono di più, e scoprono altre righe di quelli dietro.
    for line in range(TREETOPS - UP, TREETOPS - UP + 20):
        hills.putpixel((x, line), (*MIST, 255))
    for more in range(20):
        woods.putpixel((x, GRASS - UP + more), (*scene.getpixel((x, GRASS + more)), 255))
    for line in range(H - UP, 256):
        meadow.putpixel((x, line), (*scene.getpixel((x, H - 1 - (line - H + UP) % 16)), 255))

for name, image in (("clouds", clouds), ("hills", hills), ("woods", woods), ("meadow", meadow)):
    image.save(D + name + ".png")
