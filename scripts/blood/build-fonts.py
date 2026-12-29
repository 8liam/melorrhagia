#!/usr/bin/env python3
"""Draws the typefaces of Melorrhagia from our own stroke skeletons.

    python -m venv .venv && .venv/bin/pip install -r scripts/blood/requirements.txt
    .venv/bin/python scripts/blood/build-fonts.py

Writes TrueType files to assets/fonts and WOFF2 files to site/public/fonts. The
same source always makes the same files, so a diff in them means a change here.
"""

import argparse
import io
import os
import sys
from multiprocessing import Pool
from pathlib import Path

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable

from brush import paint
from families import ASCENT, CAP_HEIGHT, DESCENT, FONTS, SEED, UNITS, X_HEIGHT
from glyphs import KERN, catalogue, name_of
from outline import outline

ROOT = Path(__file__).resolve().parents[2]
TTF = ROOT / "assets" / "fonts"
WOFF2 = ROOT / "site" / "public" / "fonts"
VERSION = "1.000"
# Seconds since 1904, as fonts count: 1 January 2027. Fixed, so that builds match.
WRITTEN = 3881606400
# How many letters back a letter looks for itself.
MEMORY = 9
# Marks inside a word or a number.
JOINERS = ".,:-'’/"
WORKERS = min(4, os.cpu_count() or 1)


def drawing_name(name, drawing):
    return name if drawing == 0 else f"{name}.{drawing}"


def draw(font, glyph, drawing):
    """The contours of one drawing."""
    # The weights of a family share their dice, so they are one hand.
    key = (SEED, font.family, glyph.name, drawing)
    runs = glyph.letter is not None and glyph.letter in font.brush.runny
    painted = paint(glyph.strokes, font.brush, key, runs)
    return outline(painted, font.brush.detail, font.smallest_hole)


def drawings(font, glyph):
    return range(font.drawings if glyph.letter else 1)


def shapes(font, glyphs):
    """TrueType outlines by glyph name."""
    made = {}
    for glyph, drawing in ((g, d) for g in glyphs.values() for d in drawings(font, g)):
        pen = TTGlyphPen(made)
        shift = font.wider // 2
        if glyph.parts:
            for at, (part, x, y) in enumerate(glyph.parts):
                # The body already carries the shift of a heavier weight.
                moved = x if at == 0 else x + shift
                pen.addComponent(drawing_name(part, drawing), (1, 0, 0, 1, moved, y))
        else:
            sideways = shift if glyph.advance else 0
            for contour in draw(font, glyph, drawing):
                points = [(int(x) + sideways, int(y)) for x, y in contour]
                # All points are off the curve: TrueType finds those between.
                pen.qCurveTo(*points, None)
                pen.closePath()
        made[drawing_name(glyph.name, drawing)] = pen.glyph()
    return made


def features(font, glyphs):
    """Swaps drawings so a word does not repeat one, and closes up odd pairs."""
    letters = {}
    for glyph in glyphs.values():
        if glyph.letter:
            letters.setdefault(glyph.letter, []).append(glyph.name)
    written = [name for names in letters.values() for name in names]

    def group(names, drawing=0):
        return "[" + " ".join(drawing_name(name, drawing) for name in names) + "]"

    lines = ["languagesystem DFLT dflt;", "languagesystem latn dflt;"]
    everything = [drawing_name(n, d) for n in written for d in range(font.drawings)]
    # A look back ends at a space. That is all a word needs, and Core Text shapes
    # long lines several times faster for it.
    lines.append(f"@word = [{' '.join(everything + [name_of(mark) for mark in JOINERS])}];")
    for drawing in range(1, font.drawings):
        lines.append(
            f"lookup drawing{drawing} {{ sub {group(written)} by {group(written, drawing)}; }}"
            f" drawing{drawing};"
        )
    # Letters by the drawing they give to a new letter before them.
    alphabet = [names for letter, names in letters.items() if letter.isalpha()]
    neighbours = [
        [name for names in alphabet[start::font.drawings] for name in names]
        for start in range(font.drawings)
    ]
    turns = []
    for at, (letter, names) in enumerate(letters.items()):
        if len(names) == 1 and not names[0].isalnum():
            continue
        turns.append(f"turn{at}")
        lines.append(f"lookup turn{at} {{")
        # The nearest one decides, and the last drawing leads back to the first.
        for back in range(MEMORY):
            between = "@word " * back
            for drawing in range(font.drawings - 1):
                lines.append(
                    f"sub {group(names, drawing)} {between}"
                    f"{group(names)}' lookup drawing{drawing + 1};"
                )
            lines.append(f"ignore sub {group(names, font.drawings - 1)} {between}{group(names)}';")
        # Words that start alike would look alike, so the next letter picks the
        # drawing. Not for digits, which would change while a counter runs.
        if letter.isalpha():
            for drawing in range(1, font.drawings):
                lines.append(
                    f"sub {group(names)}' lookup drawing{drawing} {group(neighbours[drawing])};"
                )
        lines.append(f"}} turn{at};")
    lines.append("feature calt {")
    lines += [f"lookup {turn};" for turn in turns]
    lines.append("} calt;")
    lines.append("feature kern {")

    def side(characters):
        names = []
        for character in characters:
            for name in letters.get(character, [name_of(character)]):
                many = font.drawings if character in letters else 1
                names += [drawing_name(name, drawing) for drawing in range(many)]
        return f"[{' '.join(names)}]"

    for left, right, amount in KERN:
        for character in left:
            lines.append(f"pos {side(character)} {side(right)} {amount};")
    lines.append("} kern;")
    return "\n".join(lines)


def build(font):
    """The bytes of a TrueType file."""
    glyphs = catalogue()
    made = shapes(font, glyphs)
    advances = {}
    for glyph in glyphs.values():
        for drawing in drawings(font, glyph):
            wide = glyph.advance + font.wider if glyph.advance else 0
            advances[drawing_name(glyph.name, drawing)] = wide
    order = [".notdef"] + sorted(name for name in made if name != ".notdef")
    builder = FontBuilder(UNITS, isTTF=True)
    builder.setupGlyphOrder(order)
    builder.setupCharacterMap({code: g.name for g in glyphs.values() for code in g.codes})
    builder.setupGlyf(made)
    table = builder.font["glyf"]
    builder.setupHorizontalMetrics({n: (advances[n], getattr(table[n], "xMin", 0)) for n in order})
    builder.setupHorizontalHeader(ascent=ASCENT, descent=DESCENT, lineGap=0)
    full = f"{font.family} {font.style}"
    plain = font.style in ("Regular", "Bold")
    builder.setupNameTable({
        "copyright": "Copyright 2026 Melorrhagia contributors. MIT License.",
        "familyName": font.family if plain else full,
        "styleName": font.style if plain else "Regular",
        "uniqueFontIdentifier": f"{VERSION};{font.file[:-4]}",
        "fullName": full,
        "version": f"Version {VERSION}",
        "psName": font.file[:-4],
        "manufacturer": "Melorrhagia",
        "licenseDescription": "MIT License",
        "typographicFamily": font.family,
        "typographicSubfamily": font.style,
    }, mac=False)
    bold = font.weight == 700
    builder.setupOS2(
        version=4, usWeightClass=font.weight, sTypoAscender=ASCENT, sTypoDescender=DESCENT,
        sTypoLineGap=0, usWinAscent=ASCENT, usWinDescent=-DESCENT, sxHeight=X_HEIGHT,
        sCapHeight=CAP_HEIGHT, achVendID="MELO", fsType=0,
        # Bit 7: use the typographic heights, so runs do not space out lines.
        fsSelection=1 << 7 | (1 << 5 if bold else 0 if font.style == "SemiBold" else 1 << 6),
    )
    builder.setupPost(underlinePosition=-110, underlineThickness=60)
    addOpenTypeFeaturesFromString(builder.font, features(font, glyphs))
    # Smooth at every size, never fitted to the pixel grid.
    gasp = builder.font["gasp"] = newTable("gasp")
    gasp.gaspRange = {0xFFFF: 0x000A}
    head = builder.font["head"]
    head.created = head.modified = WRITTEN
    head.fontRevision = float(VERSION)
    head.macStyle = 1 if bold else 0
    # Leave the box of the font to its glyphs, but not the time to the clock.
    builder.font.recalcTimestamp = False
    data = io.BytesIO()
    builder.font.save(data)
    return data.getvalue()


def main():
    options = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    options.add_argument("--ttf", type=Path, default=TTF, help="folder for the TTF files")
    options.add_argument("--woff2", type=Path, default=WOFF2, help="folder for the WOFF2 files")
    options.add_argument("--only", help="build only the fonts with this in their file name")
    chosen = options.parse_args()
    chosen.ttf.mkdir(parents=True, exist_ok=True)
    chosen.woff2.mkdir(parents=True, exist_ok=True)
    fonts = [font for font in FONTS if not chosen.only or chosen.only in font.file]
    with Pool(min(WORKERS, len(fonts))) as pool:
        for font, data in zip(fonts, pool.imap(build, fonts)):
            (chosen.ttf / font.file).write_bytes(data)
            packed = TTFont(io.BytesIO(data), recalcTimestamp=False)
            packed.flavor = "woff2"
            target = chosen.woff2 / font.file.replace(".ttf", ".woff2")
            packed.save(target)
            print(f"{font.file}: {len(data) // 1024} KB, WOFF2 {target.stat().st_size // 1024} KB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
