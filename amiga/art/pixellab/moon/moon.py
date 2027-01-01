# Dalla luna di PixelLab (original-9.png) a quella del gioco: il viso addormentato è ridisegnato a mano, più grande,
# perché si legga da lontano, in due quadri: dorme e respira. Scrive moon.png, i quadri in fila, e stampa le righe per beach/src/art/heaven.rs.
# Si lancia da questa cartella con: uv run --with pillow python moon.py
from PIL import Image

RIM, DISC = (0xD9, 0xAE, 0x6C, 255), (0xFF, 0xF3, 0xCF, 255)
# Il viso, riga per riga: l'occhio chiuso, la guancia e il sorriso; quando respira la bocca diventa una piccola «o» e la
# palpebra scende.
ASLEEP = {
    12: [4, 9], 13: [4, 5, 8, 9], 14: [5, 6, 7, 8],
    17: [3, 4], 18: [3, 4],
    19: [8, 13], 20: [8, 9, 12, 13], 21: [9, 10, 11, 12],
}
BREATH = {
    13: [4, 9], 14: [4, 5, 8, 9], 15: [5, 6, 7, 8],
    17: [3, 4], 18: [3, 4],
    19: [10, 11], 20: [9, 12], 21: [9, 12], 22: [10, 11],
}

moon = Image.open("original-9.png").convert("RGBA")
moon = moon.crop(moon.getbbox())
points = moon.load()
inside = lambda x, y: 0 <= x < moon.width and 0 <= y < moon.height and points[x, y][3] > 127
# Dentro è tutta chiara, e il contorno resta com'è uscito: un punto che tocca il cielo.
edge = {
    (x, y)
    for y in range(moon.height)
    for x in range(moon.width)
    if inside(x, y) and not all(inside(x + i, y + j) for i, j in ((-1, 0), (1, 0), (0, -1), (0, 1)))
}
for y in range(moon.height):
    for x in range(moon.width):
        points[x, y] = (0, 0, 0, 0) if not inside(x, y) else RIM if (x, y) in edge else DISC
sheet = Image.new("RGBA", (2 * moon.width, moon.height))
print(f"pub const MOON: [[&str; {moon.height}]; 2] = [")
for index, face in enumerate((ASLEEP, BREATH)):
    frame = moon.copy()
    points = frame.load()
    for y, columns in face.items():
        for x in columns:
            points[x, y] = RIM
    sheet.paste(frame, (index * moon.width, 0))
    print("    [")
    for y in range(moon.height):
        tones = ("." if points[x, y][3] == 0 else "2" if points[x, y] == DISC else "1" for x in range(moon.width))
        print(f'        "{"".join(tones)}",')
    print("    ],")
print("];")
sheet.save("moon.png")
