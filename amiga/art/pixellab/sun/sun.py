# Il sole del gioco in cinque quadri, sul modello di quello di PixelLab (original-31.png): il viso è ridisegnato a mano,
# più grande, perché si legga da lontano, e dodici raggi girano di un quarto di passo alla volta. L'ultimo fa
# l'occhiolino. Scrive sun.png, i quadri in fila, e stampa le righe per beach/src/art/heaven.rs.
# Si lancia da questa cartella con: uv run --with pillow python sun.py
from math import atan2, degrees, hypot

from PIL import Image

SIZE, RADIUS = 32, 9.6
RAYS, DISC = (0xFF, 0xC6, 0x5A, 255), (0xFF, 0xF6, 0xD0, 255)
# Metà viso, riga per riga: le colonne a sinistra del centro. L'altra metà è allo specchio.
FACE = {
    12: [11, 12], 13: [10, 11, 12, 13], 14: [10, 13],
    17: [12], 18: [12, 13], 19: [13, 14, 15],
}
EYE = (12, 13, 14)
# Da un raggio all'altro, in gradi, in quante posizioni ci si arriva, e da dove a dove vanno i raggi, in punti.
STEP, TURNS = 30, 4
BASE, TIP = 10.5, 15.5
FINE = 5
centre = (SIZE - 1) / 2


def lit(x, y, turn):
    """Se il punto è di un raggio: lo è più di metà dei punticini in cui si divide."""
    inside = 0
    for i in range(FINE):
        for j in range(FINE):
            u, v = (at - centre + (k + 0.5) / FINE - 0.5 for at, k in ((x, i), (y, j)))
            away = (degrees(atan2(u, -v)) - turn) % STEP
            slope = 1 - min(away, STEP - away) / (STEP / 2)
            inside += hypot(u, v) <= min(TIP, BASE + 5.4 * slope)
    return 2 * inside > FINE**2


def sun(turn, wink):
    image = Image.new("RGBA", (SIZE, SIZE))
    points = image.load()
    for y in range(SIZE):
        for x in range(SIZE):
            if hypot(x - centre, y - centre) <= RADIUS:
                points[x, y] = DISC
            elif lit(x, y, turn):
                points[x, y] = RAYS
    for y, columns in FACE.items():
        for x in columns:
            points[x, y] = RAYS
            if not (wink and y in EYE):
                points[SIZE - 1 - x, y] = RAYS
    if wink:
        for x in range(18, 22):
            points[x, 13] = RAYS
    return image


frames = [sun(STEP * turn / TURNS, False) for turn in range(TURNS)] + [sun(0, True)]
sheet = Image.new("RGBA", (SIZE * len(frames), SIZE))
print(f"pub const SUN: [[&str; {SIZE}]; {len(frames)}] = [")
for index, frame in enumerate(frames):
    sheet.paste(frame, (index * SIZE, 0))
    points = frame.load()
    print("    [")
    for y in range(SIZE):
        tones = ("." if points[x, y][3] == 0 else "2" if points[x, y] == DISC else "1" for x in range(SIZE))
        print(f'        "{"".join(tones)}",')
    print("    ],")
print("];")
sheet.save("sun.png")
