#!/usr/bin/env python3
"""Gli indirizzi delle funzioni Rust in una ROM: il linker di SDCC ne elenca solo le globali.

    symbols.py <rust.o> <rom.map>

Stampa una riga per funzione, indirizzo e nome. elf2rel mette le sezioni del codice una dopo l'altra, nel
loro ordine: basta sapere dove sta `main`.
"""

import re
import struct
import sys

PROGBITS, SYMTAB = 1, 2
EXEC_OR_DATA, WRITE = 2, 1


def main() -> None:
    data = open(sys.argv[1], "rb").read()
    table = struct.unpack_from("<I", data, 32)[0]
    size, count, names_at = struct.unpack_from("<HHH", data, 46)
    sections = [struct.unpack_from("<10I", data, table + at * size) for at in range(count)]

    def text(strings: int, at: int) -> str:
        start = sections[strings][4] + at
        return data[start : data.index(0, start)].decode()

    offsets, here = {}, 0
    for at, section in enumerate(sections):
        if section[1] == PROGBITS and section[2] & EXEC_OR_DATA and not section[2] & WRITE:
            offsets[at] = here
            here += section[5]
    symtab = next(section for section in sections if section[1] == SYMTAB)
    found = {}
    for at in range(symtab[4], symtab[4] + symtab[5], 16):
        name, value, _, info, _, where = struct.unpack_from("<IIIBBH", data, at)
        if where in offsets and info & 15 == 2:
            found[text(symtab[6], name)] = offsets[where] + value
    linked = {}
    for line in open(sys.argv[2]):
        if match := re.match(r" +([0-9A-F]{8}) +(\S+)", line):
            linked[match[2]] = int(match[1], 16)
    base = linked["_main"] - found["_main" if "_main" in found else "main"]
    for name, offset in found.items():
        linked[name] = base + offset
    for name, address in sorted(linked.items(), key=lambda pair: pair[1]):
        print(f"{address:08X} {name}")


main()
