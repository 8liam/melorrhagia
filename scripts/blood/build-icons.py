#!/usr/bin/env python3
"""Draws the component icons with a fingertip dipped in blood.

    python3 scripts/blood/build-icons.py [output folder]

Every icon starts as a skeleton in ICONS: the strokes a finger would make, on
a 24 unit grid. The brush turns each stroke into filled outlines of different
opacity. The app paints an icon as an alpha mask in one color, so opacity is
how thick the blood lies. The shapes come from a hash of the icon's name, so
running this twice writes the same files.

The brush is the one in crates/ui/src/fl_icon/brush.rs, which draws the tool
glyphs while the app runs. Change both together.
"""

import math
import sys
from pathlib import Path

GRID = 24.0
OUTPUT = Path(__file__).resolve().parents[2] / "assets" / "icons" / "blood"

# The brush works on the 16 unit grid of the tool glyphs.
BRUSH_GRID = 16.0
STEP = 0.55  # distance between points along a stroke
STROKE = 1.75  # width of a fingertip pressed normally
FILM = 0.64  # blood spread thin
FLESH = 0.8  # laid over the film: a normal stroke
WET = 1.0  # a pool
BLEED = 0.6  # room around the grid for strokes that run past it
PRECISION = 40  # steps per unit of the brush grid in the files
DASH = 3.6  # length of a dab and its gap in a dashed outline


def fnv(text):
    value = 0x811C9DC5
    for byte in text.encode():
        value = ((value ^ byte) * 0x01000193) & 0xFFFFFFFF
    return value


def lattice(seed, index):
    """A value from -1 to 1 for a whole number, always the same one."""
    value = (seed ^ (index * 0x9E3779B1)) & 0xFFFFFFFF
    value = ((value ^ (value >> 16)) * 0x85EBCA6B) & 0xFFFFFFFF
    value = ((value ^ (value >> 13)) * 0xC2B2AE35) & 0xFFFFFFFF
    value ^= value >> 16
    return value / 0xFFFFFFFF * 2.0 - 1.0


def noise(seed, x):
    cell = math.floor(x)
    t = x - cell
    t = t * t * (3.0 - 2.0 * t)
    return lattice(seed, cell) * (1.0 - t) + lattice(seed, cell + 1) * t


def lerp(a, b, t):
    return a + (b - a) * t


def ramp(a, b, x):
    t = min(max((x - a) / (b - a), 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


def arc(center, radius, begin, end):
    """Points along an arc, angles in degrees, clockwise from three o'clock."""
    steps = max(math.ceil(abs(end - begin) / 360 * 32), 1)
    angles = [math.radians(lerp(begin, end, i / steps)) for i in range(steps + 1)]
    return [(center[0] + radius * math.cos(a), center[1] + radius * math.sin(a)) for a in angles]


def resample(points):
    """Points about STEP apart along a polyline, keeping both ends."""
    lengths = [math.dist(a, b) for a, b in zip(points, points[1:])]
    total = sum(lengths)
    count = max(int(math.ceil(total / STEP)), 4)
    out, segment, before = [], 0, 0.0
    for index in range(count + 1):
        at = total * index / count
        while segment < len(lengths) - 1 and before + lengths[segment] < at:
            before += lengths[segment]
            segment += 1
        t = (at - before) / lengths[segment] if lengths[segment] else 0.0
        a, b = points[segment], points[segment + 1]
        out.append((lerp(a[0], b[0], min(t, 1.0)), lerp(a[1], b[1], min(t, 1.0))))
    return out, total


def soften(points, closed, passes):
    """Rounds corners the way a fingertip has to."""
    for _ in range(passes):
        size = len(points)
        nxt = []
        for i, p in enumerate(points):
            if not closed and i in (0, size - 1):
                nxt.append(p)
                continue
            a, b = points[i - 1], points[(i + 1) % size]
            nxt.append(((a[0] + 2 * p[0] + b[0]) / 4, (a[1] + 2 * p[1] + b[1]) / 4))
        points = nxt
    return points


def bow(points, seed):
    """Bends each long straight run a little."""
    out = [points[0]]
    for index, (a, b) in enumerate(zip(points, points[1:])):
        length = math.dist(a, b)
        if length > 3.0:
            bend = lattice(seed, index) * min(length * 0.05, 0.5)
            normal = ((a[1] - b[1]) / length, (b[0] - a[0]) / length)
            for step in range(1, 6):
                t = step / 6
                lift = bend * math.sin(math.pi * t)
                out.append((lerp(a[0], b[0], t) + normal[0] * lift, lerp(a[1], b[1], t) + normal[1] * lift))
        out.append(b)
    return out


def normals(points):
    out = []
    for i in range(len(points)):
        a, b = points[max(i - 1, 0)], points[min(i + 1, len(points) - 1)]
        length = math.dist(a, b) or 1.0
        out.append(((a[1] - b[1]) / length, (b[0] - a[0]) / length))
    return out


def ribbon(spine, sides, left, right):
    """Closed outline around spine[i] from -left[i] to +right[i], round ends."""
    def cap(i, half, back):
        nx, ny = sides[i]
        tx, ty = (-ny, nx) if back else (ny, -nx)
        x, y = spine[i]
        sign = -1 if back else 1
        for angle in (-50, 0, 50):
            a = math.radians(angle)
            yield (x + tx * half * math.cos(a) + sign * nx * half * math.sin(a),
                   y + ty * half * math.cos(a) + sign * ny * half * math.sin(a))
    last = len(spine) - 1
    outline = [(p[0] - n[0] * w, p[1] - n[1] * w) for p, n, w in zip(spine, sides, left)]
    outline += cap(last, (left[last] + right[last]) / 2, False)
    outline += [(p[0] + n[0] * w, p[1] + n[1] * w) for p, n, w in reversed(list(zip(spine, sides, right)))]
    outline += cap(0, (left[0] + right[0]) / 2, True)
    return outline


def blob(center, radius, seed):
    """A bead of blood that sags a little."""
    count = 10
    out = []
    for i in range(count):
        angle = 2 * math.pi * i / count
        r = radius * (1 + 0.1 * lattice(seed, i))
        sag = 1.25 if math.sin(angle) > 0 else 0.95
        out.append((center[0] + r * math.cos(angle), center[1] + r * math.sin(angle) * sag))
    return out


# Where the ridges of a fingertip sit across a stroke, their share of its
# half width, and how far into the dry part they reach.
RIDGES = [(-0.7, 0.3, 0.9), (-0.2, 0.15, 0.55), (0.24, 0.19, 0.7), (0.72, 0.28, 1.0)]


def stroke(points, seed, width=STROKE):
    """Marks of one pass of the finger: wet where it lands, dry where it leaves."""
    spine, length = resample(bow(points, seed))
    spine = soften(spine, False, 2)
    sides = normals(spine)
    count = len(spine)
    along = [length * i / (count - 1) for i in range(count)]
    fat = length < width * 3.2
    drift = [(0.0 if fat else 0.14) * noise(seed + 1, s / 2.6) for s in along]
    spine = [(p[0] + n[0] * d, p[1] + n[1] * d) for p, n, d in zip(spine, sides, drift)]

    rests = not fat and lattice(seed, 77) > 0.3  # the finger stops before it lifts
    tail = min(length * 0.5, 6.0)
    half = []
    for s in along:
        landing = (0.08 if fat else 0.42) * math.exp(-((s / (width * 0.75)) ** 2))
        if rests:
            lifting = 0.36 * math.exp(-(((length - s) / (width * 0.6)) ** 2)) - 0.12 * ramp(length - tail, length, s)
        else:
            lifting = (-0.22 if fat else -0.42) * ramp(length - tail, length, s)
        half.append(width / 2 * (1 + landing + lifting + 0.13 * noise(seed + 2, s / 2.8)))

    def edge(salt, inset):
        return [h * inset * (1 + 0.15 * noise(seed + salt, s / 1.7))
                for h, s in zip(half, along)]

    left, right = edge(3, 1.0), edge(5, 1.0)
    marks = [(FILM, [ribbon(spine, sides, left, right)])]

    def cut(begin, stop, lines, thick):
        moved = [(p[0] + n[0] * h * lines, p[1] + n[1] * h * lines)
                 for p, n, h in zip(spine[begin:stop], sides[begin:stop], half[begin:stop])]
        return [ribbon(moved, sides[begin:stop], thick, thick)]

    # The fingertip is loaded for the first part. After that only its ridges
    # still carry blood, and they run out one by one.
    loaded = (0.62 if rests or fat else 0.42) + 0.12 * lattice(seed, 5)
    dry = count if length < 2.4 else max(int(count * loaded), 3)
    marks.append((FLESH, [ribbon(spine[:dry], sides[:dry], [w * 0.92 for w in left[:dry]], [w * 0.92 for w in right[:dry]])]))
    if dry < count:
        for index, (offset, share, reach) in enumerate(RIDGES):
            begin = max(dry - 2, 0)
            if not rests:
                reach *= 0.85 + 0.15 * lattice(seed, 30 + index)
            stop = count if rests else min(max(dry + int((count - dry) * reach), begin + 3), count)
            size = stop - begin
            thin = [h * share * (1 - (0.0 if rests else 0.6) * i / size + 0.35 * noise(seed + 40 + index, i / 4))
                    for i, h in enumerate(half[begin:stop])]
            marks.append((FLESH, cut(begin, stop, offset, thin)))
    reach = min(int(max(length * 0.25, 1.4) / STEP) + 2, count)
    thick = [h * lerp(0.86, 0.12, i / reach) for i, h in enumerate(half[:reach])]
    marks.append((WET, cut(0, reach, 0.0, thick)))
    if rests:
        marks.append((WET, [blob(spine[-1], half[-1] * 0.92, seed + 9)]))
    return marks


def ring(center, radius, seed):
    """A circle that winds outwards and laps its own start."""
    points = arc(center, radius, 0, 360)[:-1]
    size = len(points)
    line = []
    for i in range(size + 3):
        x, y = points[(i + size * 5 // 8) % size]
        grow = lerp(0.95, 1.08, i / (size + 2))
        line.append((center[0] + (x - center[0]) * grow, center[1] + (y - center[1]) * grow))
    return stroke(line, seed)


def outline(points, seed):
    """A closed outline whose corners do not quite meet."""
    size = len(points)
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    width = min(STROKE, min(max(xs) - min(xs), max(ys) - min(ys)) * 0.42)
    around = list(points) + [points[0]]
    if size > 8 or sum(math.dist(a, b) for a, b in zip(around, around[1:])) < 12:
        around[-1] = beyond(around[-2], around[-1], 0.5 * lattice(seed, 60))
        return stroke(around, seed, width)
    # Two strokes from the same corner, one down each side.
    turn = size // 2
    one, two = around[:turn + 1], around[turn:][::-1]
    one[-1] = beyond(one[-2], one[-1], 0.45 + 0.4 * lattice(seed, 61))
    two[-1] = beyond(two[-2], two[-1], 0.1 + 0.4 * lattice(seed, 62))
    two[0] = beyond(two[1], two[0], 0.3 * lattice(seed, 63))
    return stroke(one, seed, width) + stroke(two, seed + 101, width)


def beyond(a, b, past):
    """The point `past` further than b on the way from a."""
    length = math.dist(a, b) or 1.0
    return (b[0] + (b[0] - a[0]) / length * past, b[1] + (b[1] - a[1]) / length * past)


def skin(points, seed, inset, rough):
    """The outline of a filled shape as a puddle would hold it."""
    ring, length = resample(list(points) + [points[0]])
    ring = soften(ring[:-1], True, 2)
    size = len(ring)
    area = sum(ring[i - 1][0] * ring[i][1] - ring[i][0] * ring[i - 1][1] for i in range(size))
    sign = 1 if area > 0 else -1
    out = []
    # The noise runs around a circle so that it meets itself.
    turn = length / 1.6 / (2 * math.pi)
    for i, (x, y) in enumerate(ring):
        a, b = ring[i - 1], ring[(i + 1) % size]
        reach = math.dist(a, b) or 1.0
        nx, ny = (b[1] - a[1]) / reach * sign, (a[0] - b[0]) / reach * sign
        angle = 2 * math.pi * i / size
        wave = noise(seed, 40 + turn * math.cos(angle)) + noise(seed + 1, 40 + turn * math.sin(angle))
        push = rough * wave - inset
        out.append((x + nx * push, y + ny * push))
    return out


def fill(points, seed):
    """A shape filled with the finger: thin inside, thick where it pooled at the rim."""
    xs, ys = [p[0] for p in points], [p[1] for p in points]
    wide, high = max(xs) - min(xs), max(ys) - min(ys)
    short, long = min(wide, high), max(wide, high)
    if len(points) == 4 and long > short * 1.6 and short < 4.0:
        # One swipe along the longer side.
        inset = short * 0.36
        if wide > high:
            middle = (min(ys) + max(ys)) / 2
            line = [(min(xs) + inset, middle), (max(xs) - inset, middle)]
        else:
            middle = (min(xs) + max(xs)) / 2
            line = [(middle, min(ys) + inset), (middle, max(ys) - inset)]
        return stroke(line, seed, short)
    if short < 2.0:
        return [(WET, [blob(((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2), short / 2, seed)])]
    rim = min(short * 0.2, 1.0)
    outside = skin(points, seed, -0.1, 0.17)
    inside = skin(points, seed + 20, rim, rim * 0.45)
    marks = [(FILM, [outside]), (WET, [skin(points, seed, 0.02, 0.17), inside[::-1]])]
    if short > 5.0:
        marks += smear(points, seed)
    else:
        marks.append((FLESH, [skin(points, seed + 4, rim * 0.6, 0.1)]))
    return marks


def smear(points, seed):
    """Back and forth across a large shape until it is nearly covered."""
    marks = []
    ys = [p[1] for p in points]
    gap = 1.9
    rows = max(round((max(ys) - min(ys)) / gap), 1)
    for row in range(rows):
        y = min(ys) + (row + 0.5) * (max(ys) - min(ys)) / rows
        cuts = []
        for a, b in zip(points, points[1:] + points[:1]):
            if (a[1] <= y) != (b[1] <= y):
                cuts.append(a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]))
        cuts.sort()
        for left, right in zip(cuts[::2], cuts[1::2]):
            if right - left < 2.4:
                continue
            line = [(left + 1.0, y + 0.2 * lattice(seed, row + 50)), (right - 1.0, y + 0.3 * lattice(seed, row))]
            if row % 2:
                line.reverse()
            marks += [m for m in stroke(line, seed + 11 * (row + 1), gap * 0.95) if m[0] == FLESH]
    return marks


def dashed(points, seed):
    """A closed outline in dabs."""
    ring, length = resample(list(points) + [points[0]])
    marks = []
    count = max(round(length / DASH), 4)
    for i in range(count):
        begin = int(i * (len(ring) - 1) / count)
        stop = int((i + 0.56) * (len(ring) - 1) / count)
        marks += stroke(ring[begin:max(stop, begin + 1) + 1], seed + 13 * i, STROKE * 0.95)
    return marks


def drip(start, length, seed):
    """A run of blood that ends in a heavy bead."""
    x, y = start
    steps = max(int(length / STEP), 4)
    line = [(x + 0.1 * noise(seed, i / 3), y + length * i / steps) for i in range(steps + 1)]
    half = []
    for i in range(steps + 1):
        t = i / steps
        half.append(0.33 + 0.5 * math.exp(-((t * length / 0.5) ** 2)) + 0.32 * ramp(0.5, 0.95, t))
    return [(WET, [ribbon(line, normals(line), half, half)])]


def layers(marks):
    """Joins the marks of each thickness, thinnest first. Every outline runs the
    same way round, so where two overlap they add up instead of cancelling."""
    joined = {}
    for alpha, outlines in marks:
        for index, outline in enumerate(outlines):
            area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
            hole = index > 0
            joined.setdefault(alpha, []).append(outline if (area > 0) != hole else outline[::-1])
    return sorted(joined.items())


# The kinds of marks a skeleton is made of, on the 24 unit grid.


def line(*points):
    return lambda seed: stroke(brushed(points), seed)


def curve(center, radius, begin, end):
    return lambda seed: stroke(brushed(arc(center, radius, begin, end)), seed)


def circle(center, radius):
    return lambda seed: ring(brushed([center])[0], radius * BRUSH_GRID / GRID, seed)


def box(*points):
    return lambda seed: outline(brushed(points), seed)


def solid(*points):
    return lambda seed: fill(brushed(points), seed)


def dot(center, radius):
    return lambda seed: fill(brushed(arc(center, radius, 0, 360)[:-1]), seed)


def dabs(*points):
    return lambda seed: dashed(brushed(points), seed)


def run(start, length):
    return lambda seed: drip(brushed([start])[0], length * BRUSH_GRID / GRID, seed)


def brushed(points):
    return [(x * BRUSH_GRID / GRID, y * BRUSH_GRID / GRID) for x, y in points]


def rect(left, top, right, bottom):
    return (left, top), (right, top), (right, bottom), (left, bottom)


PAGE = [box((5, 2.5), (14, 2.5), (19, 7.5), (19, 21.5), (5, 21.5)), line((14, 2.5), (14, 7.5), (19, 7.5))]
WINDOW = box(*rect(3, 3.5, 21, 20.5))
STAR = [(12 + r * math.sin(math.pi * i / 5), 12.75 - r * math.cos(math.pi * i / 5))
        for i, r in enumerate([10.5, 4.5] * 5)]
SPEAKER = solid((2, 9), (6, 9), (11.5, 4.5), (11.5, 19.5), (6, 15), (2, 15))
GLASS = [circle((10.25, 10.25), 7), line((15.75, 15.75), (21.5, 21.5))]

ICONS = {
    "arrow-down": [line((12, 3.5), (12, 20)), line((5, 13), (12, 20.5), (19, 13))],
    "arrow-up": [line((12, 20.5), (12, 4)), line((5, 11), (12, 3.5), (19, 11))],
    "asterisk": [line((12, 4), (12, 20)), line((5, 8), (19, 16)), line((19, 8), (5, 16))],
    "ban": [circle((12, 12), 8.75), line((6, 6), (18, 18))],
    "book-open": [box((2, 4), (10, 4), (12, 6.5), (12, 21), (9.5, 18.5), (2, 18.5)),
                  line((12, 6.5), (14, 4), (22, 4), (22, 18.5), (14.5, 18.5), (12, 21))],
    "calendar": [box(*rect(3, 5, 21, 21)), line((3.5, 10.5), (20.5, 10.5)), line((8, 1.75), (8, 6.5)),
                 line((16, 1.75), (16, 6.5)), dot((7.75, 15.75), 1.25), dot((12, 15.75), 1.25), dot((16.25, 15.75), 1.25)],
    "case-sensitive": [line((1.5, 19), (6.5, 5), (11.5, 19)), line((3.5, 14), (9.5, 14)),
                       curve((17, 15), 3.75, 0, 360), line((21, 10.5), (21, 19.5))],
    "check": [line((3.5, 12.5), (9, 18.75), (20.5, 5))],
    "chevron-down": [line((4.5, 8), (12, 16.25), (19.5, 8))],
    "chevron-left": [line((16, 4.5), (7.75, 12), (16, 19.5))],
    "chevron-right": [line((8, 4.5), (16.25, 12), (8, 19.5))],
    "chevron-up": [line((4.5, 16), (12, 7.75), (19.5, 16))],
    "chevrons-up-down": [line((6, 9), (12, 3), (18, 9)), line((6, 15), (12, 21), (18, 15))],
    "circle-check": [circle((12, 12), 9), line((7.25, 12.25), (11, 16), (17, 8.5))],
    "circle-x": [circle((12, 12), 9), line((8.25, 8.25), (15.75, 15.75)), line((15.75, 8.25), (8.25, 15.75))],
    "close": [line((5, 5), (19, 19)), line((19, 5), (5, 19))],
    "copy": [box(*rect(8.5, 8.5, 21.5, 21.5)), line((15.5, 3), (3, 3), (3, 15.5))],
    "delete": [box((9, 4.5), (22, 4.5), (22, 19.5), (9, 19.5), (2, 12)), line((12, 9), (18, 15)), line((18, 9), (12, 15))],
    "ellipsis": [dot((4.5, 12), 2), dot((12, 12), 2), dot((19.5, 12), 2)],
    "eraser": [box((2.5, 14.5), (13, 4), (21, 12), (12.5, 20.5), (8, 20.5)), line((8, 9.5), (16, 17.25)),
               line((12.5, 20.75), (21.5, 20.75))],
    "external-link": [line((10.5, 5), (3, 5), (3, 21), (19, 21), (19, 13.5)), line((10.5, 13.5), (20.5, 3.5)),
                      line((14, 3), (21, 3), (21, 10))],
    "eye": [line((1.5, 12), (5, 7.5), (9, 5.25), (12, 4.75), (15, 5.25), (19, 7.5), (22.5, 12)),
            line((1.5, 12), (5, 16.5), (9, 18.75), (12, 19.25), (15, 18.75), (19, 16.5), (22.5, 12)), dot((12, 12), 3)],
    "eye-off": [line((1.5, 12), (5, 7.5), (9, 5.25), (12, 4.75), (15, 5.25), (19, 7.5), (22.5, 12)),
                line((1.5, 12), (5, 16.5), (9, 18.75), (12, 19.25), (15, 18.75), (19, 16.5), (22.5, 12)),
                line((3.5, 2.5), (20.5, 21.5))],
    "file": PAGE,
    "inbox": [line((2.5, 12.5), (8, 12.5), (10, 16), (14, 16), (16, 12.5), (21.5, 12.5)),
              box((6, 4), (18, 4), (21.5, 12.5), (21.5, 20), (2.5, 20), (2.5, 12.5))],
    "info": [circle((12, 12), 9), line((12, 12.25), (12, 17)), dot((12, 7), 1.4)],
    "inspector": [line((10, 20.5), (3.5, 20.5), (3.5, 3.5), (20.5, 3.5), (20.5, 10)),
                  solid((10, 10), (21.5, 14), (16.5, 16.5), (14, 21.5))],
    "loader": [line((12, 1.75), (12, 6.5)), line((19.25, 4.75), (16, 8)), line((22.25, 12), (17.5, 12)),
               line((19.25, 19.25), (16, 16)), line((12, 22.25), (12, 17.5)), line((4.75, 19.25), (8, 16)),
               line((1.75, 12), (6.5, 12)), line((4.75, 4.75), (8, 8))],
    "maximize": [line((9, 3), (3, 3), (3, 9)), line((15, 3), (21, 3), (21, 9)),
                 line((21, 15), (21, 21), (15, 21)), line((9, 21), (3, 21), (3, 15))],
    "mic": [solid(*rect(9.25, 1.75, 14.75, 14)), line((4.75, 10.5), (5.5, 14), (8, 16.75), (12, 17.75), (16, 16.75), (18.5, 14), (19.25, 10.5)),
            line((12, 17.75), (12, 22.25))],
    "minimize": [line((9, 2.5), (9, 9), (2.5, 9)), line((15, 2.5), (15, 9), (21.5, 9)),
                 line((21.5, 15), (15, 15), (15, 21.5)), line((9, 21.5), (9, 15), (2.5, 15))],
    "minus": [line((4, 12), (20, 12))],
    "paintbrush": [line((21, 2.5), (11, 13)), solid((10.5, 11), (13.5, 14), (11, 19), (3, 21.5), (5.5, 14)),
                   run((5, 20), 3)],
    "panel-bottom": [WINDOW, line((3.5, 14.5), (20.5, 14.5))],
    "panel-bottom-open": [WINDOW, line((3.5, 15.5), (20.5, 15.5)), line((8.5, 11.5), (12, 8), (15.5, 11.5))],
    "panel-left": [WINDOW, line((9, 4), (9, 20))],
    "panel-left-close": [WINDOW, line((8.5, 4), (8.5, 20)), line((16.5, 8.5), (13, 12), (16.5, 15.5))],
    "panel-left-open": [WINDOW, line((8.5, 4), (8.5, 20)), line((13, 8.5), (16.5, 12), (13, 15.5))],
    "panel-right": [WINDOW, line((15, 4), (15, 20))],
    "panel-right-close": [WINDOW, line((15.5, 4), (15.5, 20)), line((7.5, 8.5), (11, 12), (7.5, 15.5))],
    "panel-right-open": [WINDOW, line((15.5, 4), (15.5, 20)), line((11, 8.5), (7.5, 12), (11, 15.5))],
    "pencil": [box((2.5, 21.5), (4, 15.5), (17, 2.5), (21.5, 7), (8.5, 20)), line((13.5, 6), (18, 10.5))],
    "plus": [line((12, 4), (12, 20)), line((4, 12), (20, 12))],
    "refresh-cw": [curve((12, 12), 8.5, 190, 325), solid((21.75, 2.5), (21.75, 9.75), (14.5, 9.75)),
                   curve((12, 12), 8.5, 10, 145), solid((2.25, 21.5), (2.25, 14.25), (9.5, 14.25))],
    "replace": [solid(*rect(2.5, 2.5, 9.5, 9.5)), box(*rect(14, 14, 21.5, 21.5)),
                line((13.5, 4.5), (19, 4.5), (19, 10.5)), line((10.5, 19.5), (5, 19.5), (5, 13.5))],
    "scissors": [circle((5.5, 5.5), 3.25), circle((5.5, 18.5), 3.25), line((8, 7.75), (21.5, 19.5)), line((8, 16.25), (21.5, 4.5))],
    "search": GLASS,
    "sort-ascending": [line((6, 10), (12, 3.5), (18, 10)), dot((12, 18.5), 1.5)],
    "sort-descending": [line((6, 14), (12, 20.5), (18, 14)), dot((12, 5.5), 1.5)],
    "square": [box(*rect(3.5, 3.5, 20.5, 20.5))],
    "square-dashed-mouse-pointer": [dabs(*rect(3, 3, 19, 19)), solid((10.5, 10.5), (22.5, 14.5), (17, 17), (14.5, 22.5))],
    "star": [box(*STAR)],
    "star-fill": [solid(*STAR)],
    "triangle-alert": [box((12, 2.5), (22.5, 21), (1.5, 21)), line((12, 9), (12, 14)), dot((12, 17.5), 1.3)],
    "undo-2": [line((9, 3), (3, 9), (9, 15)),
               line((3, 9), (14, 9), (18, 10.25), (20.5, 13), (20.5, 16.5), (18, 19.5), (14, 20.75), (10.5, 20.75))],
    "user": [circle((12, 7), 4.25), line((3.75, 21.5), (4.75, 17.5), (8, 15), (12, 14.5), (16, 15), (19.25, 17.5), (20.25, 21.5))],
    "volume-x": [SPEAKER, line((15.5, 8.5), (22, 15.5)), line((22, 8.5), (15.5, 15.5))],
    "window-close": [line((5.5, 5.5), (18.5, 18.5)), line((18.5, 5.5), (5.5, 18.5))],
    "window-maximize": [box(*rect(5, 5, 19, 19))],
    "window-minimize": [line((5, 12.5), (19, 12.5))],
    "window-restore": [box(*rect(4, 8, 16, 20)), line((8, 4.25), (20, 4.25), (20, 16))],
    "zoom-in": GLASS + [line((10.25, 7), (10.25, 13.5)), line((7, 10.25), (13.5, 10.25))],
}


def draw(name):
    """The layers of an icon, on the brush's grid."""
    marks = []
    for index, mark in enumerate(ICONS[name]):
        marks += mark(fnv(f"{name}{index}"))
    ends = [value for _, outlines in marks for outline in outlines for point in outline for value in point]
    if min(ends) < -BLEED or max(ends) > BRUSH_GRID + BLEED:
        sys.exit(f"{name} is cut off: it reaches from {min(ends):.2f} to {max(ends):.2f}")
    return layers(marks)


def svg(name):
    """The icon as a file: curves through the middle of each side of the
    outlines, in whole numbers, each relative to the one before."""
    def at(point):
        return tuple(round(value * PRECISION) for value in point)

    parts = []
    for alpha, outlines in draw(name):
        data = ""
        for outline in outlines:
            ends = [at(lerp_point(a, b)) for a, b in zip(outline, outline[1:] + outline[:1])]
            here = ends[-1]
            data += f"M{here[0]} {here[1]}"
            for corner, end in zip(map(at, outline), ends):
                steps = corner[0] - here[0], corner[1] - here[1], end[0] - here[0], end[1] - here[1]
                data += "q" + " ".join(map(str, steps)).replace(" -", "-")
                here = end
            data += "z"
        parts.append(f'<path opacity="{alpha}" d="{data}"/>')
    edge = round(BLEED * PRECISION)
    side = round(BRUSH_GRID * PRECISION) + 2 * edge
    size = f'width="{GRID:.0f}" height="{GRID:.0f}" viewBox="{-edge} {-edge} {side} {side}"'
    return f'<svg xmlns="http://www.w3.org/2000/svg" {size}>\n' + "\n".join(parts) + "\n</svg>\n"


def lerp_point(a, b):
    return (a[0] + b[0]) / 2, (a[1] + b[1]) / 2


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else OUTPUT
    folder.mkdir(parents=True, exist_ok=True)
    for name in ICONS:
        (folder / f"{name}.svg").write_text(svg(name))
    print(f"{len(ICONS)} icons in {folder}")


if __name__ == "__main__":
    main()
