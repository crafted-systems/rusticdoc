#!/usr/bin/env python3
"""Keeps the gallery's results and pictures:

    pictures.py <new results> <PDFs to draw only> <kept results> <pictures>

A new result replaces the kept one only when it says something different, and
a PDF's first page is drawn again only when some page looks different. A PDF
carries the time it was made, an email its boundaries and a UBL invoice the
PDF inside it, so the bytes alone never match.
"""
import re
import shutil
import sys
from base64 import b64decode
from pathlib import Path

import pymupdf

DPI = 120
EMBEDDED = re.compile(rb"(<cbc:EmbeddedDocumentBinaryObject[^>]*>)([^<]+)<")


def pages(pdf):
    """What each page of a PDF looks like. `pdf` is a path or the file's bytes."""
    doc = pymupdf.open(pdf) if isinstance(pdf, Path) else pymupdf.open(stream=pdf, filetype="pdf")
    with doc:
        return [page.get_pixmap(dpi=DPI).samples for page in doc]


def content(path):
    """A result without the parts that differ from one run to the next."""
    if path.suffix == ".pdf":
        return pages(path)
    body = path.read_bytes()
    if path.suffix == ".eml":
        return re.sub(rb"=_(alt|rel)_[0-9a-f]+", rb"=_\1_", body)
    if path.suffix == ".xml":
        inside = [pages(b64decode(match.group(2))) for match in EMBEDDED.finditer(body)]
        return EMBEDDED.sub(rb"\1<", body), inside
    return body


def draw(pdf, picture):
    """Draws a PDF's first page, and says whether the picture was already that."""
    with pymupdf.open(pdf) as doc:
        first = doc[0].get_pixmap(dpi=DPI).tobytes("png")
    same = picture.exists() and picture.read_bytes() == first
    if not same:
        picture.write_bytes(first)
    return same


def main(new, look, kept, pictures):
    for result in sorted(new.iterdir()):
        old = kept / result.name
        same = old.exists() and content(old) == content(result)
        if not same:
            shutil.copyfile(result, old)
        if result.suffix == ".pdf":
            picture = pictures / f"{result.stem}.png"
            if not same or not picture.exists():
                draw(old, picture)
        print(f"{result.name}: {'unchanged' if same else 'written'}")
    for pdf in sorted(look.glob("*.pdf")):
        print(f"{pdf.stem}.png: {'unchanged' if draw(pdf, pictures / f'{pdf.stem}.png') else 'written'}")


if __name__ == "__main__":
    main(*(Path(arg) for arg in sys.argv[1:5]))
