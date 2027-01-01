# /// script
# requires-python = ">=3.14"
# dependencies = []
# ///
"""Disegna l'acqua delle buche e la bolla che salva il dinoshark, per il gioco desktop e web (ADR 0094).

Uso: uv run tools/water_art.py, che riscrive assets/art/water/*.svg e assets/art/bubble/*.svg.
Una casella è 128 unità. I blu dell'acqua sono quelli dell'Amiga, in amiga/beach/src/pool.rs.
"""

from math import cos, pi, sin
from pathlib import Path

ART = Path(__file__).parent.parent / "assets" / "art"
# Il blu dalla superficie al fondo: a che punto e di che colore.
DEEP = ((0, "#7fd4f2"), (0.16, "#4fa6ec"), (0.41, "#3a72d6"), (0.7, "#2a449c"), (1, "#202458"))
FOAM, SKIN = "#f4fdff", "#7fd4f2"
# La pellicola della bolla, a spicchi: il colore cambia girando intorno, come nel sapone vero.
FILM = ("#ffb3dd", "#d3b6ff", "#a5c9ff", "#9df0f2", "#c2f7c9", "#fff3ae", "#ffd0b5")


def stops(*colours: tuple[float, str, float]) -> str:
    return "".join(f'<stop offset="{at}" stop-color="{c}" stop-opacity="{a}"/>' for at, c, a in colours)


def svg(path: str, size: tuple[int, int], comment: str, defs: str, body: str) -> None:
    file = ART / path
    file.parent.mkdir(exist_ok=True)
    file.write_text(
        f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size[0]} {size[1]}">
  <!-- Generato da tools/water_art.py: non modificarlo a mano. {comment} -->
  <defs>
    {defs}
  </defs>
  {body}
</svg>
""",
        encoding="utf-8",
    )


def waves(width: int, rest: float, crests: tuple[tuple[int, float, float], ...]) -> list[tuple[float, float]]:
    """Il pelo dell'acqua: ogni onda entra un numero intero di volte nella larghezza, così il disegno si ripete."""
    return [
        (x, rest - sum(high * sin(2 * pi * (turns * x / width + shift)) for turns, high, shift in crests))
        for x in range(0, width + 1, 4)
    ]


def line(points: list[tuple[float, float]]) -> str:
    return "L".join(f"{x:.1f} {y:.1f}" for x, y in points)


def water() -> None:
    down = 'x1="0" y1="0" x2="0" y2="1"'
    body = stops(*((at, colour, 1) for at, colour in DEEP))
    svg("water/pool.svg", (32, 256), "L'acqua ferma: si allarga quanto la buca.",
        f'<linearGradient id="deep" {down}>{body}</linearGradient>',
        '<rect width="32" height="256" fill="url(#deep)"/>')
    veil = stops((0, "#4fa6ec", 0.35), (0.35, "#3a72d6", 0.6), (1, "#202458", 0.97))
    svg("water/veil.svg", (32, 256), "L'acqua davanti a chi ci finisce dentro: sempre meno chiara.",
        f'<linearGradient id="veil" {down}>{veil}</linearGradient>',
        '<rect width="32" height="256" fill="url(#veil)"/>')
    light = stops((0, "#c8f4ff", 0), (0.12, "#c8f4ff", 0.5), (0.5, "#c8f4ff", 0.24), (1, "#c8f4ff", 0))
    beam = stops((0, "#ffffff", 0), (0.35, "#ffffff", 0.9), (0.5, "#ffffff", 0.5), (0.7, "#ffffff", 1), (1, "#ffffff", 0))
    svg("water/ray.svg", (112, 224), "Un raggio di luce che scende nell'acqua, sfumato anche ai lati.",
        f'<linearGradient id="light" {down}>{light}</linearGradient>\n    '
        f'<linearGradient id="beam" x1="0" y1="0" x2="1" y2="0">{beam}</linearGradient>\n    '
        '<mask id="sides"><rect x="54" width="46" height="224" fill="url(#beam)" transform="skewX(-12)"/></mask>',
        '<rect width="112" height="224" fill="url(#light)" mask="url(#sides)"/>')
    for name, rest, crests, strong in (
        ("front", 22, ((1, 5, 0), (2, 2, 0.3)), True), ("back", 15, ((1, 4, 0.5), (3, 1.5, 0.1)), False),
    ):
        top = waves(128, rest, crests)
        low = [(x, y + 7 + 2 * cos(4 * pi * x / 128)) for x, y in top]
        foam = f"M{line(top)}L{line(low[::-1])}Z"
        fill = stops((0, SKIN if strong else "#a9e4f6", 1), (0.35, SKIN, 0.7 if strong else 0.4), (1, SKIN, 0))
        svg(f"water/wave_{name}.svg", (128, 64), "Il pelo dell'acqua: si ripete in orizzontale e scorre.",
            f'<linearGradient id="skin" {down}>{fill}</linearGradient>',
            f'<path d="M{line(top)}L128 64L0 64Z" fill="url(#skin)"/>\n  '
            f'<path d="{foam}" fill="{FOAM}" opacity="{0.95 if strong else 0.6}"/>')
    svg("water/drop.svg", (48, 48), "Una goccia di spruzzo.",
        f'<radialGradient id="drop" cx="0.38" cy="0.34" r="0.7">{stops((0, "#ffffff", 1), (0.45, "#b9ecfb", 1), (1, "#4fa6ec", 1))}</radialGradient>',
        '<circle cx="24" cy="24" r="20" fill="url(#drop)" stroke="#2f6fc0" stroke-width="3"/>'
        '<circle cx="17" cy="16" r="5" fill="#ffffff"/>')

    lens = stops((0, "#ffffff", 0), (0.5, "#ffffff", 1), (1, "#ffffff", 0))
    svg("water/glint.svg", (96, 48), "Un riflesso: due lenti di luce, una più corta.",
        f'<linearGradient id="lens" x1="0" y1="0" x2="1" y2="0">{lens}</linearGradient>',
        '<g fill="url(#lens)"><path d="M6 20 Q44 12 82 20 Q44 28 6 20Z"/><path d="M34 34 Q62 29 90 34 Q62 39 34 34Z"/></g>')


def bubble() -> None:
    glass = stops((0, "#e8fbff", 0.05), (0.62, "#d6f4ff", 0.1), (0.86, "#c4e6ff", 0.3), (1, "#ffffff", 0.72))
    shine = stops((0, "#ffffff", 0.95), (1, "#ffffff", 0.15))
    svg("bubble/glass.svg", (256, 256), "La bolla che salva il dinoshark: il vetro e i riflessi, che stanno fermi.",
        f'<radialGradient id="glass">{glass}</radialGradient>\n    '
        f'<linearGradient id="shine" x1="0" y1="0" x2="1" y2="1">{shine}</linearGradient>',
        '<circle cx="128" cy="128" r="121" fill="url(#glass)"/>\n  '
        '<circle cx="128" cy="128" r="121" fill="none" stroke="#5b78c8" stroke-width="4" opacity="0.75"/>\n  '
        '<circle cx="128" cy="128" r="117" fill="none" stroke="#ffffff" stroke-width="3" opacity="0.8"/>\n  '
        # La finestra in alto a sinistra, la virgola accanto e la luce che rientra dal basso.
        '<path d="M42 104 Q54 56 100 38 Q112 36 108 46 Q72 62 58 106 Q50 120 42 104 Z" fill="url(#shine)"/>\n  '
        '<ellipse cx="127" cy="36" rx="8" ry="5" transform="rotate(8 127 36)" fill="#ffffff" opacity="0.9"/>\n  '
        '<path d="M150 224 Q198 208 218 160 Q206 196 150 224 Z" fill="#ffffff" opacity="0.75" stroke="#ffffff" '
        'stroke-width="4" stroke-linejoin="round"/>')
    # I colori del sapone: macchie larghe che si fondono girando intorno, e si vedono solo verso il bordo.
    patches, defs = [], []
    for index, colour in enumerate(FILM):
        angle = 2 * pi * index / len(FILM)
        # Lo spessore va e viene: la pellicola non è uguale dappertutto.
        power = 0.8 + 0.2 * sin(2 * angle + 0.6)
        defs.append(f'<radialGradient id="c{index}">{stops((0, colour, power), (0.5, colour, power * 0.7), (1, colour, 0))}</radialGradient>')
        patches.append(f'<circle cx="{128 + 100 * cos(angle):.1f}" cy="{128 + 100 * sin(angle):.1f}" r="84" fill="url(#c{index})"/>')
    rim = stops((0, "#000000", 1), (0.6, "#000000", 1), (0.74, "#4a4a4a", 1), (0.9, "#e0e0e0", 1), (1, "#ffffff", 1))
    defs.append(f'<radialGradient id="rim">{rim}</radialGradient>')
    defs.append('<mask id="edge"><circle cx="128" cy="128" r="117" fill="url(#rim)"/></mask>')
    svg("bubble/film.svg", (256, 256), "I colori del sapone, che girano piano dentro il vetro.", "\n    ".join(defs),
        '<g mask="url(#edge)">' + "".join(patches) + "</g>")


if __name__ == "__main__":
    water()
    bubble()
