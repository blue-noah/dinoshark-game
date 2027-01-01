#!/usr/bin/env python3
"""Sceglie dove vanno le funzioni di una ROM, prima del linker. Viene da HiraHira (msx/tools/place.py).

    place.py <in.o> <out.o> [modulo...]

Lo Z80 vede in pagina 2 un banco della ROM alla volta. Il codice che gira di rado, quello dei `modulo` di
dinoshark_msx o di una loro funzione, `modulo.funzione`, va nel banco lontano: `far_call` (start.s) lo
mette in pagina 2 al posto dell'altro codice. Mentre è lì può chiamare solo ciò che si vede sempre, in
pagina 1: perciò tutto quello che raggiunge, le routine dell'interruzione e le loro costanti vanno per
primi nell'oggetto, e il resto del codice dopo. Ciò che raggiunge solo il codice lontano va con lui.

Un oggetto ha una sezione per funzione: elf2rel le mette in _CODE nel loro ordine, e quelle con un nome in
.data in _DATA, che il Makefile collega nel banco lontano. Stampa i byte di ogni parte ed esce con 1 se
l'altro codice raggiunge quello lontano senza `far_call`, o se ciò che deve stare in pagina 1 è troppo.
"""

import struct
import sys

SECTION, SYMBOL, RELA = "<10I", "<IIIBBH", "<IIi"
PROGBITS, SYMTAB, RELOCATIONS = 1, 2, 4
WRITE, ALLOC, EXEC = 1, 2, 4
GLOBAL, FUNCTION = 1, 2
# La pagina 1 ha 16 KB; prima dell'oggetto ci sono l'assembly e l'aritmetica, meno di 2 KB.
IN_SIGHT = 14 * 1024


def main():
    source, target, *modules = sys.argv[1:]
    data = bytearray(open(source, "rb").read())
    table = struct.unpack_from("<I", data, 32)[0]
    size, count, names_at = struct.unpack_from("<HHH", data, 46)
    sections = [list(struct.unpack_from(SECTION, data, table + at * size)) for at in range(count)]

    def text(strings, at):
        start = sections[strings][4] + at
        return data[start : data.index(0, start)].decode()

    names = [text(names_at, section[0]) for section in sections]
    symtab = next(section for section in sections if section[1] == SYMTAB)
    symbols = [
        list(struct.unpack_from(SYMBOL, data, symtab[4] + at)) for at in range(0, symtab[5], 16)
    ]

    # Ciò che ogni sezione raggiunge: le altre sezioni, e i nomi che non stanno in nessuna.
    reaches = {at: set() for at in range(count)}
    outside = {at: set() for at in range(count)}
    for section in sections:
        if section[1] != RELOCATIONS:
            continue
        for at in range(section[4], section[4] + section[5], 12):
            symbol = symbols[struct.unpack_from(RELA, data, at)[1] >> 8]
            if symbol[5]:
                reaches[section[7]].add(symbol[5])
            else:
                outside[section[7]].add(text(symtab[6], symbol[0]))

    placed = [at for at in range(count) if sections[at][1] == PROGBITS and sections[at][2] & ALLOC]

    def of(module, at):
        module, *function = module.split(".")
        return (
            f"{len(module)}{module}" in names[at]
            and "13dinoshark_msx" in names[at]
            and names[at].endswith("".join(f"{len(part)}{part}" for part in function))
            and sections[at][2] & EXEC
        )

    far = {at for at in placed for module in modules if of(module, at)}
    # Con il codice lontano va ciò che si raggiunge solo da lui: non dagli ingressi della ROM, le funzioni
    # globali che chiamano l'assembly e il BIOS, senza passare da `far_call`.
    def reached(start, closed):
        seen, waiting = set(), list(start)
        while waiting:
            at = waiting.pop()
            if at in placed and at not in seen and at not in closed:
                seen.add(at)
                waiting += reaches[at]
        return seen

    entries = {symbol[5] for symbol in symbols if symbol[3] >> 4 == GLOBAL and symbol[3] & 15 == FUNCTION}
    elsewhere = reached(entries - far, far)
    far |= {at for at in reached(far, ()) - elsewhere if not sections[at][2] & WRITE}
    near = set()
    waiting = [at for at in placed if of("vdp", at)] if far else []
    waiting += [other for at in far for other in reaches[at]]
    while waiting:
        at = waiting.pop()
        if at in placed and at not in far and at not in near:
            near.add(at)
            waiting += reaches[at]

    wrong = [
        f"{names[at]} raggiunge {names[other]}, nel banco lontano, senza far_call"
        for at in placed
        if at not in far and "_far_call" not in outside[at]
        for other in reaches[at] & far
    ]
    total = lambda part: sum(sections[at][5] for at in part)
    if total(near) > IN_SIGHT:
        wrong.append(f"{total(near)} byte da tenere in pagina 1, più di {IN_SIGHT}")
    if wrong:
        sys.exit("\n".join(wrong))

    # Le sezioni lontane prendono un nome nuovo, in fondo a una tabella dei nomi più lunga.
    strings = sections[names_at]
    table_of_names = data[strings[4] : strings[4] + strings[5]]
    for at in far:
        sections[at][0] = len(table_of_names)
        sections[at][2] = WRITE | ALLOC
        table_of_names += f".data.{at}\0".encode()
    strings[4], strings[5] = len(data), len(table_of_names)
    data += table_of_names

    # Prima le sezioni vicine; il resto tiene il suo posto, e ogni numero il suo significato.
    rest = [at for at in range(1, count) if at not in near]
    order = [0, *sorted(near), *rest]
    new = {old: at for at, old in enumerate(order)}
    for at, symbol in enumerate(symbols):
        if symbol[5] < 0xFF00:
            symbol[5] = new[symbol[5]]
        struct.pack_into(SYMBOL, data, symtab[4] + at * 16, *symbol)
    for section in sections:
        section[6] = new.get(section[6], section[6])
        if section[1] == RELOCATIONS:
            section[7] = new[section[7]]
    data += bytes(-len(data) % 4)
    struct.pack_into("<I", data, 32, len(data))
    struct.pack_into("<H", data, 50, new[names_at])
    for old in order:
        data += struct.pack(SECTION, *sections[old])
    open(target, "wb").write(data)

    print(f"sempre in vista {total(near)} byte, lontano {total(far)}, il resto {total(set(placed) - near - far)}")


main()
