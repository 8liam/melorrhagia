#!/usr/bin/env python3
"""Paints the pictures that carry the name of Melorrhagia.

    python scripts/blood/social-images.py [--resvg PATH]

    site/public/og.png               1200x630, for links to the website
    assets/social-preview.png        1280x640, for the repository. GitHub cuts
                                     78 px off its top and bottom in small cards
    site/src/assets/blood/logo.webp  assets/logo.svg for the footer of the
                                     website, only with --resvg

Needs numpy, scipy, Pillow, fonttools and brotli, and the packages of site/
installed, for Inter. The name is written with the strokes of build-logo.py and
painted by liquid.py, so it is as wet as the marks around it.
"""

from __future__ import annotations

import argparse
import importlib.util
import io
import subprocess
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from liquid import ROOM, Field, Sheet, paint, smooth_min
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
INTER = ROOT / "site/node_modules/@fontsource-variable/inter/files/inter-latin-opsz-normal.woff2"
ART = ROOT / "site/src/assets/blood"
LOGO = ROOT / "assets/logo.svg"
LOGO_WIDTH = 1400
LINES = ("Write songs in blood.", "A free, open-source DAW for macOS, Windows and Linux.")
SERUM = (246, 219, 211)
SERUM_THIN = (211, 164, 155)
OVERSAMPLE = 2


@dataclass(frozen=True)
class Card:
    path: Path
    width: int
    height: int
    top: float
    """Where the highest notes sit."""


CARDS = (
    Card(ROOT / "site/public/og.png", 1200, 630, 78),
    Card(ROOT / "assets/social-preview.png", 1280, 640, 118),
)


def inter(size: float, weight: int) -> ImageFont.FreeTypeFont:
    face = instantiateVariableFont(TTFont(INTER), {"wght": weight, "opsz": 32})
    face.flavor = None
    file = io.BytesIO()
    face.save(file)
    file.seek(0)
    return ImageFont.truetype(file, size, layout_engine=ImageFont.Layout.BASIC)


def write(sheet: Sheet, wet: Field, center: float, baseline: float, width: float) -> Field:
    """The name, with the strokes the logo is written with."""
    spec = importlib.util.spec_from_file_location("logo", ROOT / "scripts/blood/build-logo.py")
    assert spec and spec.loader
    logo = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(logo)
    letters = logo.letters()
    whole = sum(step + logo.GAP for _, _, step in letters) - logo.GAP
    scale = width / whole
    x, tall = center - width / 2, logo.ASCENDER - logo.BASELINE
    word = sheet.blank()

    def put(points: list[tuple[float, float, float]], into: Field, k: float = 0) -> Field:
        return sheet.stroke([(x + px * scale, baseline - py * scale, logo.PEN * press * scale) for px, py, press in points], into, k)

    for name, strokes, step in letters:
        for points in strokes:
            word = put(points, word)
        if name in "lh":
            word = put([(0, -tall, 1.12), (2, -tall - 90, 1), (1, 80, 1), (0, 0, 1.12)], word)
        if name == "i":
            word = put([(0, 214, 0.66), (0, 209, 0.72)], word)
        drip = {"m": (157, 82), "o": (62, 56), "h": (97, 94), "i": (2, 60)}.get(name)
        if drip:
            at, length = drip
            word = put([(at, 4, 0.75), (at, -0.3 * length, 0.3), (at + 1, -0.7 * length, 0.28), (at, -length, 0.42)], word, 8 * scale)
        x += (step + logo.GAP) * scale
    return np.minimum(wet, word)


def draw(card: Card) -> str:
    w, h = card.width, card.height
    m = w / 1200
    sheet = Sheet(w, h, OVERSAMPLE, 13)
    top, middle, low, half = card.top, card.top + 62 * m, card.top + 78 * m, 21 * m
    notes = [(40, 300, low), (274, 520, top), (494, 726, middle), (700, 948, top), (922, 1160, low)]
    wet = sheet.blank()
    for i, (x0, x1, y) in enumerate(notes):
        wet = smooth_min(wet, sheet.bar(x0 * m, x1 * m, y, half * 1.08, half * 0.95, (-1) ** i * 2.5), 8)
    for (_, right, y), (left, _, below) in zip(notes[:-1], notes[1:]):
        x, r = (left + right) / 2 * m, half * 0.42
        wet = sheet.stroke([(x, min(y, below), 1.5 * r), (x + 2, (y + below) / 2, r), (x, max(y, below), 1.35 * r)], wet, 12)
    floor = h - (52 if card.top < 100 else 96)
    left_leg = [(66, low + 6, 16), (65, low + 60, 11), (67, low + 160, 7.5), (65, low + 250, 7.5), (66, floor - 60, 9.5), (66, floor - 44, 11.5)]
    right_leg = [(1132, low + 6, 16), (1134, low + 60, 11.5), (1132, low + 170, 8), (1133, floor - 90, 8.5), (1131, floor - 40, 11)]
    drip = [(604, middle + 8, 8), (603, middle + 30, 4.6), (605, middle + 62, 4), (604, middle + 78, 6.4)]
    for leg in (left_leg, right_leg, drip):
        wet = sheet.stroke([(x * m, y, r * m) for x, y, r in leg], wet, 13)
    # The last run ends in the head of a note, as it does in the mark.
    wet = smooth_min(wet, sheet.ellipse(1098 * m, floor - 26, 44 * m, 27 * m, -21), 14)
    wet = sheet.rough(wet, 0.9)
    wet = write(sheet, wet, w / 2, low + 216 * m, 880 * m)
    wet = sheet.drops(wet, [(150 * m, top - 22, 4), (842 * m, top + 74, 3), (1010 * m, low + 74, 4.4), (178 * m, floor - 70, 3.6), (238 * m, floor - 4, 2.4)])

    card_image = Image.new("RGBA", (w * OVERSAMPLE, h * OVERSAMPLE))
    for tile, size in (("sheet-room", 512 * OVERSAMPLE), ("grid-room", 384 * OVERSAMPLE)):
        square = Image.open(ART / f"{tile}.webp").convert("RGBA").resize((size, size))
        if tile.startswith("grid"):
            square.putalpha(square.getchannel("A").point(lambda a: a * 0.5))
        for x in range(0, card_image.width, size):
            for y in range(0, card_image.height, size):
                card_image.alpha_composite(square, (x, y))
    card_image.alpha_composite(paint(sheet, wet, ROOM, depth=13))

    pen = ImageDraw.Draw(card_image)
    for words, weight, size, y, color in (
        (LINES[0], 620, 42, low + 318 * m, SERUM),
        (LINES[1], 420, 27, low + 362 * m, SERUM_THIN),
    ):
        pen.text((w / 2 * OVERSAMPLE, y * OVERSAMPLE), words, color, inter(size * m * OVERSAMPLE, weight), anchor="ms")
    done = card_image.convert("RGB").resize((w, h), Image.Resampling.LANCZOS)
    done.quantize(256, dither=Image.Dither.FLOYDSTEINBERG).save(card.path, optimize=True)
    return f"{card.path.relative_to(ROOT)}  {w}x{h}  {card.path.stat().st_size // 1000} KB"


def footer_logo(resvg: str) -> str:
    svg = subprocess.run([resvg, "-w", str(LOGO_WIDTH), LOGO, "-c"], check=True, capture_output=True).stdout
    path = ART / "logo.webp"
    Image.open(io.BytesIO(svg)).save(path, quality=86, method=6)
    return f"{path.relative_to(ROOT)}  {path.stat().st_size // 1000} KB"


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--resvg", help="path to the resvg program")
    options = parser.parse_args()
    if options.resvg:
        print(footer_logo(options.resvg))
    with ProcessPoolExecutor(len(CARDS)) as workers:
        for line in workers.map(draw, CARDS):
            print(line)
