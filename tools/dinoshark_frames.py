#!/usr/bin/env python3
"""Genera i fotogrammi del dinoshark in assets/art/dinoshark/ (ADR 0043), la cuffia e l'icona.

Il disegno ricalca lo sprite dell'Amiga (`amiga/art/pixellab/dinoshark.png`, ADR 0042): un punto
dello sprite sono 4 unità, quindi un fotogramma da 48 × 32 punti è largo 192 unità e alto 128, con
i piedi al centro. Il corpo è uno solo; cambiano zampe, coda e pancia. Rilanciarlo dopo aver
cambiato il disegno: `python3 tools/dinoshark_frames.py`.
"""

import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "art" / "dinoshark"
CAP = ROOT / "assets" / "art" / "nightcap.svg"
ICON = ROOT / "web" / "icon.svg"

HEAD = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 192 128">\n'
NOTE = "  <!-- Generato da tools/dinoshark_frames.py: non modificarlo a mano. -->\n"

# I colori dello sprite, e i toni di mezzo che lo schermo moderno si può permettere.
INK = "#2b2c4a"
OUTLINE = 5.5

# Le sfumature hanno coordinate fisse nel disegno: palpebra e bocca, che sono disegni a parte,
# trovano sotto di sé proprio lo stesso colore.
DEFS = """  <defs>
    <linearGradient id="skin" gradientUnits="userSpaceOnUse" x1="120" y1="16" x2="104" y2="112">
      <stop offset="0" stop-color="#b9e4ea"/>
      <stop offset="0.45" stop-color="#98cad6"/>
      <stop offset="1" stop-color="#74aac6"/>
    </linearGradient>
    <linearGradient id="back" gradientUnits="userSpaceOnUse" x1="78" y1="22" x2="66" y2="82">
      <stop offset="0" stop-color="#4a74ae"/>
      <stop offset="0.6" stop-color="#345487"/>
      <stop offset="1" stop-color="#2d4778"/>
    </linearGradient>
    <linearGradient id="belly" gradientUnits="userSpaceOnUse" x1="166" y1="44" x2="122" y2="104">
      <stop offset="0" stop-color="#ffffff"/>
      <stop offset="0.6" stop-color="#f8f7fc"/>
      <stop offset="1" stop-color="#c9c6de"/>
    </linearGradient>
    <linearGradient id="far" gradientUnits="userSpaceOnUse" x1="0" y1="92" x2="0" y2="126">
      <stop offset="0" stop-color="#283f6c"/>
      <stop offset="1" stop-color="#40649c"/>
    </linearGradient>
    <linearGradient id="near" gradientUnits="userSpaceOnUse" x1="0" y1="90" x2="0" y2="126">
      <stop offset="0" stop-color="#7fb4cc" stop-opacity="0"/>
      <stop offset="0.24" stop-color="#84b9cf"/>
      <stop offset="1" stop-color="#a9d8e0"/>
    </linearGradient>
    <linearGradient id="tail" gradientUnits="userSpaceOnUse" x1="10" y1="60" x2="31" y2="70">
      <stop offset="0" stop-color="#b3dfe7"/>
      <stop offset="1" stop-color="#88bccf"/>
    </linearGradient>
    <radialGradient id="cheek" gradientUnits="userSpaceOnUse" cx="124" cy="66" r="11">
      <stop offset="0" stop-color="#e8619f" stop-opacity="0.95"/>
      <stop offset="0.55" stop-color="#d6599b" stop-opacity="0.75"/>
      <stop offset="1" stop-color="#d6599b" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="iris" gradientUnits="userSpaceOnUse" cx="133" cy="52" r="15">
      <stop offset="0" stop-color="#5b8fd6"/>
      <stop offset="0.5" stop-color="#2f4a86"/>
      <stop offset="1" stop-color="#1d1b36"/>
    </radialGradient>
    <radialGradient id="shine">
      <stop offset="0" stop-color="#ffffff" stop-opacity="0.75"/>
      <stop offset="1" stop-color="#ffffff" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="shade">
      <stop offset="0" stop-color="#274069" stop-opacity="0.5"/>
      <stop offset="1" stop-color="#274069" stop-opacity="0"/>
    </radialGradient>
  </defs>
"""

TAIL = "M50 64 C38 59 28 45 11 43 C14 55 22 64 23 76 C23 87 17 94 17 106 C30 106 39 99 50 92 Z"
FIN = "M66 66 C76 50 74 38 63 25 C82 22 98 27 112 36 L104 60 Z"

# Dove le placche della cresta poggiano sulla schiena, dalla coda alla testa: gli stessi numeri
# di `BACK` in `crates/dinoshark_game/src/view.rs`. Le prime due stanno dietro la pinna.
BACK = [(40, 62), (58, 63), (115, 25), (128, 20.5), (141, 19.5), (154, 22.5)]
TILTS = [-6, -22, -28, -11, 5, 22]
# I colori dell'arcobaleno della cresta, dalla coda alla testa.
CREST = ["#ff8e86", "#fc9e47", "#ffd84a", "#75d079", "#65bdff", "#d59bff"]


def body(breath):
    """La sagoma del corpo; `breath` abbassa la pancia quando si riempie d'aria."""
    low = 103 + breath
    return (
        "M34 60 C44 69 58 66 70 56 C84 44 94 36 106 29 C118 21 134 17 148 20.5 "
        "C163 24 179 33 180.5 46 C182 60 172 73 160 85 "
        f"C150 95 142 {low} 126 {low} L70 {low} C56 {low - 1} 50 97 44 91 C38 86 34 84 30 82 Z"
    )


def leg(x, dx, lift):
    """Una zampa corta: l'anca in `x`, il piede spostato di `dx` e alzato di `lift`."""
    f, b = x + dx, 124 - lift
    return (
        f"M{x - 15} 88 C{x - 15} 101 {f - 11:g} {b - 17:g} {f - 11:g} {b - 8:g} "
        f"Q{f - 11:g} {b:g} {f - 4:g} {b:g} H{f + 7:g} Q{f + 14.5:g} {b:g} {f + 13.5:g} {b - 7:g} "
        f"C{f + 11:g} {b - 16:g} {x + 14} 101 {x + 14} 88 Z"
    )


def nails(x, dx, lift, color):
    """Le tre unghie del piede."""
    f, b = x + dx, 124 - lift
    return "".join(
        f'<path d="M{f + at:g} {b + 0.3:g} q.4 -5 3 -5 q2.8 0 2.6 5 Z"/>' for at in (-4, 1.8, 7.4)
    ).join((f'<g fill="{color}" stroke="{INK}" stroke-width="1.3">', "</g>"))


# Le anche: (x) delle zampe lontane e vicine, dietro e davanti.
REAR_FAR, FRONT_FAR, REAR_NEAR, FRONT_NEAR = 86, 137, 65, 109

EYE = f"""  <ellipse cx="131.5" cy="45" rx="13.5" ry="14" fill="#ffffff"/>
  <ellipse cx="133" cy="44" rx="12" ry="13" fill="url(#iris)" stroke="{INK}" stroke-width="2.5"/>
  <ellipse cx="133.5" cy="45" rx="6.5" ry="7.5" fill="#14122a"/>
  <path d="M125 50 Q132 58 141 50" fill="none" stroke="#9cc8f5" stroke-width="2" stroke-linecap="round" opacity="0.7"/>
  <circle cx="137.5" cy="38.5" r="4.2" fill="#ffffff"/>
  <circle cx="128.5" cy="50" r="2" fill="#ffffff" opacity="0.9"/>
  <path d="M121 40 Q124 30.5 133.5 30.5 Q142.5 31 145 40" fill="none" stroke="{INK}" stroke-width="3" stroke-linecap="round"/>
"""


def frame(far, near, tail, breath=0):
    """`far` e `near`: (spostamento, sollevamento) delle zampe [dietro, davanti] di ogni lato."""
    shape = body(breath)
    turn = f'transform="rotate({tail:g} 46 78)"'
    far_legs = [(REAR_FAR, *far[0]), (FRONT_FAR, *far[1])]
    near_legs = [(REAR_NEAR, *near[0]), (FRONT_NEAR, *near[1])]
    out = [HEAD, NOTE, DEFS]
    out.append(f'  <clipPath id="inside"><path d="{shape}"/></clipPath>\n')
    out.append(f'  <clipPath id="fin"><path d="{FIN}"/></clipPath>\n')
    out.append(f'  <clipPath id="fluke"><path d="{TAIL}"/></clipPath>\n')
    # Le zampe lontane, in ombra.
    for one in far_legs:
        out.append(
            f'  <path d="{leg(*one)}" fill="url(#far)" stroke="{INK}" stroke-width="{OUTLINE}" '
            f'stroke-linejoin="round"/>\n  {nails(*one, "#a9b4d6")}\n'
        )
    # La pinna, con i raggi e la luce sul bordo davanti.
    out.append(
        f'  <path d="{FIN}" fill="url(#back)" stroke="{INK}" stroke-width="{OUTLINE}" stroke-linejoin="round"/>\n'
        '  <g clip-path="url(#fin)" fill="none" stroke-linecap="round">\n'
        '    <path d="M72 29 Q83 38 83 54 M81 28.5 Q92 36 93 48" stroke="#25396a" stroke-width="2" opacity="0.6"/>\n'
        '    <path d="M68 28 C84 26 97 30 110 38" stroke="#8fb6e4" stroke-width="3.5" opacity="0.8"/>\n'
        "  </g>\n"
    )
    # Il contorno di coda, corpo e zampe vicine insieme: tra un pezzo e l'altro non resta la riga.
    out.append(
        f'  <g fill="{INK}" stroke="{INK}" stroke-width="{OUTLINE}" stroke-linejoin="round">\n'
        f'    <path d="{TAIL}" {turn}/>\n    <path d="{shape}"/>\n'
        + "".join(f'    <path d="{leg(*one)}"/>\n' for one in near_legs)
        + "  </g>\n"
    )
    # La coda, con la punta di sotto più scura e i raggi.
    out.append(
        f"  <g {turn}>\n"
        f'    <path d="{TAIL}" fill="url(#tail)"/>\n'
        '    <g clip-path="url(#fluke)" fill="none" stroke-linecap="round">\n'
        '      <path d="M14 110 C14 94 22 86 23 72 C28 84 36 88 54 92 L44 112 Z" fill="#345487" opacity="0.85"/>\n'
        '      <path d="M20 49 Q30 58 34 68 M22 100 Q28 92 32 86" stroke="#5f93b4" stroke-width="2" opacity="0.7"/>\n'
        '      <path d="M13 45 C27 47 37 60 47 66" stroke="#e4f7f8" stroke-width="3" opacity="0.8"/>\n'
        "    </g>\n  </g>\n"
    )
    # Il corpo: pelle, dorso scuro a due toni con le macchie, pancia chiara, ombre e luci.
    out.append(
        f'  <path d="{shape}" fill="url(#skin)"/>\n'
        '  <g clip-path="url(#inside)">\n'
        '    <path d="M34 56 C44 80 70 86 88 75 C102 66 97 52 114 40 L122 10 H60 Z" fill="#5f90b8" opacity="0.7"/>\n'
        '    <path d="M38 56 C48 76 66 79 82 70 C95 62 90 48 106 38 L112 10 H60 Z" fill="url(#back)"/>\n'
        '    <g fill="#a9cdea" opacity="0.55">\n'
        '      <circle cx="58" cy="70.5" r="1.8"/><circle cx="68" cy="66" r="2.3"/><circle cx="77" cy="62" r="1.7"/>\n'
        '      <circle cx="79" cy="53" r="2.4"/><circle cx="88" cy="50" r="1.8"/><circle cx="69" cy="73" r="1.3"/>\n'
        '      <circle cx="93" cy="42" r="2"/><circle cx="50" cy="73" r="1.3"/>\n'
        "    </g>\n"
        '    <g fill="#5a94b5" opacity="0.5">\n'
        '      <circle cx="96" cy="80" r="1.8"/><circle cx="88" cy="86" r="1.4"/><circle cx="76" cy="87" r="1.8"/>\n'
        '      <circle cx="112" cy="37" r="1.6"/><circle cx="119" cy="31" r="1.3"/><circle cx="154" cy="35" r="1.5"/>\n'
        '      <circle cx="161" cy="38" r="1.2"/><circle cx="150" cy="30" r="1.2"/>\n'
        "    </g>\n"
        '    <path d="M190 38 C172 42 160 48 150 55 C139 62 132 71 132 84 C132 93 122 97 110 97 L56 98 V114 H190 Z" fill="url(#belly)"/>\n'
        '    <path d="M186 41 C171 44 160 50 151 56 C140 63 134 71 134 84" fill="none" stroke="#dff2f4" stroke-width="3" opacity="0.8"/>\n'
        '    <path d="M181 50 C181 62 171 74 159 86 C149 96 142 102 126 102" fill="none" stroke="#8e7da1" stroke-width="6" opacity="0.35"/>\n'
        f'    <ellipse cx="86" cy="{104 + breath}" rx="50" ry="10" fill="url(#shade)"/>\n'
        '    <ellipse cx="146" cy="27" rx="24" ry="8" fill="url(#shine)" transform="rotate(10 146 27)"/>\n'
        '    <path d="M112 29.5 C122 23.5 136 21.5 147 24 C158 27 168 32 174 38.5" fill="none" stroke="#f1fcfd" stroke-width="2.6" stroke-linecap="round" opacity="0.85"/>\n'
        "  </g>\n"
    )
    # Le zampe vicine, che nascono dal fianco senza riga: solo una piega davanti e dietro.
    for x, dx, lift in near_legs:
        f, b = x + dx, 124 - lift
        out.append(
            f'  <path d="{leg(x, dx, lift)}" fill="url(#near)"/>\n'
            f'  <path d="M{x - 15} 90 C{x - 15} 101 {f - 11:g} {b - 17:g} {f - 9.5:g} {b - 6:g}" fill="none" '
            f'stroke="#e2f6f8" stroke-width="2.2" stroke-linecap="round" opacity="0.75"/>\n'
            f'  <path d="M{x + 12.5} 94 C{x + 12} 103 {f + 9.5:g} {b - 16:g} {f + 11:g} {b - 7:g}" fill="none" '
            f'stroke="#4f86a8" stroke-width="3" stroke-linecap="round" opacity="0.6"/>\n'
            f'  <path d="M{x + 14.5} 101 Q{x + 14.5} 91 {x + 9.5} 85" fill="none" stroke="{INK}" '
            f'stroke-width="2.6" stroke-linecap="round" opacity="0.85"/>\n'
            f"  {nails(x, dx, lift, '#fdf6e6')}\n"
        )
    # Il muso: branchie, guancia, narice, bocca e occhio.
    out.append(
        '  <g fill="none" stroke-linecap="round">\n'
        '    <path d="M97.5 60 Q93.5 67 97.5 74 M105 57 Q101 65 105 74 M112.5 58 Q109 65 112.5 72" stroke="#d6f0f3" stroke-width="2.2" opacity="0.7"/>\n'
        f'    <path d="M96 60 Q92 67 96 74 M103.5 57 Q99.5 65 103.5 74 M111 58 Q107.5 65 111 72" stroke="{INK}" stroke-width="2.8"/>\n'
        "  </g>\n"
        '  <ellipse cx="124" cy="66" rx="11" ry="8.5" fill="url(#cheek)"/>\n'
        '  <path d="M119 64 l2 -3 M124 65 l2 -3" stroke="#ffd9ea" stroke-width="1.6" stroke-linecap="round" opacity="0.8"/>\n'
        '  <ellipse cx="171" cy="48" rx="2.3" ry="1.6" fill="#345487" transform="rotate(25 171 48)"/>\n'
        f'  <path d="M146.5 63 Q148 65 150 66.5 Q160 73.5 169 64 M168 61.5 Q170 63 171 65" fill="none" stroke="{INK}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>\n'
    )
    out.append(EYE)
    out.append("</svg>\n")
    return "".join(out)


STILL = (0, 0)
# Il passo: quanto va avanti e indietro il piede, e quanto si alza.
REACH, LIFT = 13, 8
STEPS = 8


def foot(phase):
    """Il piede in un punto del ciclo: metà a terra, spinto indietro, e metà in aria, in avanti."""
    phase %= 1
    if phase < 0.5:
        return (REACH * (1 - 4 * phase), 0)
    swing = (phase - 0.5) * 2
    return (-REACH * math.cos(math.pi * swing), LIFT * math.sin(math.pi * swing))


def walk(index):
    """Camminata a coppie diagonali: dietro vicina con davanti lontana, e le altre due."""
    phase = index / STEPS
    first, second = foot(phase), foot(phase + 0.5)
    return frame((second, first), (first, second), 5 * math.cos(math.tau * phase))


FRAMES = {
    "stand": frame((STILL, STILL), (STILL, STILL), 0),
    "breathe": frame((STILL, STILL), (STILL, STILL), 6, 2),
    **{f"walk_{index}": walk(index) for index in range(STEPS)},
    "jump": frame(((-13, 9), (-9, 9)), ((-14, 7), (-10, 7)), -14),
    "fall": frame(((4, 0), (8, 0)), ((3, 0), (7, 0)), 12),
}

BLINK = (
    HEAD + NOTE + DEFS + '  <ellipse cx="132.3" cy="44.5" rx="16.5" ry="17" fill="url(#skin)"/>\n'
    '  <ellipse cx="133" cy="37" rx="12" ry="7" fill="url(#shine)" opacity="0.4"/>\n'
    f'  <path d="M120 45 Q132.5 56 145 45" fill="none" stroke="{INK}" stroke-width="3.6" stroke-linecap="round"/>\n'
    f'  <path d="M121 48 l-3.5 2.5 M126 51.5 l-2 3.5" fill="none" stroke="{INK}" stroke-width="2.4" stroke-linecap="round"/>\n'
    "</svg>\n"
)
GNAM = (
    HEAD + NOTE + DEFS + '  <ellipse cx="159" cy="66" rx="14.5" ry="7" fill="url(#belly)"/>\n'
    '  <clipPath id="mouth"><path d="M146 61 Q158 67 171 60 Q173 82 158 83 Q145 82 146 61 Z"/></clipPath>\n'
    '  <g clip-path="url(#mouth)">\n'
    '    <rect x="140" y="55" width="36" height="32" fill="#4a1838"/>\n'
    '    <ellipse cx="158" cy="81" rx="9" ry="7" fill="#e8619f"/>\n'
    '    <ellipse cx="156" cy="78" rx="4" ry="2" fill="#ffb3d3" opacity="0.8"/>\n'
    '    <path d="M147 60 l3.5 7 3.5 -5.5 3.5 6.5 3.5 -6.5 3.5 5.5 3.5 -8 Z" fill="#ffffff"/>\n'
    "  </g>\n"
    f'  <path d="M146 61 Q158 67 171 60 Q173 82 158 83 Q145 82 146 61 Z" fill="none" stroke="{INK}" stroke-width="3" stroke-linejoin="round"/>\n'
    "</svg>\n"
)
# La cuffia sporge sopra la testa: il suo disegno è più alto di 32 unità, con lo stesso fondo.
NIGHTCAP = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -32 192 160">\n'
    "  <!-- La cuffia da notte, da sovrapporre al dinoshark: la punta ricade all'indietro. Generata\n"
    "       da tools/dinoshark_frames.py: non modificarla a mano. -->\n"
    '  <defs>\n    <linearGradient id="cloth" x1="0" y1="0" x2="0.3" y2="1">\n'
    '      <stop offset="0" stop-color="#b3c0fa"/>\n      <stop offset="1" stop-color="#7385d6"/>\n'
    "    </linearGradient>\n"
    '    <linearGradient id="fur" x1="0" y1="0" x2="0" y2="1">\n'
    '      <stop offset="0" stop-color="#ffffff"/>\n      <stop offset="1" stop-color="#d3d6ef"/>\n'
    "    </linearGradient>\n  </defs>\n"
    f'  <g stroke="{INK}" stroke-width="4.5" stroke-linejoin="round" stroke-linecap="round">\n'
    '    <path d="M164 26 C162 2 148 -23 122 -24 C100 -24 84 -10 78 10 C88 0 98 -3 104 2 C110 8 110 18 112 30 Z" fill="url(#cloth)"/>\n'
    '    <path d="M111 23 C128 13.5 150 13.5 167 23 Q171.5 26.5 168.5 31 Q165 34.5 160.5 32.5 C147 25.5 131 25.5 117 33 Q112 35 109.5 31 Q108 26 111 23 Z" fill="url(#fur)"/>\n'
    '    <circle cx="77" cy="14" r="8.5" fill="url(#fur)"/>\n'
    "  </g>\n"
    '  <path d="M93 -9 C102 -17 114 -20 126 -18" fill="none" stroke="#e3e9ff" stroke-width="2.6" stroke-linecap="round" opacity="0.8"/>\n'
    '  <path d="M118 -2 C122 4 122 10 121 14" fill="none" stroke="#5566b8" stroke-width="2.2" stroke-linecap="round" opacity="0.6"/>\n'
    '  <g fill="#ffe27a">\n'
    '    <path d="M137 -9 l2 4.5 4.8 .6 -3.5 3.3 .9 4.7 -4.2 -2.4 -4.2 2.4 .9 -4.7 -3.5 -3.3 4.8 -.6 Z"/>\n'
    '    <circle cx="117" cy="-10" r="2"/><circle cx="152" cy="8" r="2"/><circle cx="130" cy="9" r="1.7"/><circle cx="101" cy="-6" r="1.6"/>\n'
    "  </g>\n</svg>\n"
)


def crest():
    """Le placche accese sulla schiena, per l'icona."""
    return "".join(
        f'    <path d="M{x - 8} {y + 4} Q{x - 9} {y - 11} {x} {y - 21} Q{x + 9} {y - 11} {x + 8} {y + 4} Z" '
        f'fill="{color}" stroke="{INK}" stroke-width="3.5" stroke-linejoin="round" '
        f'transform="rotate({tilt} {x} {y})"/>\n'
        for (x, y), tilt, color in zip(BACK, TILTS, CREST)
    )


def icon():
    """Il dinoshark in piedi su sabbia e cielo, con margine per le maschere dei sistemi (cerchio
    su Android, angoli arrotondati su iOS)."""
    dinoshark = FRAMES["stand"].removeprefix(HEAD + NOTE).removesuffix("</svg>\n")
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">\n'
        "  <!-- Generata da tools/dinoshark_frames.py: non modificarla a mano. -->\n"
        "  <defs>\n"
        '    <linearGradient id="sky" x1="0" x2="0" y1="0" y2="1">\n'
        '      <stop offset="0" stop-color="#7fb6e6"/>\n'
        '      <stop offset="0.65" stop-color="#f3d3e4"/>\n'
        '      <stop offset="1" stop-color="#ffd9a8"/>\n'
        "    </linearGradient>\n"
        "  </defs>\n"
        '  <rect width="512" height="512" fill="url(#sky)"/>\n'
        '  <path d="M0 380 Q256 340 512 380 V512 H0 Z" fill="#f0cf92"/>\n'
        '  <g transform="translate(256 392) scale(2.1) translate(-96 -128)">\n'
        + crest()
        + dinoshark
        + "  </g>\n</svg>\n"
    )


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for name, svg in {**FRAMES, "blink": BLINK, "gnam": GNAM}.items():
        (OUT / f"{name}.svg").write_text(svg)
    CAP.write_text(NIGHTCAP)
    ICON.parent.mkdir(parents=True, exist_ok=True)
    ICON.write_text(icon())
    print(f"{len(FRAMES) + 2} disegni in {OUT}, la cuffia in {CAP}, l'icona in {ICON}")
