# Dal sole di PixelLab (original-31.png) a quello del gioco: il disco più largo e il viso ridisegnato a mano, più
# grande, perché si legga da lontano. Scrive sun.png e stampa le righe per beach/src/art/heaven.rs.
# Si lancia da questa cartella con: uv run --with pillow python sun.py
from PIL import Image

SIZE, RADIUS = 32, 9.6
RAYS, DISC = (0xFF, 0xC6, 0x5A, 255), (0xFF, 0xF6, 0xD0, 255)
# Metà viso, riga per riga: le colonne a sinistra del centro. L'altra metà è allo specchio.
FACE = {
    12: [11, 12], 13: [10, 11, 12, 13], 14: [10, 13],
    17: [12], 18: [12, 13], 19: [13, 14, 15],
}

sun = Image.open("original-31.png").convert("RGBA")
points = sun.load()
centre = (SIZE - 1) / 2
for y in range(SIZE):
    for x in range(SIZE):
        if (x - centre) ** 2 + (y - centre) ** 2 <= RADIUS**2:
            points[x, y] = DISC
for y, columns in FACE.items():
    for x in columns:
        points[x, y] = points[SIZE - 1 - x, y] = RAYS
sun.save("sun.png")
for y in range(SIZE):
    tones = ("." if points[x, y][3] == 0 else "2" if points[x, y] == DISC else "1" for x in range(SIZE))
    print(f'    "{"".join(tones)}",')
