#!/usr/bin/env python3
"""Genera i disegni della schermata iniziale in assets/art/title/ (ADR 0062).

Ricalcano il titolo e il quadro generati con PixelLab (`amiga/art/pixellab/title`): il titolo a lettere
staccate, perché ognuna ondeggi, e il fondale a pezzi, perché si muova. Rilanciarlo dopo aver cambiato
un disegno: `python3 tools/title_art.py`.
"""

from pathlib import Path

from title import letters, scenery

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "title"
NOTE = "Generato da tools/title_art.py: non modificarlo a mano."
DRAWINGS = {
    **{
        f"letter_{index}_{layer}": letters.letter(char, tones, layer)
        for index, (char, tones) in enumerate(letters.LOGO)
        for layer in ("halo", "ink", "body")
    },
    "start": letters.start,
    "easy": letters.word("EASY"),
    "normal": letters.word("NORMAL"),
    "hard": letters.word("HARD"),
    "quit": letters.word("QUIT?"),
    "yes": letters.word("YES", key="Y"),
    "no": letters.word("NO", key="N"),
    "arrow": letters.arrow,
    "sound_on": letters.speaker(True),
    "sound_off": letters.speaker(False),
    "rainbow": letters.rainbow,
    "sky": scenery.sky,
    "rays": scenery.rays,
    "big_cloud": scenery.big_cloud,
    "small_cloud": scenery.small_cloud,
    "logo_cloud": scenery.logo_cloud,
    "hills": scenery.hills,
    "sea": scenery.sea,
    "waves": scenery.waves,
    "boat": scenery.boat,
    "ground": scenery.ground,
    "palm": scenery.palm,
    "fern": scenery.fern,
    "sparkle": scenery.sparkle,
}

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, draw in DRAWINGS.items():
        (OUT / f"{name}.svg").write_text(draw(NOTE).svg())
    print(f"{len(DRAWINGS)} disegni in {OUT}")
    print("larghezze delle lettere:", [letters.SHAPES[char][1] + 2 * letters.PAD for char, _ in letters.LOGO])
