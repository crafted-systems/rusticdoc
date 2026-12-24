#!/usr/bin/env python3
"""Keeps the gallery's PDFs and pictures: pictures.py <new PDFs> <kept PDFs> <pictures>.

A new PDF replaces the kept one, and its first page is drawn again, only when
some page looks different. The invoice's PDF is kept by make-samples.sh, so
only its picture is made here.
"""
import shutil
import sys
from pathlib import Path

import pymupdf

DPI = 120


def pages(path):
    with pymupdf.open(path) as doc:
        return [page.get_pixmap(dpi=DPI).samples for page in doc]


def main(new, kept, pictures):
    for pdf in sorted(new.glob("*.pdf")):
        name = pdf.stem
        picture = pictures / f"{name}.png"
        with pymupdf.open(pdf) as doc:
            first = doc[0].get_pixmap(dpi=DPI).tobytes("png")
        if name == "invoice":
            same = picture.exists() and picture.read_bytes() == first
        else:
            old = kept / pdf.name
            same = old.exists() and picture.exists() and pages(old) == pages(pdf)
            if not same:
                shutil.copyfile(pdf, old)
        if not same:
            picture.write_bytes(first)
        print(f"{name}: {'unchanged' if same else 'written'}")


if __name__ == "__main__":
    main(*(Path(arg) for arg in sys.argv[1:4]))
