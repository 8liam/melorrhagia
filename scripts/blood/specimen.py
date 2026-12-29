#!/usr/bin/env python3
"""Sets sample text in the built fonts and saves it as pictures to look over.

    .venv/bin/python scripts/blood/specimen.py /tmp/specimen
"""

import sys
from multiprocessing import Pool
from pathlib import Path

import uharfbuzz
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.ttLib import TTFont
from PIL import Image, ImageChops, ImageDraw

from families import FONTS, GUSH, UNITS

FONTS_FOLDER = Path(__file__).resolve().parents[2] / "assets" / "fonts"
# Name, surface and blood.
PAIRS = [("dark", "#120304", "#e0262b"), ("light", "#f3ebe2", "#7c0a10")]
SIZES = [11, 13, 16, 24, 64]
SCALES = [1, 2]
# Text is drawn this much larger and shrunk, which is how macOS draws it: soft
# edges and no fitting to pixels.
FINE = 8
WIDTH = 900
LINES = [
    "File Edit Add Patterns View Options Tools Help  Channel rack  Playlist - Arrangement",
    "Il1 O0 rn m cl d 5S 8B 2Z 6G 9g   001:01:000   102.500 BPM   -12.4 dB   20.00 kHz   50%",
    "Sphinx of black quartz, judge my vow. THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG",
    "Kick Clap Snare Open Hat Rim Conga Tom High 808 Hook Dusk Chords Organ Stab Air Pad",
]
LARGE = ["Melorrhagia 0123", "Hemorrhage & Riser"]


class Face:
    """A font that sets a line the way the app does, drawings swapped."""

    def __init__(self, path):
        self.shaper = uharfbuzz.Font(uharfbuzz.Face(path.read_bytes()))
        self.font = TTFont(path)
        self.glyphs = self.font.getGlyphSet()

    def rings(self, name):
        """The outline of a glyph as polygons."""
        pen = DecomposingRecordingPen(self.glyphs)
        self.glyphs[name].draw(pen)
        found = []
        for step, points in pen.value:
            if step != "qCurveTo":
                continue
            curve = points[:-1]
            ring = []
            for at, (x, y) in enumerate(curve):
                (px, py), (nx, ny) = curve[at - 1], curve[(at + 1) % len(curve)]
                start, stop = ((px + x) / 2, (py + y) / 2), ((x + nx) / 2, (y + ny) / 2)
                for t in (0.0, 0.25, 0.5, 0.75):
                    ring.append(tuple(
                        (1 - t) ** 2 * a + 2 * t * (1 - t) * b + t * t * c
                        for a, b, c in zip(start, (x, y), stop)
                    ))
            found.append(ring)
        return found

    def draw(self, words, size):
        """Coverage of a line from 0 to 255, and the place of its first pixel."""
        buffer = uharfbuzz.Buffer()
        buffer.add_str(words)
        buffer.guess_segment_properties()
        uharfbuzz.shape(self.shaper, buffer)
        fine = size * FINE / UNITS
        margin = size
        width = sum(place.x_advance for place in buffer.glyph_positions) * size / UNITS
        shape = (int(width + 2 * margin + 1) * FINE, 3 * margin * FINE)
        line = Image.new("L", shape)
        x = margin * FINE
        for info, place in zip(buffer.glyph_infos, buffer.glyph_positions):
            glyph = Image.new("L", shape)
            pen = ImageDraw.Draw(glyph)
            rings = self.rings(self.font.getGlyphName(info.codepoint))
            # From the outside in. Holes turn the other way.
            for ring in sorted(rings, key=lambda ring: -abs(winding(ring))):
                spot = [(x + a * fine, (2 * margin) * FINE - b * fine) for a, b in ring]
                pen.polygon(spot, fill=255 if winding(ring) < 0 else 0)
            line = ImageChops.lighter(line, glyph)
            x += place.x_advance * fine
        small = (shape[0] // FINE, shape[1] // FINE)
        return line.resize(small, Image.Resampling.BOX), (-margin, -2 * margin)


def winding(ring):
    return sum(a * d - b * c for (a, b), (c, d) in zip(ring, ring[1:] + ring[:1]))


def specimen(path, faces, sizes, surface, color, scale, lines=None):
    rows = [(face, size, line) for face in faces for size in sizes
            for line in (lines or (LARGE if size >= 40 else LINES if size < 20 else LINES[:3]))]
    height = sum(round(size * 1.7) for _, size, _ in rows) + 60
    canvas = Image.new("RGB", (WIDTH * scale, height * scale), surface)
    y = 16
    for face, size, line in rows:
        y += round(size * 1.7)
        mask, (left, top) = Face(FONTS_FOLDER / face).draw(line, size * scale)
        place = (14 * scale + left, (y - round(size * 0.4)) * scale + top)
        canvas.paste(Image.new("RGB", mask.size, color), place, mask)
    canvas.save(path)


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "specimen")
    out.mkdir(parents=True, exist_ok=True)
    jobs = []
    for name, surface, color in PAIRS:
        for scale in SCALES:
            hand = [font.file for font in FONTS if font.family != GUSH]
            gush = [font.file for font in FONTS if font.family == GUSH]
            jobs.append((out / f"hand-{name}-{scale}x.png", hand, SIZES, surface, color, scale))
            jobs.append((out / f"gush-{name}-{scale}x.png", gush, [20, 24, 32, 64], surface, color, scale, LARGE))
    with Pool(min(4, len(jobs))) as pool:
        pool.starmap(specimen, jobs)
    return 0


if __name__ == "__main__":
    sys.exit(main())
