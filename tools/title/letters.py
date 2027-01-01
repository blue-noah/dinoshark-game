"""Le lettere: ognuna è lo scheletro di un tratto grosso e tondo, vestito a strati come nel titolo di
PixelLab: alone, inchiostro, spessore, corpo a due toni, filo di luce e riflesso bianco.

Alone, inchiostro e corpo sono tre disegni: la scena mette prima tutti gli aloni, poi tutto
l'inchiostro, poi i corpi. Così il contorno del titolo è uno solo, e nessuna lettera copre la vicina."""

from beach.kit import Sheet, num, stroke

# Lo scheletro, alto 76 unità e disegnato da (0, 0), quanto è largo e i suoi riflessi.
SHAPES = {
    "D": ("M0 0V76H15C60 76 60 0 15 0Z", 49, "M-6 9V2Q-5 -5 2 -6"),
    "I": ("M0 0V76", 0, "M-6 12V2Q-5 -5 1 -6"),
    "N": ("M0 76V0L43 76V0", 43, "M-6 12V2Q-5 -5 1 -6 M37 8V1"),
    "O": ("M27 0C63 0 63 76 27 76C-9 76 -9 0 27 0Z", 54, "M1 20Q5 1 20 -5"),
    "S": ("M45 14C38 -6 3 -5 3 19C3 40 47 35 47 57C47 82 7 83 0 63", 48, "M-2 20Q-1 3 14 -4"),
    "H": ("M0 0V76M43 0V76M0 38H43", 43, "M-6 12V2Q-5 -5 1 -6 M37 8V1"),
    "A": ("M0 76L28 0L56 76M10 55H46", 56, "M14 20L21 0Q24 -6 29 -6"),
    "R": ("M0 76V0H20C54 0 54 41 20 41H0M22 41L46 76", 46, "M-6 12V2Q-5 -5 2 -6H14"),
    "K": ("M0 0V76M43 0L3 43M15 32L45 76", 45, "M-6 12V2Q-5 -5 1 -6 M33 4L39 -3"),
    "T": ("M0 0H50M25 0V76", 50, "M-5 2Q-3 -6 4 -6H16"),
    "Y": ("M0 0L24 38L48 0M24 38V76", 48, "M-6 3Q-6 -5 1 -6"),
    "L": ("M0 0V76H38", 38, "M-6 12V2Q-5 -5 1 -6"),
    "E": ("M40 0H0V76H40M0 38H31", 40, "M-6 12V2Q-5 -5 2 -6H12"),
    "M": ("M0 76V0L29 46L58 0V76", 58, "M-6 12V2Q-5 -5 1 -6"),
    "Q": ("M27 0C63 0 63 76 27 76C-9 76 -9 0 27 0ZM34 54L54 80", 56, ""),
    "U": ("M0 0V50C0 85 45 85 45 50V0", 45, ""),
    "?": ("M2 18C4 -7 46 -7 46 18C46 38 24 34 24 52M24 75V76", 46, ""),
}
# I buchi delle lettere: li riempie l'inchiostro, perché dentro non resti una scheggia di alone.
HOLES = {
    "D": "M0 0V76H15C60 76 60 0 15 0Z",
    "O": "M27 0C63 0 63 76 27 76C-9 76 -9 0 27 0Z",
    "A": "M28 6L12 54H44Z",
    "R": "M0 0H20C54 0 54 41 20 41H0Z",
}
INK = "#2a0a4e"
HALO = "#b55fe6"
# Per ogni colore: chiaro in cima, pieno, pieno sotto la metà, scuro in fondo, spessore, filo di luce.
RED = ("#ff6b72", "#f23c4c", "#cf2648", "#b01e46", "#7c1240", "#ff929a")
ORANGE = ("#ffb04a", "#f98d2b", "#ee6c20", "#d9531c", "#a83414", "#ffc879")
YELLOW = ("#fff27a", "#ffe23e", "#ffc02c", "#f9a223", "#d46a16", "#fff8b4")
GREEN = ("#a5ea62", "#74d14a", "#46b850", "#2f9f52", "#187048", "#c9f88c")
BLUE = ("#62d3dc", "#35b0c8", "#267fb4", "#2168a4", "#174684", "#90eef0")
PURPLE = ("#b07be8", "#9354d2", "#7238b4", "#5e2c9e", "#421a7c", "#cfa2fb")
PINK = ("#ff7f8e", "#f94c68", "#d92a5a", "#b61f52", "#801548", "#ffacb6")
GOLD = ("#fff06a", "#ffd21e", "#ff9a14", "#ff7e12", "#c23c3a", "#fff5a8")
LOGO = list(zip("DINOSHARK", (RED, ORANGE, YELLOW, GREEN, BLUE, PURPLE, PINK, ORANGE, YELLOW)))
BODY = 27
# Il margine intorno allo scheletro, per alone e spessore.
PAD = 28


def ink(letter):
    """L'inchiostro intorno a una lettera e sotto il suo spessore, buchi compresi."""
    hole = f'<path d="{HOLES[letter]}" fill="{INK}"/>' if letter in HOLES else ""
    edge = stroke(SHAPES[letter][0], INK, BODY + 15)
    return f'{edge}<g transform="translate(0 7)">{edge}</g>{hole}'


def halo(letter):
    """L'alone intorno all'inchiostro."""
    edge = stroke(SHAPES[letter][0], HALO, BODY + 22)
    return f'{edge}<g transform="translate(0 7)">{edge}</g>'


def body(sheet, letter, tones):
    """Il corpo di una lettera del titolo, con il suo spessore."""
    light, full, low, dark, side, rim = tones
    d, _, shine = SHAPES[letter]
    paint = sheet.linear(-14, 92, (0, light), (0.2, full), (0.5, full), (0.56, low), (0.82, low), (1, dark))
    parts = [
        f'<g transform="translate(0 5)">{stroke(d, side, BODY)}</g>',
        stroke(d, dark, BODY),
        stroke(d, rim, BODY - 3.4),
        stroke(d, paint, BODY - 7),
        stroke(shine, "#ffffff", 5.4, 0.95),
    ]
    return "".join(parts)


def letter(char, tones, layer):
    """Uno strato di una lettera: `halo`, `ink` o `body`. Tutti e tre hanno lo stesso foglio."""

    def draw(note):
        width = SHAPES[char][1] + 2 * PAD
        sheet = Sheet((0, 0, width, 76 + 2 * PAD + 6), note)
        drawn = {"halo": lambda: halo(char), "ink": lambda: ink(char), "body": lambda: body(sheet, char, tones)}
        sheet.add(f'<g transform="translate({PAD} {PAD})">{drawn[layer]()}</g>')
        return sheet

    return draw


def start(note):
    """START, tutto insieme: le lettere si toccano e ballano un po'."""
    gap, hops = 34, (3, 0, 4, 0, 3)
    width = sum(SHAPES[char][1] for char in "START") + gap * 4 + 2 * PAD
    sheet = Sheet((0, 0, width, 76 + 2 * PAD + 10), note)
    # Prima tutto l'inchiostro, poi i corpi: nessuna lettera copre la vicina.
    x, places = PAD, []
    for char, hop in zip("START", hops):
        places.append((char, x, PAD + hop))
        x += SHAPES[char][1] + gap
    for layer in (halo, ink):
        for char, left, top in places:
            sheet.add(f'<g transform="translate({num(left)} {num(top)})">{layer(char)}</g>')
    for char, left, top in places:
        light, full, low, dark, side, rim = GOLD
        d, _, shine = SHAPES[char]
        paint = sheet.linear(-14, 92, (0, light), (0.2, full), (0.48, full), (0.56, low), (0.82, low), (1, dark))
        sheet.add(f'<g transform="translate({num(left)} {num(top)})"><g transform="translate(0 5)">'
                  f"{stroke(d, side, BODY)}</g>{stroke(d, '#e0601c', BODY)}{stroke(d, rim, BODY - 3.4)}"
                  f"{stroke(d, paint, BODY - 7)}{stroke(shine, '#ffffff', 5.4, 0.95)}</g>")
    return sheet


def word(text, key=None):
    """Una parola piccola per chi sa leggere: crema con il bordo scuro. Con `key` davanti c'è il tasto."""

    def draw(note):
        gap, body = 27, 17
        start = 110 if key else 0
        width = start + sum(SHAPES[char][1] for char in text) + gap * (len(text) - 1) + 44
        sheet = Sheet((0, 0, width, 122), note)
        cream = sheet.linear(-8, 84, (0, "#ffffff"), (0.55, "#fff3d6"), (1, "#ffd99a"))
        x, places = start + 22, []
        for char in text:
            places.append((SHAPES[char][0], x))
            x += SHAPES[char][1] + gap
        for down in (5, 0):
            for d, left in places:
                sheet.add(f'<g transform="translate({num(left)} {22 + down})">{stroke(d, INK, body + 16)}</g>')
        for d, left in places:
            sheet.add(f'<g transform="translate({num(left)} 22)">{stroke(d, cream, body)}</g>')
        if key:
            d, wide, _ = SHAPES[key]
            left = num(53 - wide * 0.3)
            sheet.add(f'<rect x="4" y="13" width="98" height="103" rx="26" fill="{INK}"/>',
                      f'<rect x="12" y="21" width="82" height="78" rx="19" fill="{cream}"/>',
                      f'<g transform="translate({left} 37) scale(0.6)">{stroke(d, INK, 20)}</g>')
        return sheet

    return draw


def arrow(note):
    """La freccia a sinistra: una pallina d'oro con la punta, come un pulsante da toccare."""
    sheet = Sheet((0, 0, 96, 96), note)
    gold = sheet.linear(8, 88, (0, "#fff06a"), (0.5, "#ffc21e"), (1, "#ff8a14"))
    sheet.add('<circle cx="48" cy="51" r="42" fill="#2a0a4e"/><circle cx="48" cy="48" r="42" fill="#2a0a4e"/>',
              f'<circle cx="48" cy="47" r="35" fill="{gold}"/>',
              stroke("M22 40Q28 20 50 17", "#ffffff", 4.5, 0.85),
              stroke("M56 30L38 48L56 66", "#2a0a4e", 11))
    return sheet


def speaker(on):
    """L'altoparlante: con le onde se suona, con una croce se tace."""

    def draw(note):
        sheet = Sheet((0, 0, 128, 128), note)
        sky = sheet.linear(8, 120, (0, "#8fe3f0"), (0.5, "#45b4dc"), (1, "#2c79bd"))
        off = sheet.linear(8, 120, (0, "#d9d4e4"), (0.5, "#a9a2bf"), (1, "#7d7599"))
        sheet.add('<circle cx="64" cy="67" r="57" fill="#2a0a4e"/><circle cx="64" cy="63" r="57" fill="#2a0a4e"/>',
                  f'<circle cx="64" cy="62" r="49" fill="{sky if on else off}"/>',
                  stroke("M28 50Q36 24 66 20", "#ffffff", 5, 0.8))
        cone = "M34 53H46L64 38V88L46 73H34Z"
        sheet.add(stroke(cone, "#2a0a4e", 13), f'<path d="{cone}" fill="#fff6e2" stroke="#fff6e2" '
                  'stroke-width="4" stroke-linejoin="round"/>')
        waves = "M76 51Q83 63 76 75M87 42Q99 63 87 84" if on else "M78 53L96 73M96 53L78 73"
        sheet.add(stroke(waves, "#2a0a4e", 14), stroke(waves, "#ffe23e" if on else "#ff5c66", 6.5))
        return sheet

    return draw


def rainbow(note):
    """L'arcobaleno dietro al titolo: sei fasce con la luce sopra e i bordi che si sciolgono."""
    sheet = Sheet((0, 0, 960, 270), note)
    bands = [("#ff4f5e", "#ff8a86"), ("#ff9632", "#ffc06a"), ("#ffe53c", "#fff79a"), ("#7ddc4e", "#b6f58a"),
             ("#36aee6", "#86dcff"), ("#8350d8", "#b98cf8")]
    for index, (color, light) in enumerate(bands):
        drop = 18 + index * 23
        arc = f"M{20 + index * 15} 300Q480 {num(2 * drop - 246)} {940 - index * 15} 300"
        sheet.add(stroke(arc, color, 25), f'<g transform="translate(0 -7)">{stroke(arc, light, 4, 0.8)}</g>',
                  f'<g transform="translate(0 9)">{stroke(arc, INK, 4, 0.12)}</g>')
    return sheet
