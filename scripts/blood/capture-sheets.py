#!/usr/bin/env python3
"""Lays pictures out on labelled contact sheets.

    capture-sheets.py <output> <picture>...

Writes <output>-1.png, <output>-2.png and so on, and prints their paths.
Needs Pillow.
"""

import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

WIDTH = 2000
COLUMNS = 3
GAP = 14
LABEL_HEIGHT = 30
LABEL_SIZE = 20
PAGE_HEIGHT = 2200
# Neither light nor dark, so every theme stands out from it.
BACKGROUND = (96, 96, 96)
INK = (255, 255, 255)
CELL_WIDTH = (WIDTH - GAP * (COLUMNS + 1)) // COLUMNS
# A long editor is shown smaller, or it would fill a page alone.
CELL_HEIGHT = 1000


def fitted_size(path):
    """Size of the picture at `path` in a cell. Small ones are not enlarged."""
    with Image.open(path) as picture:
        width, height = picture.size
    scale = min(1.0, CELL_WIDTH / width, CELL_HEIGHT / height)
    return max(1, round(width * scale)), max(1, round(height * scale))


def pages(pictures):
    """Rows of pictures, as many to a page as fit."""
    page, used = [], GAP
    for start in range(0, len(pictures), COLUMNS):
        row = [(path, fitted_size(path)) for path in pictures[start : start + COLUMNS]]
        height = LABEL_HEIGHT + max(size[1] for _, size in row) + GAP
        if page and used + height > PAGE_HEIGHT:
            yield page, used
            page, used = [], GAP
        page.append((row, height))
        used += height
    if page:
        yield page, used


def draw(page, height):
    font = ImageFont.load_default(size=LABEL_SIZE)
    sheet = Image.new("RGB", (WIDTH, math.ceil(height)), BACKGROUND)
    pen = ImageDraw.Draw(sheet)
    top = GAP
    for row, row_height in page:
        for column, (path, size) in enumerate(row):
            left = GAP + column * (CELL_WIDTH + GAP)
            pen.text((left, top), path.stem, font=font, fill=INK)
            with Image.open(path) as picture:
                small = picture.convert("RGB").resize(size, Image.Resampling.LANCZOS)
            sheet.paste(small, (left, top + LABEL_HEIGHT))
        top += row_height
    return sheet


def main():
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    output = Path(sys.argv[1])
    pictures = [Path(argument) for argument in sys.argv[2:]]
    for number, (page, height) in enumerate(pages(pictures), start=1):
        path = output.with_name(f"{output.name}-{number}.png")
        draw(page, height).save(path)
        print(path)


if __name__ == "__main__":
    main()
