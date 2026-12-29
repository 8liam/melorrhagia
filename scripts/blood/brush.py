"""The fingertip: turns a path from `skeletons` into the mark blood leaves.

A mark is worked out as a field of distances to its edge, not as an outline, so
strokes that meet run together, blood pools where the finger rests, and a run
hangs off the foot of a letter without a seam. `outline` then traces the edge.
"""

import hashlib
import math
from dataclasses import dataclass

import numpy as np

# Distance between the points of a stroke and between the cells of the field,
# in thousandths of an em.
STEP = 7.0
CELL = 6.0
# Heights of the skeletons, used to keep the size of a letter when it gains
# weight.
BASE, WAIST, X_LINE, TOP = 46.0, 262.0, 476.0, 664.0
REGULAR_RADIUS = 43.0
# How far around a stroke the field is worked out.
MARGIN = 90.0
FAR = 1e4


@dataclass(frozen=True)
class Brush:
    """How a family is written. Lengths are in thousandths of an em."""

    radius: float
    # How far a point may stray from the skeleton, and how a letter leans, in
    # degrees.
    stray: float
    lean: float
    # Share of the radius gained where the finger lands, rests at the end or
    # turns, and lost where it moves fast or lifts.
    landing: float
    rest: float
    turn: float
    speed: float
    lift: float
    # Unevenness along the stroke, as a share, and of the edge, as a length.
    pulse: float
    edge: float
    edge_grain: float
    # How far strokes that meet run together.
    bleed: float
    # Runs: the chance that a drawing carries them, how many at most, how long,
    # how wide, and the letters that may have them.
    runs: float
    most_runs: int
    run_length: tuple[float, float]
    run_radius: float
    runny: str
    # Most drops of spatter around a letter, and the chance of a dry stroke.
    spatter: int
    dry: float
    # Distance between the points of the outline.
    detail: float


def dice(*key):
    """Random numbers that depend only on `key`."""
    digest = hashlib.blake2b("/".join(map(str, key)).encode(), digest_size=8).digest()
    return np.random.Generator(np.random.PCG64(int.from_bytes(digest, "big")))


def between(rng, low, high):
    return low + (high - low) * rng.random()


def around(rng, size):
    """Numbers from -1 to 1."""
    return rng.random(size) * 2 - 1


def parse(stroke):
    """The thickness of a stroke and its legs, each a smooth row of points."""
    scale, legs, leg = 1.0, [], []
    for word in stroke.split():
        if word[0] == "*":
            scale = float(word[1:])
        elif word[0] == "@":
            cx, cy, rx, ry, start, stop = map(float, word[1:].split(","))
            for angle in np.linspace(start, stop, max(3, round(abs(stop - start) / 32))):
                # The end of a ring drifts inward, as a finger overshoots.
                drift = 1.0 - 0.05 * (angle - start) / 360.0
                turn = math.radians(angle)
                leg.append((cx + rx * drift * math.cos(turn), cy + ry * drift * math.sin(turn)))
        else:
            x, y = map(float, word.rstrip("|").split(","))
            leg.append((x, y))
            if word.endswith("|"):
                legs.append(leg)
                leg = [(x, y)]
    if len(leg) > 1 or not legs:
        legs.append(leg)
    return scale, [np.array(leg) for leg in legs]


def curve(points):
    """A smooth line through `points`, evenly sampled. A centripetal spline, so
    close points make no loops."""
    if len(points) == 1:
        return points
    first, last = 2 * points[0] - points[1], 2 * points[-1] - points[-2]
    padded = np.vstack([first, points, last])
    parts = []
    for at in range(len(points) - 1):
        p0, p1, p2, p3 = padded[at : at + 4]
        t0 = 0.0
        t1 = t0 + max(1e-3, np.linalg.norm(p1 - p0) ** 0.5)
        t2 = t1 + max(1e-3, np.linalg.norm(p2 - p1) ** 0.5)
        t3 = t2 + max(1e-3, np.linalg.norm(p3 - p2) ** 0.5)
        t = np.linspace(t1, t2, 24, endpoint=at == len(points) - 2)[:, None]
        a1 = ((t1 - t) * p0 + (t - t0) * p1) / (t1 - t0)
        a2 = ((t2 - t) * p1 + (t - t1) * p2) / (t2 - t1)
        a3 = ((t3 - t) * p2 + (t - t2) * p3) / (t3 - t2)
        b1 = ((t2 - t) * a1 + (t - t0) * a2) / (t2 - t0)
        b2 = ((t3 - t) * a2 + (t - t1) * a3) / (t3 - t1)
        parts.append(((t2 - t) * b1 + (t - t1) * b2) / (t2 - t1))
    dense = np.vstack(parts)
    along = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(dense, axis=0), axis=1))])
    at = np.linspace(0, along[-1], max(3, int(along[-1] / STEP) + 1))
    return np.stack([np.interp(at, along, dense[:, axis]) for axis in (0, 1)], axis=1)


def ramp(count, size):
    """For `count` places on knots `size` apart: the knot before and an eased
    share of the way to the next."""
    at = np.arange(count) / size
    low = at.astype(int)
    part = at - low
    return low, part * part * (3 - 2 * part)


def wave(rng, count, grain):
    """Smooth noise from -1 to 1 along a line of `count` points."""
    values = around(rng, int(count * STEP / grain) + 3)
    low, part = ramp(count, grain / STEP)
    return values[low] * (1 - part) + values[low + 1] * part


def cloth(rng, shape, grain):
    """Smooth noise from -1 to 1 over the field."""
    size = grain / CELL
    knots = around(rng, (int(shape[0] / size) + 3, int(shape[1] / size) + 3))
    (row, up), (column, right) = ramp(shape[0], size), ramp(shape[1], size)
    up = up[:, None]
    low = knots[row][:, column] * (1 - right) + knots[row][:, column + 1] * right
    high = knots[row + 1][:, column] * (1 - right) + knots[row + 1][:, column + 1] * right
    return low * (1 - up) + high * up


def slim(points, radius):
    """Pulls the lines of a heavier letter inward so it stays as tall."""
    extra = (radius - REGULAR_RADIUS) * 0.85
    heights = [-170.0, BASE, WAIST, X_LINE, 570.0, TOP]
    moved = points.copy()
    moved[:, 1] += extra * np.interp(points[:, 1], heights, [1, 1, 0, -1, -0.6, -1])
    return moved


def weigh(line, radius, brush, rng):
    """The radius at each point of a stroke, from how the finger moves."""
    count = len(line)
    along = np.arange(count) * STEP
    length = along[-1]
    # Dabs and ticks are over before the finger gets up to speed.
    full = min(1.0, length / 260.0)
    reach = 1.7 * radius
    middle = np.abs(np.sin(np.pi * along / max(length, 1.0))) ** 0.6
    weight = 1.0 - brush.speed * full * middle
    weight += brush.landing * between(rng, 0.5, 1.2) * full * np.exp(-((along / reach) ** 2))
    ending = brush.rest if rng.random() < 0.45 else -brush.lift
    weight += ending * between(rng, 0.5, 1.2) * full * np.exp(-(((length - along) / reach) ** 2))
    if count > 6:
        ahead = np.gradient(line, axis=0)
        heading = np.unwrap(np.arctan2(ahead[:, 1], ahead[:, 0]))
        bend = np.abs(np.gradient(heading)) * radius / STEP
        bend = np.convolve(np.pad(bend, 6, mode="edge"), np.ones(13) / 13, "valid")
        weight += brush.turn * np.clip(bend, 0, 1)
    weight *= 1.0 + brush.pulse * full * wave(rng, count, 95.0)
    return radius * np.clip(weight, 0.45, 2.0)


def marks(strokes, brush, rng):
    """The strokes as rows of points with a radius at each."""
    angle = math.radians(between(rng, -brush.lean, brush.lean))
    slant = math.radians(between(rng, -0.4, 1.0) * brush.lean)
    size = 1.0 + between(rng, -1, 1) * brush.lean * 0.008
    turn = size * np.array(
        [[math.cos(angle), math.sin(angle)], [slant - math.sin(angle), math.cos(angle)]]
    )
    pivot = np.array([250.0, WAIST])
    swept = []
    for stroke in strokes:
        scale, legs = parse(stroke)
        shift = around(rng, 2) * brush.stray * 0.35
        lines, corner = [], None
        for leg in legs:
            # Dabs and short ticks have no room to wander.
            room = min(1.0, np.ptp(leg, axis=0).max() / 260.0)
            moved = (leg - pivot) @ turn + pivot + shift
            moved = moved + around(rng, leg.shape) * brush.stray * room
            if corner is not None:
                moved[0] = corner
            corner = moved[-1]
            if len(moved) == 2 and room > 0.45:
                # No finger draws a ruler line.
                ahead = moved[1] - moved[0]
                bow = np.array([-ahead[1], ahead[0]]) * between(rng, -0.03, 0.03)
                moved = np.vstack([moved[0], moved.mean(axis=0) + bow, moved[1]])
            lines.append(curve(slim(moved, brush.radius)))
        line = np.vstack(lines)
        swept.append((line, weigh(line, brush.radius * scale, brush, rng)))
    return swept


def feet(swept):
    """Places at the bottom of a letter where blood gathers, as a stroke and
    how far along it."""
    found = []
    for line, _ in swept:
        for at, (x, y) in enumerate(line):
            lowest = line[max(0, at - 8) : at + 9, 1].min()
            if y == lowest and y < 100 and all(abs(x - other[k][0]) > 60 for other, k in found):
                found.append((line, at))
    return found


def run(foot, brush, rng):
    """A run of blood: a thin neck and a heavy drop."""
    line, at = foot
    # Seldom from the very middle of a bowl.
    start = line[np.clip(at + int(between(rng, -9, 10)), 0, len(line) - 1)]
    # Most runs stop soon.
    shortest, longest = brush.run_length
    length = shortest + (longest - shortest) * rng.random() ** 2
    radius = brush.run_radius * between(rng, 0.8, 1.3)
    count = max(4, int(length / STEP))
    down = np.linspace(0, length, count)
    sway = wave(rng, count, 130.0) * 5.0
    line = np.stack([start[0] + sway - sway[0], start[1] - down], axis=1)
    neck = radius * (0.6 + 1.0 * np.exp(-down / 55.0))
    drop = radius * between(rng, 0.2, 0.65) * np.exp(-(((length - down) / (radius * 1.5)) ** 2))
    return line, neck + drop


def splash(swept, brush, rng):
    """Drops thrown off around a letter."""
    inked = np.vstack([line for line, _ in swept])
    drops = []
    for _ in range(int(rng.random() * (brush.spatter + 1))):
        near = inked[int(rng.random() * len(inked))]
        angle = between(rng, 0, 2 * math.pi)
        away = brush.radius * between(rng, 1.5, 2.6)
        place = near + away * np.array([math.cos(angle), math.sin(angle)])
        drops.append((place[None, :], np.array([7 + 13 * rng.random() ** 2])))
    return drops


def field(shape, origin, swept, bleed):
    """Distance from every cell to the edge of the marks, below 0 inside."""
    xs = origin[0] + np.arange(shape[1]) * CELL
    ys = origin[1] + np.arange(shape[0]) * CELL
    total = np.full(shape, FAR)
    for line, radius in swept:
        mine = np.full(shape, FAR)
        for (x, y), r in zip(line, radius):
            left, right = np.searchsorted(xs, [x - r - MARGIN, x + r + MARGIN])
            low, high = np.searchsorted(ys, [y - r - MARGIN, y + r + MARGIN])
            part = mine[low:high, left:right]
            np.minimum(part, np.hypot(xs[left:right] - x, ys[low:high, None] - y) - r, out=part)
        if bleed > 0:
            near = np.clip(0.5 + 0.5 * (total - mine) / bleed, 0, 1)
            total = total * (1 - near) + mine * near - bleed * near * (1 - near)
        else:
            total = np.minimum(total, mine)
    return total


def streaks(swept, brush, rng):
    """Gaps along the later part of a long stroke, where the finger ran dry."""
    gaps = []
    for line, _ in swept:
        if STEP * len(line) < 320 or rng.random() > brush.dry:
            continue
        for _ in range(2 + int(rng.random() * 3)):
            size = int(between(rng, 60, 190) / STEP)
            start = int(between(rng, 0.45, 0.95) * (len(line) - size))
            part = line[start : start + size]
            ahead = np.gradient(part, axis=0)
            side = np.stack([-ahead[:, 1], ahead[:, 0]], axis=1)
            side /= np.linalg.norm(side, axis=1, keepdims=True) + 1e-6
            width = between(rng, 5, 10) * np.sin(np.linspace(0.15, np.pi - 0.15, len(part)))
            gaps.append((part + side * brush.radius * between(rng, -0.55, 0.55), width))
    return gaps


def paint(strokes, brush, key, runny):
    """The field of one drawing and the place of its first cell."""
    rng = dice(*key)
    swept = marks(strokes, brush, rng)
    if not swept:
        return None
    if runny and rng.random() < brush.runs:
        places = feet(swept)
        places.sort(key=lambda _: rng.random())
        count = 1 + int(rng.random() * min(brush.most_runs, len(places)))
        swept += [run(foot, brush, rng) for foot in places[:count]]
    drops = splash(swept, brush, rng) if brush.spatter else []
    everything = np.vstack([line for line, _ in swept + drops])
    around_it = MARGIN + max(radius.max() for _, radius in swept)
    origin = everything.min(axis=0) - around_it
    columns, rows = np.ceil((np.ptp(everything, axis=0) + 2 * around_it) / CELL).astype(int)
    shape = (int(rows), int(columns))
    total = field(shape, origin, swept, brush.bleed)
    total += brush.edge * cloth(rng, shape, brush.edge_grain)
    total += brush.edge * 0.45 * cloth(rng, shape, brush.edge_grain * 0.45)
    if brush.dry > 0:
        gaps = streaks(swept, brush, rng)
        if gaps:
            total = np.maximum(total, -field(shape, origin, gaps, 0))
    if drops:
        total = np.minimum(total, field(shape, origin, drops, 0))
    return total, origin
