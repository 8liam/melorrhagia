#!/usr/bin/env python3
"""Draws the blood marks of the app into assets/blood.

    python3 -m venv /tmp/blood-venv
    /tmp/blood-venv/bin/pip install -r scripts/blood/requirements.txt
    /tmp/blood-venv/bin/python scripts/blood/build-sprites.py

Every run writes the same bytes, and nothing is
read from outside this repository.

A mark starts as the outline of a puddle or a drag and how much blood lies on
each point of it. That gives a height field with a rounded rim, as surface
tension leaves it. Light on the field gives the channels of a sprite:

    red    how light the wet blood is: 0 where it lies thick, 255 where thin
    green  reflection of the lamp
    blue   how light the same mark is once dried: dark rim, cracks, grain
    alpha  coverage

The app maps the channels to a color, so one sheet serves every shade.

A smear can have any length. Its pieces all share one cross-section at their
ends, so they join in any order. `crates/ui/src/blood/sheet.rs` is written
along with the pictures and says where each piece lies.
"""

from __future__ import annotations

import subprocess
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage as ndi
from scipy.spatial import cKDTree

ROOT = Path(__file__).resolve().parents[2]
SPRITES = ROOT / "assets" / "blood"
TABLE = ROOT / "crates" / "ui" / "src" / "blood" / "sheet.rs"

SEED = 0xB100D
# Pages drawn at once.
WORKERS = 5
# Samples per picture pixel along each side.
OVERSAMPLE = 3
# Channels keep this many levels, which halves the size of the files.
LEVELS = {"tone": 48, "gloss": 24, "dry": 32, "alpha": 32}


@dataclass(frozen=True)
class SmearSize:
    """One drawn thickness of a smear. Lengths are in units of the thickness."""

    thickness: int
    # Picture pixels per logical pixel.
    scale: float
    strips: int
    vertical: bool


SMEARS = [
    SmearSize(4, 2.0, 4, False),
    SmearSize(8, 2.0, 4, False),
    SmearSize(14, 2.0, 4, False),
    SmearSize(24, 2.0, 4, False),
    SmearSize(44, 1.5, 3, False),
    SmearSize(88, 1.0, 3, False),
    SmearSize(4, 2.0, 4, True),
    SmearSize(8, 2.0, 4, True),
    SmearSize(14, 2.0, 4, True),
    SmearSize(24, 2.0, 3, True),
]
# The pieces of a strip in drawing order.
START, SHORT, LONG, END = 1.1, 1.3, 4.6, 1.9
STRIP = [("start", START), ("short", SHORT), ("long", LONG), ("short", SHORT), ("end", END)]
# Whole marks for smears too short to have a start and an end.
DABS = [0.75, 1.0, 1.0, 1.35, 1.8, 2.4, 3.4]


def noise(rng, shape, sigma):
    """Smooth noise with mean 0 and deviation 1."""
    pad = [int(min(s * 3, 400)) + 1 for s in sigma]
    field = rng.standard_normal([n + 2 * p for n, p in zip(shape, pad)])
    field = ndi.gaussian_filter(field, sigma, mode="nearest", truncate=3.0)
    field = field[tuple(slice(p, p + n) for n, p in zip(shape, pad))]
    return (field - field.mean()) / (field.std() + 1e-9)


def periodic(rng, shape, sigma):
    """Smooth noise that repeats at its edges."""
    field = ndi.gaussian_filter(rng.standard_normal(shape), sigma, mode="wrap", truncate=6.0)
    return (field - field.mean()) / (field.std() + 1e-9)


def smooth(low, high, value):
    t = np.clip((value - low) / (high - low), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def dome(distance, radius):
    """Height of a liquid rim: steep at the edge and level from `radius` in."""
    t = np.clip(distance / radius, 0.0, 1.0)
    return np.sqrt(1.0 - (1.0 - t) ** 2)


def light(mask, load, relief, unit, rim, rng, wrap=False):
    """Lights a mark. `mask` is where blood lies, `load` how much from 0 to 1,
    `relief` extra height in logical pixels and `unit` samples per one."""
    mode = "wrap" if wrap else "nearest"
    inside = mask > 0.5
    distance = ndi.distance_transform_edt(inside) / unit
    level = dome(distance, rim)
    height = level * (0.45 + 0.75 * load) * rim * 0.62 + relief * level
    height = ndi.gaussian_filter(height, min(0.5, 0.11 * rim + 0.12) * unit, mode=mode)
    dy, dx = np.gradient(height, 1.0 / unit)
    norm = np.sqrt(dx * dx + dy * dy + 1.0)
    nx, ny = -dx / norm, -dy / norm

    # The lamp is a wide window above and to the left. Its reflection has a
    # hard edge, which is what the eye reads as wet.
    window = np.exp(-(((nx + 0.20) / 0.30) ** 2 + ((ny + 0.52) / 0.15) ** 2))
    gloss = smooth(0.42, 0.80, window)
    side = np.exp(-(((nx + 0.56) / 0.12) ** 2 + ((ny + 0.12) / 0.22) ** 2))
    gloss = np.maximum(gloss, 0.75 * smooth(0.5, 0.85, side))
    near = min(1.1, 0.42 * rim)
    # Reflections break up where the surface is not calm.
    calm = noise(rng, mask.shape, (2.0 * unit, 5.0 * unit))
    gloss *= smooth(-1.1, -0.1, calm)
    gloss *= smooth(0.10, 0.55, load) * smooth(0.12 * near, near, distance)

    thick = level * load
    # Light that enters at the top left leaves through the far rim.
    through = np.clip(nx * 0.45 + ny * 0.85, 0.0, 1.0) * level
    tone = 0.86 - 0.70 * thick + 0.42 * through
    tone += 0.05 * noise(rng, mask.shape, (0.8 * unit, 0.8 * unit)) * (1.0 - thick)
    # The rim itself is a thin dark line.
    tone -= 0.22 * np.exp(-((distance / 0.55) ** 2)) * smooth(0.15, 0.6, load)

    alpha = np.clip(ndi.gaussian_filter(mask.astype(np.float64), 0.25 * unit, mode=mode), 0.0, 1.0)
    alpha *= 0.60 + 0.40 * smooth(0.04, 0.34, load)
    dry = dried(mask, load, distance, unit, rng, wrap)
    return tone, gloss, dry, alpha


def wrapped_gradient(height):
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / 2.0
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / 2.0
    return dy, dx


def cracks(rng, shape, unit, cell, wrap=False):
    """Edges between the plates of a dried film: 1 on a crack."""
    count = max(4, int(shape[0] * shape[1] / (cell * unit) ** 2))
    points = rng.uniform(0.0, 1.0, (count, 2)) * np.array(shape)
    if wrap:
        points = np.concatenate(
            [points + np.array([a * shape[0], b * shape[1]]) for a in (-1, 0, 1) for b in (-1, 0, 1)]
        )
    ys, xs = np.mgrid[0 : shape[0], 0 : shape[1]].astype(np.float64)
    make = periodic if wrap else noise
    bend = 0.16 * cell * unit
    ys = ys + bend * make(rng, shape, (0.25 * cell * unit,) * 2)
    xs = xs + bend * make(rng, shape, (0.25 * cell * unit,) * 2)
    near, _ = cKDTree(points).query(np.stack([ys.ravel(), xs.ravel()], 1), k=2)
    gap = (near[:, 1] - near[:, 0]).reshape(shape) / unit
    width = 0.42 + 0.22 * make(rng, shape, (cell * unit * 0.8,) * 2)
    return 1.0 - smooth(0.3, 1.0, gap / np.clip(width, 0.05, 2.0) / 1.6)


def dried(mask, load, distance, unit, rng, wrap=False, cell=5.5):
    """Tone of the dried mark: a dark ring at the rim, plates and grain."""
    make = periodic if wrap else noise
    ring = np.exp(-((distance / 0.9) ** 2))
    grain = make(rng, mask.shape, (0.35 * unit,) * 2)
    cloud = make(rng, mask.shape, (3.0 * unit, 5.0 * unit))
    tone = 0.62 - 0.20 * load + 0.055 * grain + 0.07 * cloud - 0.26 * ring
    broken = cracks(rng, mask.shape, unit, cell, wrap) * smooth(0.25, 0.6, load + 0.12 * cloud)
    return tone - 0.42 * broken


def shrink(channels):
    """Averages the samples of each picture pixel, colors weighted by alpha."""
    tone, gloss, dry, alpha = channels
    n = OVERSAMPLE
    rows, columns = alpha.shape[0] // n, alpha.shape[1] // n

    def pool(field):
        field = field[: rows * n, : columns * n]
        return field.reshape(rows, n, columns, n).mean(axis=(1, 3))

    weight = pool(alpha)
    safe = np.maximum(weight, 1e-4)
    return [
        np.where(weight > 1e-3, pool(tone * alpha) / safe, 0.5),
        np.where(weight > 1e-3, pool(gloss * alpha) / safe, 0.0),
        np.where(weight > 1e-3, pool(dry * alpha) / safe, 0.5),
        weight,
    ]


def smear_strip(size, rng, joints, length, profile):
    """A drag from left to right as mask, load and relief. At every joint the
    cross-section is `profile`, so pieces join in any order."""
    unit = size.scale * OVERSAMPLE
    h = size.thickness
    rows, columns = int(round(h * unit)), int(round(length * unit))
    y = (np.arange(rows)[:, None] + 0.5) / unit
    x = (np.arange(columns)[None, :] + 0.5) / unit
    start, end = joints[0], joints[-1]

    pin = np.zeros_like(x)
    for joint in joints:
        pin = np.maximum(pin, 1.0 - smooth(0.0, 0.42 * h, np.abs(x - joint)))
    free = 1.0 - pin

    # Grooves the skin leaves: long along the drag, narrow across it.
    grooves = 0.75 * noise(rng, (rows, columns), (0.055 * h * unit, 1.5 * h * unit))
    grooves += 0.45 * noise(rng, (rows, columns), (0.022 * h * unit + 0.4, 0.8 * h * unit))
    grooves = (profile[0][:, None] * pin + grooves * free) / np.hypot(pin, free)

    wander = [
        noise(rng, (columns,), (s * h * unit,)) * a
        for s, a in ((0.55, 0.030), (0.16, 0.014), (0.55, 0.030), (0.16, 0.014))
    ]
    top = h * (0.055 + np.abs(wander[0] + wander[1])[None, :] * free)
    bottom = h * (0.945 - np.abs(wander[2] + wander[3])[None, :] * free)

    # The finger lands: a round, loaded start that bulges a little.
    reach = np.clip((x) / (0.52 * h), 0.0, 1.0)
    round_start = np.sqrt(np.clip(1.0 - (1.0 - reach) ** 2, 0.0, 1.0))
    middle = 0.5 * h
    lean = 0.05 * h * rng.uniform(-1.0, 1.0)
    centre = middle + lean * (1.0 - reach)
    top = centre - (centre - top) * round_start
    bottom = centre + (bottom - centre) * round_start
    mask = (y > top) & (y < bottom)

    load = 0.58 + 0.20 * grooves
    # Blood gathers where the finger lands and along both rims.
    pool = np.exp(-(((x - 0.40 * h) / (0.30 * h)) ** 2)) * (1.0 - smooth(0.4 * start, start, x))
    load = load + 0.55 * pool * np.exp(-(((y - middle) / (0.42 * h)) ** 2))
    rims = np.exp(-((np.minimum(y - top, bottom - y) / (0.10 * h)) ** 2))
    load = load + 0.20 * rims * (1.0 - 0.4 * pool)
    swell = noise(rng, (columns,), (0.7 * h * unit,))[None, :] * free
    load = load + 0.08 * swell

    # The finger runs dry: the film breaks into the trails of the grooves.
    past = np.clip((x - end) / (length - end), 0.0, 1.0)
    lanes = 0.65 * noise(rng, (rows, columns), (0.045 * h * unit + 0.5, 2.0 * h * unit))
    lanes += 0.55 * noise(rng, (rows, columns), (0.018 * h * unit + 0.4, 0.8 * h * unit))
    lanes -= 0.9 * (np.abs(y - middle) / middle) ** 2
    mask &= (lanes > -2.9 + 6.0 * past**1.6) | (past <= 0.0)
    load = load * (1.0 - 0.72 * smooth(0.0, 0.85, past))

    # Skips, where the film was too thin to hold.
    holes = grooves + 0.5 * noise(rng, (rows, columns), (0.05 * h * unit + 0.4, 0.35 * h * unit))
    holes += 4.0 * (1.0 - smooth(0.3, 0.9, free)) + 4.0 * smooth(0.02, 0.2, pool)
    mask &= holes > -2.05
    # Surface tension rounds off every point.
    mask = ndi.gaussian_filter(mask.astype(np.float64), min(0.03 * h, 0.7) * unit) > 0.5
    if h * size.scale > 12:
        mask = drop_specks(mask, 0.6 * unit * unit)
    relief = 0.0176 * min(h, 30) * grooves * (0.3 + 0.7 * free)
    return mask, np.clip(load, 0.05, 1.15), relief


def drop_specks(mask, area):
    labels, count = ndi.label(mask)
    if count == 0:
        return mask
    sizes = ndi.sum_labels(mask, labels, np.arange(1, count + 1))
    keep = np.concatenate([[False], sizes >= area])
    return keep[labels]


def rim_of(thickness):
    """How far the rounded rim reaches in, in logical pixels."""
    return float(np.clip(0.30 * thickness, 1.1, 7.5))


def lit_mark(size, rng, mask, load, relief):
    """Lights a horizontal mark, or its upright twin."""
    unit = size.scale * OVERSAMPLE
    if size.vertical:
        # Dragged upward: the start is at the bottom, the lamp stays put.
        mask, load, relief = (np.rot90(field, 1) for field in (mask, load, relief))
    # A margin of nothing, so the rim closes at the edge of the picture.
    pad = OVERSAMPLE * 4
    mask, load, relief = (np.pad(np.ascontiguousarray(f), pad, mode="edge") for f in (mask, load, relief))
    mask[:pad] = mask[-pad:] = False
    mask[:, :pad] = mask[:, -pad:] = False
    lit = light(mask, load, relief, unit, rim_of(size.thickness), rng)
    return [field[pad:-pad, pad:-pad] for field in lit]


def smear_page(size, seed):
    """Strips and dabs of one thickness on one picture, with their places."""
    rng = np.random.default_rng([SEED, seed])
    k, h = size.scale, size.thickness
    cell = int(round(h * k))
    rows = int(round(h * k * OVERSAMPLE))
    profile = [
        0.8 * noise(rng, (rows,), (0.055 * rows,)) + 0.3 * noise(rng, (rows,), (0.025 * rows + 0.4,))
    ]
    widths = [int(round(share * cell)) for _, share in STRIP]
    edges = np.concatenate([[0], np.cumsum(widths)])
    joints = [edge / k for edge in edges[1:-1]]
    bands, places = [], []
    for _ in range(size.strips):
        parts = smear_strip(size, rng, joints, edges[-1] / k, profile)
        bands.append(shrink(lit_mark(size, rng, *parts)))
    gap = 4
    dab_row, x = [], 0
    for share in DABS:
        width = int(round(share * cell))
        fields = dab(size, rng, width / k)
        dab_row.append((x, width, shrink(lit_mark(size, rng, *fields))))
        x += width + gap
    length = max(edges[-1], x)
    page = blank(size.strips * (cell + gap) + cell, length)
    if size.vertical:
        page = [np.rot90(channel, 1).copy() for channel in page]

    def put(row, left, width, fields, kind):
        if size.vertical:
            box = (row, length - left - width, cell, width)
        else:
            box = (left, row, width, cell)
        column, line, w, tall = box
        if fields is not None:
            for channel, field in zip(page, fields):
                channel[line : line + tall, column : column + w] = field
        places.append((kind, box))

    for index, band in enumerate(bands):
        row = index * (cell + gap)
        put(row, 0, int(edges[-1]), band, None)
        for (kind, _), left, width in zip(STRIP, edges, widths):
            put(row, int(left), width, None, kind)
    for left, width, fields in dab_row:
        put(size.strips * (cell + gap), left, width, fields, "dab")
    return page, [place for place in places if place[0]]


def dab(size, rng, width):
    """One touch of a finger: a drop pressed flat, loaded to one side."""
    unit = size.scale * OVERSAMPLE
    h = size.thickness
    rows, columns = int(round(h * unit)), int(round(width * unit))
    y = (np.arange(rows)[:, None] + 0.5) / unit - h / 2.0
    x = (np.arange(columns)[None, :] + 0.5) / unit - width / 2.0
    # A rounded box between a circle and a bar, with a wavering edge.
    a, b = width / 2.0 * 0.95, h / 2.0 * 0.95
    corner = min(a, b) * 0.86
    qx, qy = np.abs(x) - a + corner, np.abs(y) - b + corner
    outside = np.hypot(np.maximum(qx, 0.0), np.maximum(qy, 0.0)) + np.minimum(np.maximum(qx, qy), 0.0) - corner
    angle = np.arctan2(y / b, x / a)
    ripple = np.zeros_like(angle)
    for wave in range(2, 7):
        ripple = ripple + rng.uniform(-1.0, 1.0) / wave * np.sin(wave * angle + rng.uniform(0.0, 6.28))
    mask = outside + 0.055 * h * (ripple + 0.9) < 0.0
    grooves = noise(rng, (rows, columns), (0.06 * h * unit, 0.8 * h * unit))
    lean = rng.uniform(-0.22, 0.02)
    load = 0.74 + 0.15 * grooves - 0.30 * smooth(0.1, 1.1, x / a) * rng.uniform(0.4, 1.0)
    load = load + 0.16 * np.exp(-(((x / a - lean) / 0.6) ** 2 + ((y / b - 0.15) / 0.6) ** 2))
    return mask, np.clip(load * np.ones_like(mask), 0.05, 1.15), 0.018 * min(h, 48) * grooves


# Splats: rows of cells with the size of each cell in logical pixels.
SPLATS = [(20, 6), (44, 5), (96, 4), (180, 2)]
SPLAT_SCALE = {20: 2.0, 44: 1.5, 96: 1.25, 180: 1.0}


def splat(rng, side, unit):
    """A drop that fell: a pool, a crown of runs and drops thrown off."""
    n = int(round(side * unit))
    ys, xs = np.mgrid[0:n, 0:n].astype(np.float64)
    c = side / 2.0
    x, y = (xs + 0.5) / unit - c, (ys + 0.5) / unit - c
    core = side * rng.uniform(0.21, 0.27)
    angle, radius = np.arctan2(y, x), np.hypot(x, y)
    ripple = np.zeros_like(angle)
    for wave in range(2, 9):
        ripple += rng.uniform(-1, 1) / wave * np.sin(wave * angle + rng.uniform(0, 6.28))
    mask = radius < core * (1.0 + 0.26 * ripple)
    # Most of the rim only scallops. A few runs shoot out, more to one side,
    # taper to nothing and leave drops ahead of them.
    aim = rng.uniform(0.0, 6.283)
    count = int(rng.integers(14, 24))
    for spoke in range(count):
        theta = 6.283 * (spoke + rng.uniform(-0.45, 0.45)) / count
        ahead = 0.5 + 0.5 * np.cos(theta - aim)
        far = rng.uniform() < 0.04 + 0.34 * ahead**2
        reach = core * (rng.uniform(1.35, 1.95) if far else rng.uniform(1.04, 1.24))
        ux, uy = np.cos(theta), np.sin(theta)
        along, across = x * ux + y * uy, np.abs(-x * uy + y * ux)
        root = core * (rng.uniform(0.05, 0.12) if far else rng.uniform(0.12, 0.30))
        share = np.clip((along - 0.75 * core) / (reach - 0.75 * core), 0.0, 1.0)
        mask |= (across < root * (1.0 - share) ** 1.7 + 0.012 * core) & (along > 0.4 * core) & (along < reach)
        if not far:
            continue
        gone = reach
        for _ in range(int(rng.integers(1, 4))):
            gone += core * rng.uniform(0.10, 0.34)
            drop = core * rng.uniform(0.025, 0.085)
            if gone + 2.4 * drop > 0.49 * side:
                break
            mask |= np.hypot((along - gone) / rng.uniform(1.2, 2.6), across) < drop
    # Most drops fly the way the blood came in, and small ones fly far.
    for _ in range(int(rng.integers(9, 20))):
        theta, share = aim + rng.normal(0.0, 0.9), rng.uniform()
        far, drop = core * (1.2 + 0.72 * share), core * (0.11 - 0.085 * share) * rng.uniform(0.35, 1.0)
        dx, dy = x - np.cos(theta) * far, y - np.sin(theta) * far
        along, across = dx * np.cos(theta) + dy * np.sin(theta), dy * np.cos(theta) - dx * np.sin(theta)
        mask |= np.hypot(along / rng.uniform(1.0, 1.9), across) < drop
    soft = ndi.gaussian_filter(mask.astype(np.float64), 0.016 * core * unit + 0.4)
    mask = soft > 0.5
    load = 0.80 + 0.14 * np.exp(-((radius / (0.95 * core)) ** 2))
    load += 0.11 * noise(rng, (n, n), (0.12 * side * unit,) * 2)
    relief = 0.22 * noise(rng, (n, n), (0.05 * side * unit,) * 2) * min(1.0, side / 60)
    return mask, np.clip(load, 0.05, 1.1), relief


def splat_page():
    rng = np.random.default_rng([SEED, 100])
    places, rows, y, widest = [], [], 0, 0
    for side, count in SPLATS:
        scale = SPLAT_SCALE[side]
        cell, unit = int(side * scale), scale * OVERSAMPLE
        for index in range(count):
            mask, load, relief = splat(rng, side, unit)
            lit = shrink(light(mask, load, relief, unit, rim_of(side * 0.4), rng))
            rows.append((index * (cell + 4), y, cell, lit))
            places.append((side, (index * (cell + 4), y, cell, cell)))
        widest = max(widest, count * (cell + 4) - 4)
        y += cell + 4
    page = blank(y - 4, widest)
    for left, top, cell, fields in rows:
        for channel, field in zip(page, fields):
            channel[top : top + cell, left : left + cell] = field
    return page, places


# Drips: a foot that joins the edge, a trail of any length and a head.
DRIP_WIDTHS = [5, 9]
DRIP_SCALE = 2.0
DRIP_VARIANTS = 4
DRIP_FOOT, DRIP_TRAIL, DRIP_HEAD = 1.4, 3.0, 2.0


def drip_page():
    rng = np.random.default_rng([SEED, 200])
    places, blocks, x = [], [], 0
    unit = DRIP_SCALE * OVERSAMPLE
    tallest = 0
    for width in DRIP_WIDTHS:
        for _ in range(DRIP_VARIANTS):
            parts = [int(round(share * width * DRIP_SCALE)) for share in (DRIP_FOOT, DRIP_TRAIL, DRIP_HEAD)]
            tall, wide = sum(parts), int(width * DRIP_SCALE)
            rows, columns = tall * OVERSAMPLE, wide * OVERSAMPLE
            yy = (np.arange(rows)[:, None] + 0.5) / unit
            xx = (np.arange(columns)[None, :] + 0.5) / unit - width / 2.0
            foot, neck = parts[0] / DRIP_SCALE, (parts[0] + parts[1]) / DRIP_SCALE
            thin = width * 0.17
            # The foot flares into the edge the drip hangs from.
            half = thin + (width * 0.5 - thin) * np.clip(1.0 - yy / (foot * 0.9), 0.0, 1.0) ** 2.6
            head_y, head_r = tall / DRIP_SCALE - width * 0.42, width * 0.33
            swell = np.exp(-(((yy - head_y) / (width * 0.62)) ** 2))
            half = half + (head_r - thin) * swell * (yy > neck - 0.1 * width)
            blend = smooth(neck, neck + 0.5 * width, yy)
            half = thin * (yy < neck) * (yy > foot) + np.where((yy >= neck) | (yy <= foot), half, 0.0)
            half = np.where(yy > neck, thin * (1 - blend) + half * blend, half)
            still = np.minimum(np.abs(yy - foot), np.abs(yy - neck))
            still = np.minimum(still, np.minimum(yy, tall / DRIP_SCALE - yy))
            xx = xx + 0.07 * width * np.sin(yy / width * 1.9 + x) * smooth(0.0, 0.5 * width, still)
            mask = (np.abs(xx) < half) & (yy <= head_y)
            mask |= np.hypot(xx, yy - head_y) < head_r
            load = 0.66 + 0.34 * smooth(neck, head_y, yy) * np.ones_like(xx)
            pad = OVERSAMPLE * 4
            fields = [np.pad(f, ((pad, pad), (pad, pad)), mode="edge") for f in (mask, load, load * 0.0)]
            fields[0][-pad:] = False
            fields[0][:, :pad] = fields[0][:, -pad:] = False
            lit = light(*fields, unit, rim_of(width * 0.7), np.random.default_rng([SEED, 201, x]))
            blocks.append((x, shrink([f[pad:-pad, pad:-pad] for f in lit])))
            top = 0
            for kind, part in zip(("foot", "trail", "head"), parts):
                places.append((kind, width, (x, top, wide, part)))
                top += part
            tallest = max(tallest, tall)
            x += wide + 4
    page = blank(tallest, x - 4)
    for left, fields in blocks:
        for channel, field in zip(page, fields):
            channel[: field.shape[0], left : left + field.shape[1]] = field
    return page, places


POOL_SIDE, POOL_SCALE, POOL_CORNER, POOL_VARIANTS = 72, 2.0, 20, 3


def pool_page():
    """Thick glossy pools as nine pieces: corners, edges and a calm middle."""
    rng = np.random.default_rng([SEED, 300])
    unit = POOL_SCALE * OVERSAMPLE
    n = int(POOL_SIDE * unit)
    cell = int(POOL_SIDE * POOL_SCALE)
    page = blank(cell, POOL_VARIANTS * (cell + 4) - 4)
    axis = (np.arange(n) + 0.5) / unit
    for variant in range(POOL_VARIANTS):
        cut = [POOL_CORNER, POOL_SIDE - POOL_CORNER]
        free = np.ones(n)
        for joint in cut:
            free *= smooth(0.0, 6.0, np.abs(axis - joint))
        side = [np.abs(noise(rng, (n,), (5.0 * unit,))) * 0.55 * free + 0.6 for _ in range(4)]
        x, y = axis[None, :], axis[:, None]
        corner = 6.5 + rng.uniform(-1.0, 1.5)
        left, right = side[0][:, None], POOL_SIDE - side[1][:, None]
        top, low = side[2][None, :], POOL_SIDE - side[3][None, :]
        qx = np.maximum(left + corner - x, x - right + corner)
        qy = np.maximum(top + corner - y, y - low + corner)
        outside = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - corner
        mask = outside < 0.0
        # Slow swells break the flat middle. They end where the pieces join.
        depth = np.minimum(axis - POOL_CORNER, POOL_SIDE - POOL_CORNER - axis)
        calm = smooth(0.0, 9.0, depth)
        swell = noise(rng, (n, n), (5.0 * unit, 11.0 * unit)) * calm[None, :] * calm[:, None]
        load = 0.92 + 0.10 * swell
        lit = shrink(light(mask, load, 0.4 * swell, unit, 7.5, np.random.default_rng([SEED, 301, variant])))
        for channel, field in zip(page, lit):
            channel[:, variant * (cell + 4) : variant * (cell + 4) + cell] = field
    return page


TILE = 384


def wet_tile():
    """The surface of a full basin, repeating at its edges. The picture has
    one more pixel of it all round, for the filter that scales it."""
    rng = np.random.default_rng([SEED, 400])
    n = TILE * 2
    unit = 2.0
    swell = 1.2 * periodic(rng, (n, n), (20 * unit, 52 * unit)) + 0.55 * periodic(rng, (n, n), (6 * unit, 24 * unit))
    height = 2.6 * swell + 0.30 * periodic(rng, (n, n), (2.2 * unit, 10 * unit))
    dy, dx = wrapped_gradient(height)
    dy, dx = dy * unit, dx * unit
    norm = np.sqrt(dx * dx + dy * dy + 1.0)
    nx, ny = -dx / norm, -dy / norm
    window = np.exp(-(((nx + 0.04) / 0.09) ** 2 + ((ny + 0.36) / 0.07) ** 2))
    gloss = smooth(0.45, 0.85, window) * 0.85
    tone = 0.40 + 0.75 * np.clip(nx * 0.5 + ny * 0.9, -0.5, 0.8) - 0.09 * swell
    dry = dried(np.ones((n, n), bool), np.full((n, n), 0.85), np.full((n, n), 99.0), unit, rng, True, 13.0)
    return bordered(pooled([tone, gloss, dry, np.ones((n, n))], 2))


def stain_tile():
    """Old stains for the back of a panel: rings, runs and wiped patches."""
    rng = np.random.default_rng([SEED, 500])
    n = TILE
    cloud = periodic(rng, (n, n), (42, 60)) * 0.6 + periodic(rng, (n, n), (13, 16)) * 0.4
    wipe = periodic(rng, (n, n), (2.0, 50))
    ys, xs = np.mgrid[0:n, 0:n].astype(np.float64)
    amount = 0.50 * smooth(0.0, 1.7, cloud) + 0.18 * smooth(0.6, 2.0, wipe) * smooth(-0.3, 1.0, cloud)
    for _ in range(26):
        cx, cy, r = rng.uniform(0, n), rng.uniform(0, n), rng.uniform(1.2, 24.0) ** 1.0
        r = r if rng.uniform() < 0.35 else rng.uniform(1.0, 4.0)
        dx = (xs - cx + n / 2) % n - n / 2
        dy = (ys - cy + n / 2) % n - n / 2
        theta = np.arctan2(dy, dx)
        wobble = 1.0 + 0.10 * np.sin(3 * theta + cx) + 0.06 * np.sin(5 * theta + cy)
        d = np.hypot(dx, dy) / (r * wobble)
        ring = np.exp(-(((d - 1.0) * r / 1.3) ** 2))
        fill = (d < 1.0) * 0.45
        amount = np.maximum(amount, (ring * 0.75 + fill) * rng.uniform(0.25, 0.75))
    grain = periodic(rng, (n, n), (0.8, 0.8))
    amount = np.clip(1.5 * amount * (0.92 + 0.12 * grain), 0.0, 1.0)
    return bordered([np.full((n, n), 0.45), np.zeros((n, n)), np.full((n, n), 0.45), amount])


def bordered(channels):
    return [np.pad(channel, 1, mode="wrap") for channel in channels]


def pooled(channels, n):
    return [
        c.reshape(c.shape[0] // n, n, c.shape[1] // n, n).mean(axis=(1, 3)) for c in channels
    ]


def blank(rows, columns):
    return [np.full((rows, columns), 0.5), np.zeros((rows, columns)), np.full((rows, columns), 0.5), np.zeros((rows, columns))]


def save(name, channels):
    levels = [LEVELS[key] for key in ("tone", "gloss", "dry", "alpha")]
    planes = []
    for channel, count in zip(channels, levels):
        steps = np.round(np.clip(channel, 0.0, 1.0) * (count - 1))
        planes.append(np.round(steps * 255.0 / (count - 1)).astype(np.uint8))
    clear = planes[3] == 0
    for plane, rest in zip(planes[:3], (0, 0, 0)):
        plane[clear] = rest
    image = Image.fromarray(np.stack(planes, axis=2), "RGBA")
    path = SPRITES / f"{name}.png"
    image.save(path, optimize=True)
    print(f"{name:12} {image.size[0]}x{image.size[1]} {path.stat().st_size / 1024:.0f} KB")
    return path.stat().st_size


def cell(box):
    return "Cell::new({}, {}, {}, {})".format(*box)


def cells(boxes):
    return "&[" + ", ".join(cell(box) for box in boxes) + "]"


def main():
    SPRITES.mkdir(parents=True, exist_ok=True)
    total = 0
    out = [
        "//! Where each piece lies on the sprite sheets. Written by",
        "//! `scripts/blood/build-sprites.py`, so change it there.",
        "",
        "use super::types::{Cell, DripSheet, SmearSheet, SplatSheet};",
        "",
        "/// Side of a tile that repeats, in picture pixels, without its border of 1.",
        f"pub(super) const TILE: f32 = {TILE}.0;",
        "/// Side of a pool in logical pixels.",
        f"pub(super) const POOL_SIDE: f32 = {POOL_SIDE}.0;",
        "/// Side of a corner piece of a pool in logical pixels.",
        f"pub(super) const POOL_CORNER: f32 = {POOL_CORNER}.0;",
        "/// Picture pixels per logical pixel of a pool.",
        f"pub(super) const POOL_SCALE: f32 = {POOL_SCALE};",
        "/// Pools side by side on their sheet, and the gap between two.",
        f"pub(super) const POOL_VARIANTS: u32 = {POOL_VARIANTS};",
        "pub(super) const POOL_GAP: f32 = 4.0;",
        "",
    ]
    tables = {False: [], True: []}
    pages = ProcessPoolExecutor(WORKERS)
    smears = [pages.submit(smear_page, size, index) for index, size in enumerate(SMEARS)]
    drawn = [pages.submit(draw) for draw in (splat_page, drip_page, pool_page, wet_tile, stain_tile)]
    splats, drips, pools, wet, stain = drawn
    for size, smear in zip(SMEARS, smears):
        page, places = smear.result()
        name = f"smear-{'v' if size.vertical else 'h'}{size.thickness}"
        total += save(name, page)
        by_kind = {kind: [box for k, box in places if k == kind] for kind in ("start", "short", "long", "end", "dab")}
        tables[size.vertical].append(
            f"SmearSheet {{ sheet: Sheet::Smear{'V' if size.vertical else 'H'}{size.thickness}, thickness: {size.thickness}.0, "
            + ", ".join(f"{kind}: {cells(boxes)}" for kind, boxes in by_kind.items())
            + " }"
        )
    for vertical, name, words in ((False, "ACROSS", "Smears dragged to the right"), (True, "UPRIGHT", "Smears dragged upward")):
        out += [f"/// {words}, thinnest first.", f"pub(super) const {name}: &[SmearSheet] = &[" + ", ".join(tables[vertical]) + "];", ""]

    page, places = splats.result()
    total += save("splat", page)
    out += ["/// Splats, smallest first.", "pub(super) const SPLATS: &[SplatSheet] = &["]
    for side, _ in SPLATS:
        out.append(f"SplatSheet {{ side: {side}.0, cells: {cells([box for s, box in places if s == side])} }},")
    out += ["];", ""]

    page, places = drips.result()
    total += save("drip", page)
    out += ["/// Drips, narrowest first.", "pub(super) const DRIPS: &[DripSheet] = &["]
    for width in DRIP_WIDTHS:
        parts = ", ".join(f"{kind}: {cells([box for k, w, box in places if w == width and k == kind])}" for kind in ("foot", "trail", "head"))
        out.append(f"DripSheet {{ width: {width}.0, {parts} }},")
    out += ["];", ""]

    total += save("pool", pools.result())
    total += save("wet", wet.result())
    total += save("stain", stain.result())

    names = [f"smear-{'v' if s.vertical else 'h'}{s.thickness}" for s in SMEARS] + ["splat", "drip", "pool", "wet", "stain"]
    variant = lambda name: "".join(part.capitalize() for part in name.split("-"))
    out += ["/// The pictures.", "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]", "pub(super) enum Sheet {"]
    out += [f"/// `{name}.png`\n{variant(name)}," for name in names]
    out += ["}", "", "impl Sheet {", "#[cfg(test)]", f"pub(super) const ALL: [Self; {len(names)}] = ["]
    out += [f"Self::{variant(name)}," for name in names] + ["];", "", "pub(super) const fn png(self) -> &'static [u8] {", "match self {"]
    out += [f'Self::{variant(name)} => include_bytes!("../../../../assets/blood/{name}.png"),' for name in names]
    out += ["}", "}", "}", ""]
    TABLE.parent.mkdir(parents=True, exist_ok=True)
    TABLE.write_text("\n".join(out))
    subprocess.run(["rustfmt", "--edition", "2024", str(TABLE)], check=True)
    print(f"total {total / 1024:.0f} KB")


if __name__ == "__main__":
    main()
