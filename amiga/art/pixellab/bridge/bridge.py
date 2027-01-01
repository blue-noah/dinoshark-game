# /// script
# requires-python = ">=3.14"
# dependencies = ["pillow"]
# ///
"""Disegna il ponte arcobaleno: la casella che si ripete e il capo con la nuvoletta (ADR 0080), poi le
stesse due per i ponti sulle buche dell'Amiga.

Uso: uv run bridge.py, che riscrive bridge.png qui accanto.
Le fasce sono righe piene, così si ripetono senza giunture; la nuvoletta è quella di PixelLab, ripulita.
"""

from pathlib import Path

from PIL import Image

HERE = Path(__file__).parent
SIZE = 32
# I colori dello scenario, `PALETTE` in artgen/src/ground.rs.
OUTLINE, PLUM, PINK, CREAM = 0x322C43, 0x693F55, 0xF08CB4, 0xFFF2D8
BANDS = (0xC8283C, 0xF07A28, 0xFFD23F, 0x53B339, 0x3F6FD8, 0x8A3CBF)
EDGE, BAND = 4, 3
# Le stelline, a croce: il centro.
STARS = ((8, 8), (23, 14))
# La nuvoletta scende di due righe, e sotto questa riga il rosa resta solo sul fondo.
DROP, LOWER = 2, 19
# I punti in più del contorno e uno solitario, dell'originale.
STRAY = ((5, 13), (4, 14), (5, 14), (4, 15), (20, 18))


def rgba(colour: int) -> tuple[int, int, int, int]:
    return (colour >> 16, colour >> 8 & 0xFF, colour & 0xFF, 255)


def bridge(bands: tuple[int, ...]) -> Image.Image:
    rows = [CREAM] * EDGE + [band for band in bands for _ in range(BAND)] + [CREAM]
    tile = Image.new("RGBA", (SIZE, SIZE))
    for y, colour in enumerate(rows):
        tile.paste(rgba(colour), (0, y, SIZE, y + 1))
    for x, y in STARS:
        for dx, dy in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
            tile.putpixel((x + dx, y + dy), rgba(CREAM))
    return tile


def cloud(outline: int) -> Image.Image:
    """La nuvoletta con il fondo rosa invece che prugna, troppo scuro sul cielo."""
    image = Image.open(HERE / "original-cloud.png").convert("RGBA")
    for y in range(SIZE):
        for x in range(SIZE):
            point = image.getpixel((x, y))
            if point == rgba(PINK) and y >= LOWER or (x, y) in STRAY:
                image.putpixel((x, y), rgba(CREAM))
            elif point == rgba(PLUM):
                image.putpixel((x, y), rgba(PINK))
            elif point == rgba(OUTLINE):
                image.putpixel((x, y), rgba(outline))
    return image


def main() -> None:
    sheet = Image.new("RGBA", (4 * SIZE, SIZE))
    # Sulle buche le fasce hanno un colore solo, che il copper cambia a ogni riga, e il contorno è quello
    # della terra: gli altri lì sono dell'acqua.
    for index, (bands, outline) in enumerate(((BANDS, OUTLINE), ((BANDS[2],) * len(BANDS), PLUM))):
        tile = bridge(bands)
        sheet.paste(tile, (2 * index * SIZE, 0))
        tile.alpha_composite(cloud(outline).crop((0, 0, SIZE, SIZE - DROP)), (0, DROP))
        sheet.paste(tile, ((2 * index + 1) * SIZE, 0))
    sheet.save(HERE / "bridge.png")


if __name__ == "__main__":
    main()
