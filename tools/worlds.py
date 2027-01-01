"""Genera i disegni del meteo: la foglia del bosco e il fiocco della neve (ADR 0019).

Gli sfondi di bosco e neve li fa `tools/woods_layers.py` (ADR 0056).
"""

from pathlib import Path

ART = Path(__file__).resolve().parent.parent / "assets" / "art"

LEAF = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -16 32 32">
  <!-- Una foglia che cade nel bosco. Generato da tools/worlds.py. -->
  <path d="M-12 10 C-12 -6 0 -14 12 -12 C12 2 4 12 -12 10 Z" fill="#f2a03d" stroke="#b5652a" stroke-width="2.5" stroke-linejoin="round"/>
  <path d="M-12 10 L6 -6" stroke="#b5652a" stroke-width="2" stroke-linecap="round"/>
</svg>
"""

SNOWFLAKE = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="-16 -16 32 32">
  <!-- Un fiocco di neve. Generato da tools/worlds.py. -->
  <g fill="none" stroke="#ffffff" stroke-width="3" stroke-linecap="round">
    <path d="M0 -13 V13 M-11.3 -6.5 L11.3 6.5 M-11.3 6.5 L11.3 -6.5"/>
    <path d="M-4 -10 L0 -6 L4 -10 M-4 10 L0 6 L4 10" stroke-width="2"/>
  </g>
  <circle r="3" fill="#ffffff"/>
</svg>
"""

if __name__ == "__main__":
    (ART / "leaf.svg").write_text(LEAF)
    (ART / "snowflake.svg").write_text(SNOWFLAKE)
