#!/usr/bin/env python3
"""Draws assets/logo.svg: five piano roll notes that bleed into the word.

    python scripts/blood/build-logo.py [--sheet FOLDER --resvg PATH]

Needs numpy and scipy, and for --sheet pillow and resvg.

The logo is painted, not outlined. Every mark is a stroke of a finger: a line
with a width at each point. The strokes are pressed into one wet film, the
film gets the height a real drop would have (a membrane held down at its
edge), and light is worked out from that height. The lit picture is then cut
into shades and each shade is traced to a path, so the file holds nothing but
paths and works in an <img>. All chance comes from fixed seeds: running this
twice writes the same file.
"""

import argparse
import subprocess
from pathlib import Path

import numpy as np
from scipy import ndimage
from scipy.sparse import coo_matrix
from scipy.sparse.linalg import splu

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "assets" / "logo.svg"

WIDTH, HEIGHT = 1664, 648  # the drawing, in units
SCALE = 1.5  # pixels per unit while painting
PRECISION = 1  # path numbers per unit
FIT_ERROR = 0.85  # how far a traced curve may stray, in units
MIN_AREA = 42.0  # smaller specks of a shade are left out, in square units

# Written letters.
BASELINE = 528
X_HEIGHT = 160
ASCENDER = 268  # top of the l and the h
PEN = 20.5  # half the width of a fingertip
START_X = 50
GAP = 61  # between the center lines of neighbouring strokes

# Notes: rows of a piano roll, then (left, right, row) for low, high, middle,
# high, low. Their tops trace an M.
NOTE_HALF = 34
ROWS = (52, 143, 234)
NOTES = ((40, 356, 2), (366, 694, 0), (704, 902, 1), (912, 1236, 0), (1246, 1624, 2))

# Shades from the deepest blood to the thinnest. Hue stays between 350 and 8.
SHADES = (
    (0.00, "#2e0206"), (0.16, "#4a040a"), (0.32, "#6f060e"), (0.50, "#980a13"),
    (0.68, "#c00f18"), (0.84, "#dd1b22"), (1.00, "#f4433f"),
)
LEVELS = 9
GLINT = "#ffe3de"
SHEEN = "#ff8078"
LANE = "#a3141c"


# --- noise -----------------------------------------------------------------

def value_noise(x, y, seed):
    """Smooth noise from -1 to 1 at any points."""
    table = np.random.default_rng(seed).uniform(-1, 1, (256, 256))
    xi, yi = np.floor(x).astype(int), np.floor(y).astype(int)
    fx, fy = x - xi, y - yi
    fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

    def at(dx, dy):
        return table[(yi + dy) & 255, (xi + dx) & 255]

    top = at(0, 0) * (1 - fx) + at(1, 0) * fx
    bottom = at(0, 1) * (1 - fx) + at(1, 1) * fx
    return top * (1 - fy) + bottom * fy


def ramp(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


# --- strokes ---------------------------------------------------------------

def smooth_line(points, step=3.0):
    """A Catmull-Rom curve through (x, y, half width) points."""
    p = np.array(points, float)
    if len(p) == 2:
        p = np.array([p[0], (p[0] + p[1]) / 2, p[1]])
    ends = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    out = []
    for a, b, c, d in zip(ends, ends[1:], ends[2:], ends[3:]):
        count = max(int(np.hypot(*(c - b)[:2]) / step), 1)
        t = np.arange(count)[:, None] / count
        out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2
                          + (3 * b - a - 3 * c + d) * t**3))
    return np.vstack(out + [p[-1:]])


class Film:
    """The wet surface: distance to the nearest stroke, and where along and
    across that stroke each pixel lies."""

    def __init__(self):
        self.shape = (int(HEIGHT * SCALE), int(WIDTH * SCALE))
        y, x = np.mgrid[0:self.shape[0], 0:self.shape[1]] / SCALE
        # A hand is not a plotter: bend the paper a little before writing.
        self.x = x + 3.2 * value_noise(x / 46, y / 46, 1) + 1.1 * value_noise(x / 13, y / 13, 2)
        self.y = y + 3.2 * value_noise(x / 46, y / 46, 3) + 1.1 * value_noise(x / 13, y / 13, 4)
        self.gap = np.full(self.shape, 1e3)
        self.along = np.zeros(self.shape)
        self.across = np.zeros(self.shape)
        self.left = np.full(self.shape, 1e3)  # units until the finger lifts
        self.dry = np.zeros(self.shape)
        self.mark = np.zeros(self.shape, int)
        self.count = 0

    def stroke(self, points, dry=0.0):
        self.count += 1
        line = smooth_line(points)
        spans = np.hypot(*np.diff(line[:, :2], axis=0).T)
        done = np.concatenate([[0], np.cumsum(spans)])
        for index, (a, b) in enumerate(zip(line, line[1:])):
            reach = max(a[2], b[2]) + 14
            box = (slice(max(int((min(a[1], b[1]) - reach) * SCALE), 0), max(int((max(a[1], b[1]) + reach) * SCALE), 0)),
                   slice(max(int((min(a[0], b[0]) - reach) * SCALE), 0), max(int((max(a[0], b[0]) + reach) * SCALE), 0)))
            px, py = self.x[box] - a[0], self.y[box] - a[1]
            dx, dy = b[0] - a[0], b[1] - a[1]
            span = max(np.hypot(dx, dy), 1e-6)
            t = np.clip((px * dx + py * dy) / span**2, 0, 1)
            half = a[2] + (b[2] - a[2]) * t
            gap = np.hypot(px - dx * t, py - dy * t) - half
            near = gap < self.gap[box]
            for field, value in (
                (self.gap, gap),
                (self.along, done[index] + t * span),
                (self.across, (px * dy - py * dx) / span / np.maximum(half, 1)),
                (self.left, done[-1] - done[index] - t * span),
                (self.dry, dry),
                (self.mark, self.count),
            ):
                field[box] = np.where(near, value, field[box])

    def note(self, left, right, middle, dry):
        """One drag of a finger along a row: a bar with soft corners."""
        self.count += 1
        px, py = self.x, self.y
        soft = 17.0
        half_width, center = (right - left) / 2, (right + left) / 2
        qx = np.abs(px - center) - half_width + soft
        qy = np.abs(py - middle) - NOTE_HALF + soft
        gap = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - soft
        near = gap < self.gap
        for field, value in (
            (self.gap, gap), (self.along, px - left), (self.across, (py - middle) / NOTE_HALF),
            (self.left, right - px), (self.dry, dry), (self.mark, self.count),
        ):
            field[:] = np.where(near, value, field)

    def drop(self, x, y, radius, tail=0.0):
        """A bead, or with a tail a drop on its way down."""
        if tail:
            self.stroke([(x, y - tail, 1.2), (x, y - tail * 0.45, radius * 0.5), (x, y, radius)])
        else:
            self.stroke([(x, y - radius * 0.12, radius), (x + 0.5, y + radius * 0.12, radius)])

    def drip(self, x, top, bottom, neck=5.2, bulb=9.0, root=13.0):
        """Blood running down from a mark and gathering at its end."""
        length = bottom - top
        self.stroke([
            (x, top, root), (x, top + min(16, length * 0.2), neck + 2.5),
            (x + 0.8, top + length * 0.45, neck), (x - 0.5, top + length * 0.75, neck + 0.6),
            (x, bottom - bulb * 0.9, bulb), (x, bottom - bulb * 0.7, bulb),
        ])


# --- the drawing -----------------------------------------------------------

def letters():
    """Strokes per letter as (x, y above the baseline, pressure), and the width
    to the next letter. No two of the same letter are the same drawing."""
    arch = 1.0
    a_one = ([[(97, 128, 1), (62, 158, 1), (20, 128, 1.02), (6, 74, 1.06), (24, 16, 1.05), (62, 8, .98), (92, 58, .84)],
              [(99, 156, 1.1), (98, 80, .98), (101, 20, 1), (121, 0, .8)]], 121)
    a_two = ([[(94, 134, .98), (54, 157, 1), (16, 118, 1.04), (8, 62, 1.08), (32, 10, 1.04), (68, 14, .98), (92, 66, .82)],
              [(97, 150, 1.12), (99, 76, .98), (103, 22, 1), (126, 4, .74)]], 118)
    return [
        ("m", [[(0, 152, 1.12), (3, 80, 1), (1, 0, 1.06)],
               [(5, 92, .8), (30, 143, .98), (58, 152, arch), (75, 118, 1), (77, 4, 1.02)],
               [(80, 96, .8), (106, 146, .98), (136, 150, arch), (153, 112, 1), (156, 2, 1.1)]], 156),
        ("e", [[(12, 80, .94), (58, 88, .84), (101, 98, .86), (93, 140, .96), (54, 160, 1), (15, 126, 1.03), (5, 68, 1.06),
                (30, 14, 1.06), (72, 4, 1.03), (110, 30, .78)]], 108),
        ("l", [], 0),
        ("o", [[(66, 158, 1.08), (24, 138, 1.04), (4, 82, 1.04), (18, 22, 1.08), (58, 2, 1.08), (100, 30, 1.02), (112, 88, .96),
                (94, 142, .94), (58, 160, .9)]], 112),
        ("r", [[(0, 154, 1.12), (3, 78, .98), (1, 0, 1.08)], [(5, 88, .8), (26, 136, .96), (56, 153, 1), (82, 138, .96)]], 74),
        ("r", [[(0, 150, 1.1), (1, 70, 1), (4, 0, 1.04)], [(5, 82, .8), (30, 138, .96), (62, 150, 1), (82, 130, .92)]], 86),
        ("h", [[(3, 88, .8), (32, 140, .98), (66, 152, 1), (92, 116, 1), (96, 2, 1.08)]], 96),
        ("a", *a_one),
        ("g", [[(96, 130, 1), (58, 158, 1), (17, 124, 1.02), (7, 70, 1.05), (28, 14, 1.02), (64, 14, .96), (93, 66, .82)],
               [(99, 154, 1.1), (101, 70, .98), (100, -10, 1), (82, -58, 1), (42, -70, .96), (6, -50, .74)]], 104),
        ("i", [[(0, 150, 1.06), (2, 70, 1), (1, 0, 1.08)]], 0),
        ("a", *a_two),
    ]


def paint():
    film = Film()
    for index, (left, right, row) in enumerate(NOTES):
        film.note(left, right, ROWS[row], dry=(0.50, 0.56, 0.42, 0.52, 0.58)[index])
    places, x = [], START_X
    for name, strokes, width in letters():
        places.append((name, x))
        for points in strokes:
            film.stroke([(x + px, BASELINE - py, PEN * press) for px, py, press in points], dry=0.2)
        x += width + GAP
    second_r = [at for name, at in places if name == "r"][1]
    # The l and the h are fed by a thread of blood from the two high notes.
    high, middle, low = (row + NOTE_HALF for row in ROWS)
    where = dict(places)
    for name in "lh":
        at = where[name]
        film.stroke([(at + 4, high - 12, 24), (at + 3, high + 12, 8.5), (at + 2, high + 50, 5), (at + 1, high + 110, 4.6),
                     (at, ASCENDER + 6, 8)])
        film.stroke([(at, ASCENDER, PEN * 1.12), (at + 2, ASCENDER + 90, PEN), (at + 1, BASELINE - 80, PEN),
                     (at, BASELINE, PEN * 1.12)])
    # The dot of the i is a drop that let go of the last note.
    film.drip(where["i"] + 1, low - 8, low + 16, neck=6, bulb=5, root=15)
    film.drop(where["i"], BASELINE - X_HEIGHT - 43, 15.5, tail=24)

    base = BASELINE
    for x, top, bottom, bulb in (
        (98, low, low + 38, 7.5), (292, low, low + 24, 6), (628, high, high + 74, 8.5), (806, middle, middle + 98, 9),
        (1164, high, high + 52, 7.5), (1560, low, low + 32, 7),
        (where["m"] + 157, base, base + 82, 9), (where["o"] + 62, base + 6, base + 58, 8),
        (second_r + 4, base, base + 70, 8.5), (where["h"] + 97, base, base + 94, 9.5),
        (where["i"] + 2, base, base + 60, 8),
    ):
        film.drip(x, top - 6, bottom, bulb=bulb)
    for x, y, radius in ((716, 40, 5.5), (735, 58, 3), (1262, 64, 6), (1280, 96, 3.2), (24, 184, 4),
                         (1644, 300, 4.2), (386, 300, 3.2), (868, 600, 3.4), (1390, 330, 3)):
        film.drop(x, y, radius)
    return film


# --- the wet film ----------------------------------------------------------

def ridges(film):
    """Lines a fingertip leaves along its stroke, 0 where blood stays and up
    to 1 where the skin wiped it away. They open up as the finger runs out."""
    seed = film.mark * 37.7
    fine = value_noise(film.across * 5.2 + seed, film.along / 120 + seed, 21)
    hair = value_noise(film.across * 11 + seed, film.along / 70, 22)
    lines = 0.5 + 0.5 * (0.68 * fine + 0.45 * hair)
    tired = film.dry * ramp(150, 6, film.left) * ramp(20, 90, film.along)
    return np.clip(lines, 0, 1), tired


def film_height(mask, source):
    """Height of a membrane over the mask, held at zero along its edge."""
    index = np.full(mask.shape, -1)
    index[mask] = np.arange(mask.sum())
    rows, cols = np.nonzero(mask)
    here = index[rows, cols]
    diagonal = np.full(len(here), 4.0)
    ri, ci, values = [here], [here], [diagonal]
    for dy, dx in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        other = index[np.clip(rows + dy, 0, mask.shape[0] - 1), np.clip(cols + dx, 0, mask.shape[1] - 1)]
        inside = other >= 0
        ri.append(here[inside])
        ci.append(other[inside])
        values.append(np.full(inside.sum(), -1.0))
    system = coo_matrix((np.concatenate(values), (np.concatenate(ri), np.concatenate(ci)))).tocsc()
    out = np.zeros(mask.shape)
    out[mask] = splu(system).solve(source[mask] / SCALE**2)
    return np.sqrt(np.maximum(2 * out, 0))


def light(film):
    lines, tired = ridges(film)
    edge = -film.gap
    # Dry tails: the ridges cut in from the end of the stroke.
    edge = edge - 60 * np.maximum(tired * 1.25 - (1 - lines), 0)
    body = ndimage.gaussian_filter(ramp(-2.2, 2.2, edge), 2.6 * SCALE)  # surface tension rounds the corners
    mask = body > 0.5
    pull = 1 + 0.5 * value_noise(film.x / 60, film.y / 60, 31)
    height = film_height(mask, pull * (1 - 0.75 * tired * lines))
    height *= 1 - 0.30 * lines * (0.35 + tired)
    height += 1.3 * value_noise(film.x / 26, film.y / 26, 33) * ramp(0, 14, height)
    height = ndimage.gaussian_filter(height, 1.1 * SCALE)

    gy, gx = np.gradient(height, 1 / SCALE)
    size = np.sqrt(gx**2 + gy**2 + 1)
    nx, ny = -gx / size, -gy / size
    thick = height / 17
    # Thin blood lets light through and is bright, a pool is nearly black.
    tone = 0.32 + 0.60 * np.exp(-1.15 * thick)
    # Light enters at the top left and gathers inside the far edge.
    tone += 0.42 * ramp(0.1, 0.95, 0.62 * nx + 0.78 * ny)
    tone += 0.13 * ramp(0.2, 0.9, -0.5 * nx - 0.85 * ny)
    tone = np.clip(tone, 0, 0.999)

    def window(cx, cy, w, h, turn):
        """Reflection of a lamp: where the surface tilts toward it."""
        u, v = nx - cx, ny - cy
        c, s = np.cos(turn), np.sin(turn)
        a, b = (u * c + v * s) / w, (-u * s + v * c) / h
        return 1 - (a**4 + b**4) ** 0.25

    wet = 1 - ramp(0.25, 0.6, tired)
    wet = wet - 0.5
    above = np.maximum(window(-0.30, -0.66, 0.36, 0.13, 0.25), window(-0.70, -0.16, 0.10, 0.26, 0.1))
    around = np.maximum(window(-0.24, -0.60, 0.50, 0.25, 0.25), window(-0.66, -0.14, 0.19, 0.42, 0.1))
    glint, sheen = np.minimum(above, wet), np.minimum(around, wet)
    return body, tone, glint, sheen


# --- tracing ---------------------------------------------------------------

def trace(field):
    """Closed lines where the field is zero, in units, positive side left."""
    f = np.pad(field, 1, constant_values=-1.0)
    f = np.where(f == 0, 1e-9, f)
    inside = f > 0
    h, w = f.shape
    code = (inside[:-1, :-1] * 1 + inside[:-1, 1:] * 2 + inside[1:, 1:] * 4 + inside[1:, :-1] * 8)
    # Edges of a cell: 0 top, 1 right, 2 bottom, 3 left.
    table = {1: [(3, 0)], 2: [(0, 1)], 3: [(3, 1)], 4: [(1, 2)], 5: [(3, 0), (1, 2)], 6: [(0, 2)], 7: [(3, 2)],
             8: [(2, 3)], 9: [(2, 0)], 10: [(0, 1), (2, 3)], 11: [(2, 1)], 12: [(1, 3)], 13: [(1, 0)], 14: [(0, 3)]}
    following = {}
    rows, cols = np.nonzero((code > 0) & (code < 15))
    for r, c in zip(rows.tolist(), cols.tolist()):
        names = ((0, r, c), (1, r, c + 1), (0, r + 1, c), (1, r, c))
        for start, end in table[int(code[r, c])]:
            following[names[start]] = names[end]

    def point(edge):
        kind, r, c = edge
        a, b = f[r, c], f[r, c + 1] if kind == 0 else f[r + 1, c]
        t = a / (a - b)
        return ((c + t, r) if kind == 0 else (c, r + t))

    loops = []
    while following:
        start, at = next(iter(following.items()))
        del following[start]
        loop = [point(start)]
        while at != start:
            loop.append(point(at))
            at = following.pop(at)
        if len(loop) > 5:
            loops.append((np.array(loop) - 1) / SCALE)
    return loops


def area(loop):
    x, y = loop.T
    return 0.5 * np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y)


def fit(points, start, end, error, out):
    """Schneider's curve fitting: as few cubics as the error allows."""
    count = len(points)
    first, last = points[0], points[-1]
    chord = np.hypot(*(last - first))
    if count <= 3:
        out.append((first + start * chord / 3, last + end * chord / 3, last))
        return
    spans = np.hypot(*np.diff(points, axis=0).T)
    u = np.concatenate([[0], np.cumsum(spans)])
    u /= u[-1]
    split = count // 2
    for _ in range(4):
        b0, b1, b2, b3 = (1 - u)**3, 3 * u * (1 - u)**2, 3 * u**2 * (1 - u), u**3
        a1, a2 = start * b1[:, None], end * b2[:, None]
        rest = points - first * (b0 + b1)[:, None] - last * (b2 + b3)[:, None]
        c11, c12, c22 = np.sum(a1 * a1), np.sum(a1 * a2), np.sum(a2 * a2)
        x1, x2 = np.sum(a1 * rest), np.sum(a2 * rest)
        det = c11 * c22 - c12 * c12
        if abs(det) > 1e-9:
            p, q = (x1 * c22 - x2 * c12) / det, (c11 * x2 - c12 * x1) / det
        else:
            p = q = chord / 3
        if p < 1e-3 * chord or q < 1e-3 * chord:
            p = q = chord / 3
        one, two = first + start * p, last + end * q
        curve = first * b0[:, None] + one * b1[:, None] + two * b2[:, None] + last * b3[:, None]
        miss = np.sum((curve - points)**2, axis=1)
        worst = miss.max()
        split = int(np.clip(miss.argmax(), 1, count - 2))
        if worst < error**2:
            out.append((one, two, last))
            return
        if worst > (4 * error)**2:
            break
        d1 = 3 * ((one - first) * ((1 - u)**2)[:, None] + 2 * (two - one) * (u * (1 - u))[:, None] + (last - two) * (u**2)[:, None])
        d2 = 6 * ((two - 2 * one + first) * (1 - u)[:, None] + (last - 2 * two + one) * u[:, None])
        away = curve - points
        below = np.sum(d1 * d1, axis=1) + np.sum(away * d2, axis=1)
        u = np.clip(u - np.sum(away * d1, axis=1) / np.where(np.abs(below) < 1e-9, 1e-9, below), 0, 1)
        if np.any(np.diff(u) <= 0):
            break
    low, high = max(split - 2, 0), min(split + 2, count - 1)
    middle = points[low] - points[high]
    middle = middle / max(np.hypot(*middle), 1e-9)
    fit(points[:split + 1], start, middle, error, out)
    fit(points[split:], -middle, end, error, out)


def path(loops, error):
    """SVG path data with relative whole numbers."""
    parts = []
    for loop in loops:
        closed = np.vstack([loop, loop[:1]])
        tangent = loop[1] - loop[-1]
        tangent = tangent / max(np.hypot(*tangent), 1e-9)
        curves = []
        fit(closed, tangent, -tangent, error, curves)
        at = np.round(closed[0] * PRECISION).astype(int)
        parts.append(f"M{at[0]} {at[1]}c")
        numbers = []
        for one, two, last in curves:
            for target in (one, two, last):
                numbers.extend(np.round(target * PRECISION).astype(int) - at)
            at = np.round(last * PRECISION).astype(int)
        text = ""
        for value in numbers:
            text += f"{value}" if value < 0 or not text else f" {value}"
        parts.append(text + "z")
    return "".join(parts)


def shade(level):
    stops = [s for s, _ in SHADES]
    colors = np.array([[int(c[i:i + 2], 16) for i in (1, 3, 5)] for _, c in SHADES], float)
    return "#" + "".join(f"{round(np.interp(level, stops, colors[:, i])):02x}" for i in range(3))


def lanes():
    """The rows of the piano roll: lines wiped on with almost nothing left."""
    parts = []
    for index in range(len(ROWS) + 1):
        y = (ROWS[0] + ROWS[1]) / 2 + (index - 1) * (ROWS[1] - ROWS[0])
        x = np.linspace(8, WIDTH - 8, 40)
        middle = y + 1.6 * value_noise(x / 90, x * 0 + index * 3.3, 51)
        half = 1.5 + 0.9 * value_noise(x / 60, x * 0 + index * 5.1, 52)
        half[[0, -1]] = 0.2
        top, bottom = np.stack([x, middle - half], 1), np.stack([x, middle + half], 1)[::-1]
        parts.append("M" + " ".join(f"{a:.0f} {b:.1f}" for a, b in np.vstack([top, bottom])) + "z")
    return f'<path fill="{LANE}" fill-opacity=".4" d="{"".join(parts)}"/>'


def build():
    body, tone, glint, sheen = light(paint())
    skin = (body - 0.5) * 6
    tone = ndimage.gaussian_filter(tone, 1.6 * SCALE)
    layers = []

    def add(field, color, least=MIN_AREA, extra=""):
        field = ndimage.gaussian_filter(field, 0.5 * SCALE)
        loops = [loop for loop in trace(field) if abs(area(loop)) > least]
        if loops:
            layers.append(f'<path fill="{color}"{extra} d="{path(loops, FIT_ERROR)}"/>')

    inside = body > 0.5
    low, high = np.quantile(tone[inside], (0.01, 0.995))
    levels = np.linspace(low, high, LEVELS + 1)[:-1]
    layers.append(lanes())
    add(skin, shade(levels[0]))
    for level in levels[1:]:
        add(np.minimum(tone - level, skin * 0.5), shade(level + (levels[1] - levels[0]) / 2))
    add(np.minimum(sheen, skin - 0.4), SHEEN, 8, ' fill-opacity=".34"')
    add(np.minimum(glint, skin - 0.4), GLINT, 6, ' fill-opacity=".92"')
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH * PRECISION} {HEIGHT * PRECISION}" '
        f'role="img" aria-label="Melorrhagia"><title>Melorrhagia</title>\n' + "\n".join(layers) + "\n</svg>\n")


def sheet(folder, resvg):
    """The logo at three sizes on both of GitHub's backgrounds."""
    from PIL import Image

    folder.mkdir(parents=True, exist_ok=True)
    sizes = (320, 640, 1600)
    heights = [round(size * HEIGHT / WIDTH) for size in sizes]
    pad = 30
    tall = sum(heights) + pad * 4
    out = Image.new("RGB", (1660, tall * 2))
    for half, back in enumerate(("#ffffff", "#0d1117")):
        out.paste(back, (0, tall * half, 1660, tall * (half + 1)))
        y = tall * half + pad
        for size, height in zip(sizes, heights):
            shot = folder / f"logo-{size}-{'light' if half == 0 else 'dark'}.png"
            subprocess.run([resvg, "-w", str(size), "--background", back, OUTPUT, shot], check=True)
            out.paste(Image.open(shot).convert("RGB"), (pad, y))
            y += height + pad
    out.save(folder / "logo-sheet.png")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--sheet", type=Path, help="folder for test pictures")
    parser.add_argument("--resvg", default="resvg", help="resvg program for --sheet")
    options = parser.parse_args()
    OUTPUT.write_text(build())
    print(f"{OUTPUT} {OUTPUT.stat().st_size / 1000:.0f} KB")
    if options.sheet:
        sheet(options.sheet, options.resvg)
