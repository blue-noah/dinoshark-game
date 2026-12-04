#!/usr/bin/env python3
"""Genera i fotogrammi del dinoshark in assets/art/dinoshark/ (ADR 0011).

Un solo disegno, con zampe e coda in pose diverse: 32x24 pixel sullo schermo, 128 unità del
disegno per casella. Rilanciarlo dopo aver cambiato il disegno: `python3 tools/dinoshark_frames.py`.
"""

from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "art" / "dinoshark"
HEAD = (
    '<svg xmlns="http://www.w3.org/2000/svg" width="32" height="24" '
    'viewBox="-5.333 0 170.667 128" preserveAspectRatio="none">\n'
)
INK = "#3d5a80"
SKIN = "#8fb3d9"
SHADE = "#7397bf"

# Zampe: (x a sinistra, y dell'anca, altezza, colore). A = dietro vicina + davanti lontana.
REAR_FAR = (46, 90, 34, SHADE)
FRONT_FAR = (98, 90, 34, SHADE)
REAR_NEAR = (60, 94, 31, SKIN)
FRONT_NEAR = (112, 94, 31, SKIN)


def leg(spec, angle, lift):
    x, y, height, fill = spec
    return (
        f'<rect x="{x}" y="{y - lift}" width="20" height="{height}" rx="9" fill="{fill}" '
        f'transform="rotate({angle} {x + 10} {y - lift + 4})"/>'
    )


def frame(far, near, tail):
    """`far` e `near`: (angolo, sollevamento) per le zampe [dietro, davanti] di ogni lato."""
    (rear_far, front_far), (rear_near, front_near) = far, near
    return (
        HEAD
        + f'  <g stroke="{INK}" stroke-width="6" stroke-linejoin="round" stroke-linecap="round">\n'
        + f"    {leg(REAR_FAR, *rear_far)}\n    {leg(FRONT_FAR, *front_far)}\n"
        + f'    <path d="M44 62 Q24 56 10 30 Q22 64 8 98 Q26 80 44 84 Z" fill="{SKIN}" '
        f'transform="rotate({tail} 44 72)"/>\n'
        + f'    <ellipse cx="88" cy="70" rx="62" ry="38" fill="{SKIN}"/>\n'
        + f"    {leg(REAR_NEAR, *rear_near)}\n    {leg(FRONT_NEAR, *front_near)}\n"
        + "  </g>\n"
        + '  <ellipse cx="96" cy="88" rx="42" ry="16" fill="#eaf2f8"/>\n'
        + f'  <path d="M80 82 Q70 100 88 104 Q88 92 94 86 Z" fill="{SHADE}" stroke="{INK}" '
        'stroke-width="4" stroke-linejoin="round"/>\n'
        + f'  <g fill="none" stroke="{INK}" stroke-width="4" stroke-linecap="round">\n'
        '    <path d="M100 56 Q96 64 100 72"/>\n    <path d="M108 54 Q104 63 108 72"/>\n  </g>\n'
        + f'  <circle cx="124" cy="54" r="15" fill="#ffffff" stroke="{INK}" stroke-width="5"/>\n'
        '  <circle cx="128" cy="56" r="8" fill="#1f2a44"/>\n'
        '  <circle cx="131" cy="51" r="3.5" fill="#ffffff"/>\n'
        '  <ellipse cx="130" cy="79" rx="9" ry="5" fill="#f4a6b4"/>\n'
        '  <path d="M136 84 Q143 92 150 80" fill="none" stroke="#1f2a44" stroke-width="5" '
        'stroke-linecap="round"/>\n'
        "</svg>\n"
    )


STILL = (0, 0)
SWING = 24
FRAMES = {
    "stand": frame((STILL, STILL), (STILL, STILL), 0),
    "breathe": frame((STILL, STILL), (STILL, STILL), 6),
    # Camminata a coppie diagonali: A (dietro vicina, davanti lontana) e B (le altre due).
    "walk_0": frame(((SWING, 0), (-SWING, 0)), ((-SWING, 0), (SWING, 0)), 5),
    "walk_1": frame(((0, 6), (0, 0)), ((0, 0), (0, 6)), 0),
    "walk_2": frame(((-SWING, 0), (SWING, 0)), ((SWING, 0), (-SWING, 0)), -5),
    "walk_3": frame(((0, 0), (0, 6)), ((0, 6), (0, 0)), 0),
    "jump": frame(((35, 6), (30, 6)), ((35, 6), (30, 6)), 14),
    "fall": frame(((-10, 0), (-25, 0)), ((-10, 0), (-25, 0)), -10),
}

OVERLAY_BLINK = (
    HEAD
    + f'  <circle cx="124" cy="54" r="15" fill="{SKIN}" stroke="{INK}" stroke-width="5"/>\n'
    '  <path d="M112 56 Q124 66 136 56" fill="none" stroke="#1f2a44" stroke-width="5" '
    'stroke-linecap="round"/>\n'
    "</svg>\n"
)
OVERLAY_GNAM = (
    HEAD
    + f'  <ellipse cx="142" cy="85" rx="13" ry="10" fill="{SKIN}"/>\n'
    '  <ellipse cx="128" cy="79" rx="11" ry="7" fill="#f4a6b4"/>\n'
    f'  <ellipse cx="143" cy="86" rx="9" ry="8" fill="#1f2a44" stroke="{INK}" stroke-width="3"/>\n'
    '  <ellipse cx="143" cy="91" rx="5.5" ry="3" fill="#f4a6b4"/>\n'
    "</svg>\n"
)

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, svg in {**FRAMES, "blink": OVERLAY_BLINK, "gnam": OVERLAY_GNAM}.items():
        (OUT / f"{name}.svg").write_text(svg)
    print(f"{len(FRAMES) + 2} disegni in {OUT}")
