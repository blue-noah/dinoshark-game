# Il sole, il cuore e il cesto del riepilogo della sera: dalle proposte scelte di PixelLab, e dal sole del cielo, alle
# righe di beach/src/art/board.rs, che riscrive sul posto.
# Si lancia da questa cartella con: uv run --with pillow python recap.py
import re
from pathlib import Path

from PIL import Image

BOARD = Path("../../../beach/src/art/board.rs")
# I colori dello scenario, come in artgen/src/ground.rs.
PALETTE = (
    "322C43 693F55 964B4C B36950 DE9A60 3A8F40 53B339 B4DE5B F08CB4 C8283C F07A28 FFD23F 3F6FD8 8A3CBF FFF2D8"
).split()
RAYS, DISC = "c", "f"


def rows(image):
    image = image.crop(image.getbbox())

    def code(point):
        red, green, blue, alpha = point
        return "." if alpha < 128 else f"{1 + PALETTE.index(f'{red:02X}{green:02X}{blue:02X}'):x}"

    return ["".join(code(image.getpixel((x, y))) for x in range(image.width)) for y in range(image.height)]


def heart():
    """Nel cartello ci sono 32 righe: l'aureola perde una riga in mezzo e si avvicina di un'altra."""
    drawn = rows(Image.open("original-heart.png").convert("RGBA"))
    halo, rest = drawn[:3] + drawn[4:7], drawn[7:]
    joined = "".join(ring if ring != "." else wing for ring, wing in zip(halo[-1], rest[0]))
    return [*halo[:-1], joined, *rest[1:]]


def sun():
    """Il primo quadro del sole del cielo, fin sotto il sorriso: il resto è dietro il cartello."""
    image = Image.open("../sun/sun.png").convert("RGBA").crop((0, 1, 32, 22))
    tones = {(0xFF, 0xC6, 0x5A): RAYS, (0xFF, 0xF6, 0xD0): DISC}

    def code(x, y):
        *colour, alpha = image.getpixel((x, y))
        return tones[tuple(colour)] if alpha else "."

    return ["".join(code(x, y) for x in range(image.width)) for y in range(image.height)]


source = BOARD.read_text()
for name, drawing in {
    "SUN": sun(),
    "HEART": heart(),
    "BASKET": rows(Image.open("original-basket.png").convert("RGBA")),
}.items():
    lines = "".join(f'    "{row}",\n' for row in drawing)
    new = f"pub const {name}: [&str; {len(drawing)}] = [\n{lines}];"
    source, times = re.subn(rf"pub const {name}: \[&str; \d+\] = \[\n.*?\n\];", new, source, flags=re.DOTALL)
    assert times == 1, name
BOARD.write_text(source)
