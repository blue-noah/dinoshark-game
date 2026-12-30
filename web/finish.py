#!/usr/bin/env python3
"""L'ultimo passo della build web (ADR 0059): trunk lo lancia sulla cartella della build.

Mette nel nome di ogni disegno e livello un'impronta del suo contenuto, scrive nella pagina la tabella
dei nomi, e in `_headers` le impronte degli script della pagina.
"""

import base64
import hashlib
import json
import os
import re
import sys
from pathlib import Path

NAMES = "/* NOMI */ {}"
SCRIPTS = "IMPRONTE_SCRIPT"
STYLES = "IMPRONTE_STILI"


def fingerprinted_name(path):
    """`sole.png` diventa `sole-0123456789abcdef.png`: lo stesso formato dei file di trunk."""
    digest = hashlib.sha256(path.read_bytes()).hexdigest()[:16]
    return path.with_name(f"{path.stem}-{digest}{path.suffix}")


def rename_assets(dist):
    names = {}
    for path in sorted(p for p in (dist / "assets").rglob("*") if p.is_file()):
        renamed = path.rename(fingerprinted_name(path))
        names[path.relative_to(dist).as_posix()] = renamed.relative_to(dist).as_posix()
    return names


def hashes(page, tag):
    texts = re.findall(rf"<{tag}(?: type=\"module\")?>(.*?)</{tag}>", page, re.DOTALL)
    digests = (hashlib.sha256(text.encode()).digest() for text in texts)
    return " ".join(f"'sha256-{base64.b64encode(d).decode()}'" for d in digests)


def replace_once(text, old, new):
    if text.count(old) != 1:
        sys.exit(f"finish.py: {old!r} deve comparire una volta sola")
    return text.replace(old, new)


def main():
    dist = Path(os.environ["TRUNK_STAGING_DIR"])
    names = rename_assets(dist)
    if not names:
        sys.exit("finish.py: nessun file in assets/")
    index = dist / "index.html"
    page = replace_once(
        index.read_text(encoding="utf-8"), NAMES, json.dumps(names, ensure_ascii=False)
    )
    index.write_text(page, encoding="utf-8")
    headers = dist / "_headers"
    text = headers.read_text(encoding="utf-8")
    text = replace_once(text, SCRIPTS, hashes(page, "script"))
    text = replace_once(text, STYLES, hashes(page, "style"))
    headers.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
