#!/usr/bin/env python3
"""Fail when a picture has pixels that are not blood.

    python3 scripts/blood/check-hue.py capture.png [more.png ...]

A pixel passes when its hue lies between 340 and 20 degrees, or when it is so
close to gray that no hue shows. For each picture that fails, prints the number
of pixels outside the band and the boxes they lie in, largest first, as
x, y, width and height in picture pixels with the most common hue in the box.

Exits with 1 when a picture fails and 2 when one cannot be read. Needs what
`requirements.txt` next to it lists.
"""

import argparse
import sys

import numpy as np
from PIL import Image

# Hues, in degrees, outside which a color is not blood.
LOWEST, HIGHEST = 340.0, 20.0
# Rounding to 8 bits moves a hue by about 60 / chroma degrees, with the chroma
# in steps of 255, and a blend of two such colors by twice that.
ROUNDING = 120.0
# Largest difference between two channels, of 255, at which no hue shows.
CHROMA = 10
# Side of the squares that boxes are grown from. Marks closer than this are
# reported as one.
SQUARE = 16
MOST_BOXES = 12


def outside(picture, chroma):
    """Which pixels are off, and the hue of every pixel in degrees."""
    channels = picture.astype(np.int32)
    red, green, blue = channels[..., 0], channels[..., 1], channels[..., 2]
    top, low = channels.max(axis=2), channels.min(axis=2)
    spread = top - low
    safe = np.maximum(spread, 1)
    hue = np.where(
        top == red,
        (green - blue) / safe,
        np.where(top == green, 2 + (blue - red) / safe, 4 + (red - green) / safe),
    )
    hue = (hue * 60.0) % 360.0
    slack = ROUNDING / safe
    off = (hue > HIGHEST + slack) & (hue < LOWEST - slack) & (spread > chroma)
    return off, hue


def boxes(off, hue):
    """Boxes round the groups of touching squares that hold such pixels."""
    height, width = off.shape
    rows, columns = -(-height // SQUARE), -(-width // SQUARE)
    padded = np.zeros((rows * SQUARE, columns * SQUARE), bool)
    padded[:height, :width] = off
    counts = padded.reshape(rows, SQUARE, columns, SQUARE).sum(axis=(1, 3))
    left = {(int(y), int(x)) for y, x in np.argwhere(counts)}
    found = []
    while left:
        group, open_ = [], [left.pop()]
        while open_:
            y, x = open_.pop()
            group.append((y, x))
            for near in [(y + dy, x + dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1)]:
                if near in left:
                    left.remove(near)
                    open_.append(near)
        ys, xs = [y for y, _ in group], [x for _, x in group]
        window = np.s_[
            min(ys) * SQUARE : (max(ys) + 1) * SQUARE,
            min(xs) * SQUARE : (max(xs) + 1) * SQUARE,
        ]
        inside = off[window]
        down, across = np.nonzero(inside)
        common = np.bincount((hue[window][inside] // 10).astype(int)).argmax() * 10
        found.append(
            (
                len(down),
                min(xs) * SQUARE + int(across.min()),
                min(ys) * SQUARE + int(down.min()),
                int(across.max() - across.min()) + 1,
                int(down.max() - down.min()) + 1,
                int(common),
            )
        )
    return sorted(found, reverse=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("pictures", nargs="+", metavar="png")
    parser.add_argument(
        "--chroma",
        type=int,
        default=CHROMA,
        help="channel spread, of 255, up to which a pixel is gray (%(default)s)",
    )
    options = parser.parse_args()
    failed = 0
    for path in options.pictures:
        try:
            with Image.open(path) as opened:
                picture = np.asarray(opened.convert("RGB"))
        except OSError as error:
            print(f"{path}: {error}", file=sys.stderr)
            return 2
        off, hue = outside(picture, options.chroma)
        count = int(off.sum())
        if not count:
            print(f"{path}: ok, {off.size} pixels")
            continue
        failed = 1
        print(f"{path}: {count} pixels outside the band, {count / off.size:.3%}")
        found = boxes(off, hue)
        for pixels, x, y, width, height, common in found[:MOST_BOXES]:
            print(f"  {x},{y} {width}x{height}: {pixels} pixels, hue about {common}")
        if len(found) > MOST_BOXES:
            print(f"  and {len(found) - MOST_BOXES} more")
    return failed


if __name__ == "__main__":
    sys.exit(main())
