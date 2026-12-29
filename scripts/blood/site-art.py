#!/usr/bin/env python3
"""Paints every blood mark of the website into site/src/assets/blood.

    python scripts/blood/site-art.py            all of them
    python scripts/blood/site-art.py mark pool  only these

Needs numpy, scipy and Pillow. Each mark comes in four files: for the dark room
and for gauze, and in a wide and a narrow cut. Positions are in units: 1440 to
the width of a wide page, 390 to the width of a phone.
"""

from __future__ import annotations

import sys
from collections.abc import Callable
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from functools import partial
from pathlib import Path

import numpy as np
from liquid import CLOTH, ROOM, Field, Light, Point, Sheet, paint, save, smooth_min, smoothstep
from PIL import Image

OUT = Path(__file__).resolve().parents[2] / "site/src/assets/blood"
LIGHTS = {"room": ROOM, "gauze": CLOTH}
WORKERS = 4


@dataclass(frozen=True)
class Cut:
    """One of the two sizes every mark is painted at."""

    name: str
    width: float
    thread: float
    """Where the thread runs, from the left edge."""
    radius: float
    density: float
    depth: float
    rough: float

    @property
    def m(self) -> float:
        """Size of a finger next to the wide cut."""
        return self.radius / WIDE.radius

    def sheet(self, height: float, seed: int, width: float | None = None, wrap: bool = False) -> Sheet:
        return Sheet(width or self.width, height, self.density, seed, wrap)


WIDE = Cut("wide", 1440, 1400, 8.5, 2, 11, 1.0)
NARROW = Cut("narrow", 390, 377, 4.0, 3, 5.4, 0.55)
CUTS = (WIDE, NARROW)
STRIPS = (76, 26)
"""--stem in site/src/styles/tokens.css."""


@dataclass
class Mark:
    sheet: Sheet
    wet: Field
    dry: Field | None = None
    shade: float = 1.0
    fresh: float = 1.0
    """How much brighter it is in the dark room. A control needs 3:1 there."""
    streak: tuple[float, float] = (26, 1.1)
    depth: float | None = None
    ran_out: Field | None = None
    mirror: Field | None = None
    bump: float = 1.0
    margin: float = 0


def join(cut: Cut, height: float, bends: list[Point] | None = None) -> list[Point]:
    """The thread through a mark. It enters and leaves straight, at its own width."""
    x, r = cut.thread, cut.radius
    middle = bends or []
    return [(x, -30, r), (x, 0, r), (x, 8 * cut.m, r), *middle, (x, height - 8 * cut.m, r), (x, height, r), (x, height + 30, r)]


def still(cut: Cut, sheet: Sheet, top: bool = True) -> Field:
    """Keeps the hand steady where the thread meets the next picture."""
    reach = 26 * cut.m
    calm = smoothstep(0, reach, sheet.height - sheet.y)
    if top:
        calm = calm * smoothstep(0, reach, sheet.y)
    near = smoothstep(4 * cut.radius, 2.2 * cut.radius, np.abs(sheet.x - cut.thread))
    return 1 - near * (1 - calm)


def spatter(sheet: Sheet, field: Field, count: int, size: float, seed: int, clear: float) -> Field:
    """Small drops that landed near the mark but not on it."""
    rng = np.random.default_rng((sheet.seed, seed))
    spots = []
    while len(spots) < count:
        x, y = rng.uniform(4, sheet.width - 4), rng.uniform(4, sheet.height - 4)
        gap = field[int(y * sheet.work), int(x * sheet.work)]
        # The page shows the strip around the thread by itself: no drop on its edge.
        split = min(abs(x - (sheet.width - strip)) for strip in STRIPS)
        if clear < gap < clear * 9 and split > 2 * size + 4:
            spots.append((x, y, size * rng.uniform(0.35, 1) ** 1.6 + 0.6))
    return sheet.drops(field, spots)


def run(x: float, y: float, length: float, r: float, seed: int) -> list[Point]:
    """A run of blood: thick where it leaves, thin on the way, a bead at its end."""
    rng = np.random.default_rng(seed)
    sway = lambda: rng.uniform(-0.28, 0.28) * r
    return [
        (x, y, 1.75 * r),
        (x + sway(), y + 0.16 * length, 1.2 * r),
        (x + sway(), y + 0.42 * length, 0.82 * r),
        (x + sway(), y + 0.72 * length, 0.8 * r),
        (x + sway(), y + 0.9 * length, 1.15 * r),
        (x + sway(), y + length, 1.42 * r),
    ]


def staircase(sheet: Sheet, cut: Cut, notes: list[tuple[float, float, float]], half: float) -> Field:
    """Notes that run onto each other, as in the mark: x0, x1 and y of each."""
    rng = np.random.default_rng((sheet.seed, 5))
    field = sheet.blank()
    for x0, x1, y in notes:
        bar = sheet.bar(x0, x1, y, half * rng.uniform(0.98, 1.12), half * rng.uniform(0.84, 0.98), rng.uniform(-3, 3) * cut.m)
        field = smooth_min(field, bar, 8 * cut.m)
    for (_, right, y), (left, _, below) in zip(notes[:-1], notes[1:]):
        x = (right + left) / 2
        top, bottom = min(y, below), max(y, below)
        r = half * 0.42
        steps = [(x, top + 0.3 * half, r * 1.5), (x + r * 0.2, (top + bottom) / 2, r), (x, bottom, r * 1.35)]
        field = sheet.stroke(steps, field, 13 * cut.m)
    return field


def mark(cut: Cut) -> Mark:
    """The app's mark, wide enough to write under. Its right leg is the thread."""
    if cut == WIDE:
        height, half = 610, 27
        notes = [(40, 352, 204), (322, 612, 96), (582, 858, 186), (828, 1118, 92), (1088, 1424, 200)]
        legs = [run(74, 218, 368, 10.5, 3), run(716, 204, 122, 5.2, 4), run(938, 112, 74, 3.6, 8), run(268, 222, 58, 3.4, 9)]
    else:
        height, half = 330, 11
        notes = [(5, 98, 78), (88, 168, 38), (158, 234, 70), (224, 304, 36), (294, 385, 76)]
        legs = [run(14, 84, 214, 4.2, 3), run(196, 78, 36, 2.4, 4), run(262, 44, 24, 1.7, 8)]
    sheet = cut.sheet(height, 13)
    wet = staircase(sheet, cut, notes, half)
    for leg in legs:
        wet = sheet.stroke(leg, wet, 13 * cut.m)
    x, r, y = cut.thread, cut.radius, notes[-1][2]
    down = [(x, y, 2 * r), (x + 0.2 * r, y + 5 * r, 1.45 * r), (x - 0.1 * r, y + 11 * r, 1.1 * r), (x, height - 60 * cut.m, r), (x, height, r), (x, height + 30, r)]
    wet = sheet.stroke(down, wet, 15 * cut.m)
    wet = sheet.rough(wet, cut.rough, still(cut, sheet, top=False))
    wet = spatter(sheet, wet, 16 if cut == WIDE else 8, 5.5 * cut.m, 1, 14 * cut.m)
    # Where the finger ran out before the blood did.
    dry, ran_out = sheet.blank(), np.zeros(sheet.x.shape)
    for x0, x1, y in notes[:-1]:
        reach = 150 * cut.m
        tail = sheet.bar(x1 - 40 * cut.m, x1 + reach, y - 2 * cut.m, half * 0.86, half * 0.7, 7 * cut.m)
        ran_out = np.where(tail < 12 * cut.m, np.clip((sheet.x - x1) / reach, 0, 1), ran_out)
        dry = np.minimum(dry, tail)
    return Mark(sheet, wet, sheet.rough(dry, cut.rough), depth=cut.depth * 1.6, ran_out=ran_out, streak=(34, 1.5))


def steps(cut: Cut) -> Mark:
    """Sixteen steps dabbed by a fingertip. The ones that sound are wet."""
    height = 176 if cut == WIDE else 84
    sheet = cut.sheet(height, 27)
    rng = np.random.default_rng(27)
    wide = cut == WIDE
    first, pitch, gap = (92, 74, 20) if wide else (17, 20.2, 5)
    half_w, half_h = (27, 36) if wide else (7, 12.5)
    middle = height * 0.46
    wet, dry = sheet.stroke(join(cut, height)), sheet.blank()
    ends = first + 15 * pitch + 3 * gap
    # One finger drags across, out of the thread and through every step.
    drag = [(cut.thread, middle + 30 * cut.m, 6 * cut.m), (cut.thread - 26 * cut.m, middle + 8 * cut.m, 4.4 * cut.m), (ends, middle, 3.4 * cut.m)]
    drag += [(ends - i * (ends - first) / 9, middle + rng.uniform(-4, 4) * cut.m, (3 - 0.2 * i) * cut.m) for i in range(1, 10)]
    dry = sheet.stroke(drag, dry)
    lit = {0, 3, 4, 8, 11, 12, 14}
    for i in range(16):
        x = first + i * pitch + (i // 4) * gap + rng.uniform(-2, 2) * cut.m
        y = middle + rng.uniform(-3, 3) * cut.m
        a, b, turn = half_w * rng.uniform(0.94, 1.06), half_h * rng.uniform(0.94, 1.06), rng.uniform(-7, 7)
        dab = 0.3 * sheet.ellipse(x, y, a, b, turn) + 0.7 * sheet.bar(x - a, x + a, y, b, b * 0.95, turn * 0.6 * cut.m)
        if i in lit:
            wet = np.minimum(wet, dab)
            if i in {0, 4, 11}:
                wet = sheet.stroke(run(x + rng.uniform(-6, 6) * cut.m, y + b * 0.6, (height - y - b) * rng.uniform(0.5, 0.85), 2.7 * cut.m, i), wet, 9 * cut.m)
        else:
            dry = np.minimum(dry, dab)
    wet = sheet.stroke([(cut.thread, middle + 26 * cut.m, 11 * cut.m), (cut.thread, middle + 38 * cut.m, 12 * cut.m)], wet, 14 * cut.m)
    wet = sheet.rough(wet, cut.rough * 0.9, still(cut, sheet))
    wet = spatter(sheet, wet, 9 if wide else 4, 4 * cut.m, 1, 12 * cut.m)
    return Mark(sheet, wet, sheet.rough(dry, cut.rough), streak=(2.2, 9))


def notes(cut: Cut) -> Mark:
    """A melody in the piano roll, stepping out of the thread."""
    wide = cut == WIDE
    height, half, row = (330, 16, 34) if wide else (158, 6.6, 15)
    sheet = cut.sheet(height, 41)
    top = 2.0 * row
    if wide:
        plan = [(1420, 1236, 3), (1254, 1092, 1), (1106, 1010, 2), (1026, 846, 4), (862, 770, 3), (786, 574, 0), (592, 492, 2), (508, 330, 5), (346, 236, 4), (252, 74, 6)]
    else:
        plan = [(384, 322, 3), (328, 276, 1), (282, 238, 3), (244, 186, 4), (192, 142, 1), (148, 96, 3), (102, 14, 5)]
    # Written from the thread outwards, so the list runs right to left.
    bars = [(x1, x0, top + r * row * 0.98) for x0, x1, r in plan][::-1]
    wet = staircase(sheet, cut, bars, half)
    wet = sheet.stroke(join(cut, height), wet, 14 * cut.m)
    for i, (x0, x1, y) in enumerate(bars):
        if i % 3 == 0:
            wet = sheet.stroke(run(x0 + 0.3 * (x1 - x0), y + 0.4 * half, min(0.5 * height, height - y - half) * 0.72, 3.8 * cut.m, i + 60), wet, 10 * cut.m)
    wet = sheet.rough(wet, cut.rough, still(cut, sheet))
    wet = spatter(sheet, wet, 10 if wide else 5, 4 * cut.m, 1, 12 * cut.m)
    # The rows, scratched in with what had already dried.
    dry = sheet.blank()
    rng = np.random.default_rng(6)
    for i in range(8):
        y = top + (i - 0.5) * row * 0.98
        ends = (rng.uniform(20, 60) * cut.m * 1.4, cut.thread - rng.uniform(30, 70) * cut.m)
        line = [(x, y + rng.uniform(-1.6, 1.6) * cut.m, rng.uniform(0.5, 1.25) * max(cut.m, 0.7)) for x in np.linspace(*ends, 9)]
        dry = sheet.stroke(line, dry)
    return Mark(sheet, wet, dry)


def wave(cut: Cut, flat: bool = False) -> Mark:
    """A waveform: strokes up and down through one line, hit after hit."""
    wide = cut == WIDE
    height, pitch = (300, 10.4) if wide else (136, 5.4)
    sheet = cut.sheet(height, 58)
    rng = np.random.default_rng(58)
    left = 66 if wide else 14
    middle = height * 0.48
    right = cut.thread - 26 * cut.m
    count = int((right - left) / pitch)
    line = [(cut.thread, middle, 1.5 * cut.radius), (right, middle, 5 * cut.m)]
    line += [(right - (i + 1) * (right - left) / 14, middle + rng.uniform(-1.4, 1.4) * cut.m, (3.8 - 0.12 * i) * cut.m) for i in range(14)]
    wet = sheet.stroke(line, sheet.stroke(join(cut, height)), 14 * cut.m)
    peak = height * 0.42
    beat = 24 if wide else 17
    for i in range(count):
        x = right - i * pitch
        step = count - 1 - i
        hit = step % beat
        loud = [1.0, 0.6, 0.9, 0.48][(step // beat) % 4]
        size = loud * np.exp(-hit / 6.5) + 0.3 * loud * np.exp(-(((hit - 0.55 * beat) / 3.2) ** 2)) + 0.07
        if flat:
            size *= np.exp(-((i / count) * 4.6) ** 1.6)
        tall = peak * min(size, 1) * rng.uniform(0.7, 1.08)
        if tall < 3.5 * cut.m:
            continue
        lean, r = rng.uniform(-1.6, 1.6) * cut.m, rng.uniform(3.2, 4.4) * cut.m
        wet = sheet.stroke([(x + lean, middle - tall, r * 0.72), (x, middle, r), (x - lean, middle + tall * rng.uniform(0.8, 1), r * 0.8)], wet, 5 * cut.m)
    wet = sheet.rough(wet, cut.rough * 0.7, still(cut, sheet))
    wet = spatter(sheet, wet, 10 if wide else 4, 3.6 * cut.m, 1, 10 * cut.m)
    return Mark(sheet, wet, depth=cut.depth * 0.8)


def silence(cut: Cut) -> Mark:
    """The same waveform, once nothing is left to play."""
    return wave(cut, flat=True)


def faders(cut: Cut) -> Mark:
    """Mixer faders. One stroke through their caps draws the automation."""
    wide = cut == WIDE
    height = 330 if wide else 160
    sheet = cut.sheet(height, 73)
    rng = np.random.default_rng(73)
    count = 11 if wide else 7
    left, right = (110, 1300) if wide else (26, 340)
    top, bottom = height * 0.09, height * 0.93
    levels = [0.62, 0.34, 0.46, 0.2, 0.52, 0.38, 0.7, 0.3, 0.44, 0.24, 0.5][-count:]
    wet, dry = sheet.stroke(join(cut, height)), sheet.blank()
    caps = []
    for i, level in enumerate(levels):
        x = left + i * (right - left) / (count - 1) + rng.uniform(-3, 3) * cut.m
        y = top + level * (bottom - top)
        caps.append((x, y))
        groove = [(x + rng.uniform(-1.5, 1.5) * cut.m, t, rng.uniform(1.7, 2.7) * cut.m) for t in np.linspace(top, bottom, 6)]
        dry = sheet.stroke(groove, dry)
    line = [(cut.thread, caps[-1][1] - 24 * cut.m, 1.3 * cut.radius), (cut.thread - 28 * cut.m, caps[-1][1] - 8 * cut.m, 4.2 * cut.m)]
    line += [(x, y, 3.1 * cut.m) for x, y in reversed(caps)]
    wet = sheet.stroke(line, wet, 9 * cut.m)
    for i, (x, y) in enumerate(caps):
        a = (34 if wide else 15) * rng.uniform(0.92, 1.08)
        cap = sheet.bar(x - a, x + a, y, 14.5 * cut.m, 13 * cut.m, rng.uniform(-4, 4) * cut.m)
        wet = smooth_min(wet, cap, 8 * cut.m)
        wet = sheet.stroke(run(x + rng.uniform(-8, 8) * cut.m, y + 6 * cut.m, (bottom - y) * rng.uniform(0.45, 0.9), 3.9 * cut.m, i + 20), wet, 11 * cut.m)
    wet = sheet.rough(wet, cut.rough * 0.9, still(cut, sheet))
    wet = spatter(sheet, wet, 9 if wide else 4, 4 * cut.m, 1, 12 * cut.m)
    return Mark(sheet, wet, dry, streak=(1.1, 20))


def opening(cut: Cut) -> Mark:
    """The last two notes of the mark, for the head of the other pages."""
    if cut == WIDE:
        height, half = 330, 27
        bars = [(842, 1130, 66), (1098, 1424, 176)]
        extra = [run(900, 84, 96, 4.6, 8), run(1160, 196, 70, 3.8, 5)]
    else:
        height, half = 128, 10
        bars = [(212, 304, 24), (294, 385, 62)]
        extra = [run(232, 30, 40, 2.2, 8)]
    sheet = cut.sheet(height, 13)
    wet = staircase(sheet, cut, bars, half)
    for leg in extra:
        wet = sheet.stroke(leg, wet, 13 * cut.m)
    x, r, y = cut.thread, cut.radius, bars[-1][2]
    wet = sheet.stroke([(x, y, 2 * r), (x + 0.2 * r, y + 5 * r, 1.4 * r), (x, height - 5 * r, r), (x, height, r), (x, height + 30, r)], wet, 15 * cut.m)
    wet = sheet.rough(wet, cut.rough, still(cut, sheet, top=False))
    wet = spatter(sheet, wet, 9 if cut == WIDE else 4, 5 * cut.m, 1, 14 * cut.m)
    x1, y = bars[0][0], bars[0][2]
    reach = 190 * cut.m
    dry = sheet.bar(x1 - reach, x1 + 50 * cut.m, y, half * 0.7, half * 0.9, 5 * cut.m)
    ran_out = np.clip((x1 - sheet.x) / reach, 0, 1)
    return Mark(sheet, wet, sheet.rough(dry, cut.rough), depth=cut.depth * 1.6, ran_out=ran_out, streak=(34, 1.5))


def pool(cut: Cut) -> Mark:
    """The end of the thread: the note head of the mark, a whole footer wide."""
    if cut == WIDE:
        width, height, thread = 860, 560, 820
        head = (440, 322, 376, 196, -19)
    else:
        width, height, thread = 390, 268, 377
        head = (206, 160, 172, 86, -19)
    sheet = cut.sheet(height, 90, width)
    m, r = cut.m, cut.radius
    wet = sheet.ellipse(*head) + sheet.noise(60 * m, 60 * m, 9) * 5 * m
    wet = sheet.stroke([(thread, -30, r), (thread, 0, r), (thread, 40 * m, r), (thread - 2 * m, 110 * m, 1.3 * r), (thread - 16 * m, 200 * m, 2.6 * r)], wet, 70 * m)
    calm = 1 - smoothstep(4 * r, 2.2 * r, np.abs(sheet.x - thread)) * (1 - smoothstep(0, 26 * m, sheet.y))
    wet = sheet.rough(wet, cut.rough * 1.2, calm)
    wet = spatter(sheet, wet, 14 if cut == WIDE else 7, 8 * m, 1, 20 * m)
    x, y = head[0] - 0.3 * head[2], head[1] - 0.12 * head[3]
    u = (sheet.x - x + 0.42 * (sheet.y - y) + 4.5 * m * sheet.noise(34 * m, 14 * m, 70)) / (0.4 * head[2])
    v = (sheet.y - y + 0.3 * (sheet.x - x) + 3 * m * sheet.noise(20 * m, 14 * m, 71)) / (0.5 * head[3])
    panes = smoothstep(1, 0.9, np.abs(u)) * smoothstep(1, 0.88, np.abs(v))
    panes *= smoothstep(0.03, 0.09, np.abs(u)) * smoothstep(0.03, 0.1, np.abs(v + 0.1))
    mirror = panes * np.clip(0.16 - 0.06 * v + 0.03 * sheet.noise(40 * m, 30 * m, 72), 0, 1)
    return Mark(sheet, wet, depth=26 * m, mirror=mirror, bump=0.12)


def thread(cut: Cut) -> Mark:
    """The thread itself. It repeats down the page without a seam."""
    width, height = (64, 640) if cut == WIDE else (26, 340)
    sheet = cut.sheet(height, 19, width, wrap=True)
    x, r = width / 2, cut.radius
    y = sheet.y / height * 2 * np.pi
    sway = (1 - np.cos(y)) * 0.32 * np.sin(2 * y + 0.6) * r + np.sin(3 * y) * 0.12 * r * (1 - np.cos(y))
    swell = 1 + 0.16 * (1 - np.cos(y)) * np.sin(2 * y) + 0.1 * np.sin(5 * y) * (1 - np.cos(y)) / 2
    wet = np.abs(sheet.x - x - sway) - r * swell
    calm = smoothstep(0, 26 * cut.m, np.minimum(sheet.y, height - sheet.y))
    return Mark(sheet, sheet.rough(wet, cut.rough * 0.7, calm))


def bead(cut: Cut) -> Mark:
    """The drop at the tip of the thread while the page is being read."""
    width, height = (64, 92) if cut == WIDE else (26, 44)
    sheet = cut.sheet(height, 23, width)
    x, r = width / 2, cut.radius
    drop = [(x, -30, r), (x, 0, r), (x, 0.3 * height, 1.05 * r), (x, 0.55 * height, 1.45 * r), (x, 0.7 * height, 1.62 * r)]
    calm = smoothstep(0, 26 * cut.m, sheet.y)
    return Mark(sheet, sheet.rough(sheet.stroke(drop), cut.rough * 0.4, calm))


def veins(cut: Cut) -> Mark:
    """The path of a tool call: six threads into the server, two out of it."""
    del cut
    sheet = Sheet(1200, 520, 2, 31)
    rng = np.random.default_rng(31)
    wet = sheet.blank()
    middle = (620.0, 270.0)
    for y, join_x in ((100, 545), (168, 505), (236, 465), (304, 465), (372, 505), (440, 545)):
        r = rng.uniform(2.2, 3)
        far = [(-20, y, r), (150, y + rng.uniform(-3, 3), r), (300, y + rng.uniform(-5, 5), r * 0.86), (join_x - 100, y + 0.12 * (middle[1] - y), r)]
        near = [(join_x - 20, y + 0.55 * (middle[1] - y), r * 1.05), (join_x + 40, y + 0.88 * (middle[1] - y), r * 1.25), (*middle, 6)]
        wet = sheet.stroke([*far, *near], wet, 7)
    for y in (150, 390):
        lift = y - middle[1]
        out = [(*middle, 9), (720, middle[1] + 0.06 * lift, 6), (770, middle[1] + 0.4 * lift, 5), (810, y - 0.1 * lift, 4.6), (870, y, 4.2), (1000, y + 2, 4)]
        wet = sheet.stroke(out, wet, 10)
    wet = np.minimum(wet, sheet.ellipse(*middle, 84, 80, 12) + sheet.noise(26, 26, 9) * 4)
    wet = sheet.stroke(run(596, 330, 96, 5, 3), wet, 14)
    wet = sheet.stroke(run(652, 326, 58, 3.6, 4), wet, 12)
    wet = spatter(sheet, sheet.rough(wet, 0.8), 10, 4, 1, 12)
    return Mark(sheet, wet)


def button(cut: Cut) -> Mark:
    """One wet stroke to press. The middle stretches, so it stays plain."""
    del cut
    sheet = Sheet(260, 64, 2, 61)
    wet = sheet.bar(7, 250, 30, 24, 22.5, 2) + sheet.noise(34, 12, 1) * 0.9 + sheet.noise(9, 9, 2) * 0.22
    return Mark(sheet, wet, depth=9, bump=0.25, fresh=1.7, margin=6)


def chip(cut: Cut, shade: float = 1.0, seed: int = 62) -> Mark:
    """A short note to write a name on."""
    del cut
    sheet = Sheet(200, 46, 2, seed)
    wet = sheet.bar(4, 194, 22, 17.5, 16.5, 1) + sheet.noise(30, 9, 1) * 0.7 + sheet.noise(7, 7, 2) * 0.16
    return Mark(sheet, wet, depth=6, bump=0.2, shade=shade, fresh=1.75, margin=5)


def chip_venous(cut: Cut) -> Mark:
    return chip(cut, 0.8, 63)


def chip_clot(cut: Cut) -> Mark:
    return chip(cut, 0.56, 64)


def _border(sheet: Sheet, inset: float, r: float, corner: float) -> Field:
    """A frame drawn with one finger. Its sides repeat, so they start and end true."""
    half_x, half_y = sheet.width / 2, sheet.height / 2
    qx = np.abs(sheet.x - half_x) - half_x + inset + corner
    qy = np.abs(sheet.y - half_y) - half_y + inset + corner
    box = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - corner
    along = np.minimum(np.abs(sheet.x - half_x), np.abs(sheet.y - half_y))
    free = smoothstep(0, 16, np.abs(along - (half_x - 40)))
    sway = sheet.noise(16, 16, 41) * 0.16 * r * free
    swell = 1 + sheet.noise(12, 12, 42) * 0.14 * free
    return np.abs(box + sway) - r * swell


def frame(cut: Cut) -> Mark:
    """What holds a picture of the app: thick clotted blood, almost black."""
    del cut
    sheet = Sheet(240, 240, 2, 65)
    return Mark(sheet, _border(sheet, 17, 7, 9), depth=7, bump=0.3, shade=0.5, margin=8)


def loop(cut: Cut) -> Mark:
    """A thin frame for what can be typed, read or pressed."""
    del cut
    sheet = Sheet(200, 200, 2, 66)
    return Mark(sheet, _border(sheet, 7, 1.6, 9), depth=2.6, bump=0, shade=0.8, fresh=1.75, margin=5)


def rule(cut: Cut) -> Mark:
    """A line across the page, drawn until the finger ran dry."""
    del cut
    sheet = Sheet(1200, 12, 2, 67)
    rng = np.random.default_rng(67)
    line = [(x, 6 + rng.uniform(-1.1, 1.1), 0.5 + 1.1 * (1 - x / 1300) * rng.uniform(0.5, 1.2)) for x in np.linspace(3, 1196, 30)]
    return Mark(sheet, sheet.blank(), sheet.stroke(line), streak=(20, 1))


def underline(cut: Cut) -> Mark:
    """One swipe under a word. The finger ran dry at its end, its start still drips."""
    del cut
    sheet = Sheet(520, 130, 2, 69)
    swipe = [(26, 30, 11), (60, 27, 14.5), (150, 23, 13.5), (270, 20, 12), (380, 19, 11), (470, 21, 9.5), (508, 23, 7)]
    wet = sheet.stroke(swipe)
    for x, length, r, seed in ((74, 74, 4.2, 3), (118, 34, 3.2, 4), (246, 46, 3.4, 9)):
        wet = sheet.stroke(run(x, 31, length, r, seed), wet, 9)
    wet = sheet.rough(wet, 0.8)
    dry = sheet.stroke([(300, 20, 11.5), (420, 20, 11), (500, 24, 8.5), (512, 25, 6)])
    return Mark(sheet, wet, dry, depth=9, streak=(60, 1.3), ran_out=smoothstep(330, 480, sheet.x), margin=4)


def grid(cut: Cut) -> Mark:
    """The piano roll, scratched into the wall before anything was written on it."""
    del cut
    size, cells = 384, 4
    sheet = Sheet(size, size, 1.5, 68, wrap=True)
    cell = size / cells
    dry = sheet.blank()
    for i in range(cells):
        at = (i + 0.5) * cell
        for along, across, salt in ((sheet.x, sheet.y, i), (sheet.y, sheet.x, i + 9)):
            t = along / size * 2 * np.pi
            rng = np.random.default_rng((68, salt))
            wobble = sum(rng.uniform(-1.3, 1.3) * np.sin(k * t + rng.uniform(0, 6)) for k in (1, 2, 3))
            dry = np.minimum(dry, np.abs(across - at - wobble) - 0.9)
    return Mark(sheet, sheet.blank(), dry, streak=(6, 6))


def surface(light_name: str) -> str:
    """The sheet itself: a dark wall or a piece of gauze. It repeats both ways."""
    size = 512
    sheet = Sheet(size, size, 1, 69, wrap=True)
    if light_name == "room":
        tone = 2.6 * sheet.noise(60, 60, 1) + 1.7 * sheet.noise(9, 9, 2) + 1.5 * sheet.noise(0.8, 0.8, 3)
        base, tint = np.array(SURFACE["room"], float), np.array([1.0, 0.24, 0.32])
    else:
        t = 2 * np.pi * 128 / size
        x, y = sheet.x + 0.7 * sheet.noise(3, 30, 4), sheet.y + 0.7 * sheet.noise(30, 3, 5)
        warp, weft = np.cos(x * t), np.cos(y * t)
        tone = 4.2 * np.maximum(warp, weft) * (1 + 0.25 * sheet.noise(2, 2, 6)) - 5
        tone += 1.4 * sheet.noise(60, 60, 7) + 2 * sheet.noise(0.7, 9, 8) * (warp > 0) + 2 * sheet.noise(9, 0.7, 9) * (weft > 0)
        # The same step in every channel. WebP turns a tiny change of color into patches.
        base, tint = np.array(SURFACE["gauze"], float), np.ones(3)
    rgb = np.clip(base + tone[..., None] * tint, 0, 255).round().astype(np.uint8)
    path = OUT / f"sheet-{light_name}.webp"
    Image.fromarray(rgb).save(path, "WEBP", quality=90, method=5)
    return f"{path.name}  {size}x{size}  {path.stat().st_size / 1000:.0f} KB"


SURFACE = {"room": (17, 4, 6), "gauze": (245, 233, 230)}
"""The same colors as --sheet in site/src/styles/tokens.css."""

MARKS: dict[str, Callable[[Cut], Mark]] = {
    f.__name__: f for f in (mark, steps, notes, wave, silence, faders, opening, pool, thread, bead, veins, button, chip, chip_venous, chip_clot, frame, loop, rule, underline, grid)
}
SINGLE = {"veins", "button", "chip", "chip_venous", "chip_clot", "frame", "loop", "rule", "underline", "grid"}
"""Marks with one cut for every page."""


def away_from_joins(cut: Cut, sheet: Sheet, size: tuple[int, int]) -> Image.Image:
    """Black where the thread enters or leaves, so its color matches the next picture."""
    reach = 150 * cut.m
    thread_x = sheet.width - (cut.width - cut.thread)
    near = smoothstep(5 * cut.radius, 3.4 * cut.radius, np.abs(sheet.x - thread_x))
    inside = smoothstep(0.15 * reach, reach, sheet.y) * smoothstep(0.15 * reach, reach, sheet.height - sheet.y)
    mask = Image.fromarray(((1 - near * (1 - inside)) * 255).astype(np.uint8))
    return mask.resize(size, Image.Resampling.BICUBIC)


SHEET = "sheet"


def paint_mark(name: str, cut: Cut, light_name: str) -> str:
    made = MARKS[name](cut)
    light: Light = LIGHTS[light_name]
    painted = partial(
        paint, made.sheet, made.wet, light, dry=made.dry,
        ran_out=made.ran_out, mirror=made.mirror, bump=made.bump, margin=made.margin,
        shade=made.shade * (made.fresh if light is ROOM else 1), streak=made.streak,
    )
    image = painted(depth=made.depth or cut.depth)
    if made.depth and name not in SINGLE:
        image = Image.composite(image, painted(depth=cut.depth), away_from_joins(cut, made.sheet, image.size))
    size = "" if name in SINGLE else f"-{cut.name}"
    if name == bead.__name__:
        fade = smoothstep(0, 10 * cut.m, made.sheet.y)
        alpha = np.asarray(image.getchannel("A"), float) * np.asarray(
            Image.fromarray(fade.astype(np.float32)).resize(image.size)
        )
        image.putalpha(Image.fromarray(alpha.round().astype(np.uint8)))
    path = OUT / f"{name.replace('_', '-')}{size}-{light_name}.webp"
    save(image, str(path))
    return f"{path.name}  {image.width}x{image.height}  {path.stat().st_size / 1000:.0f} KB"


def main() -> None:
    wanted = sys.argv[1:] or [*MARKS, SHEET]
    unknown = set(wanted) - {*MARKS, SHEET}
    if unknown:
        raise SystemExit(f"No mark called {', '.join(sorted(unknown))}. There are {', '.join([*MARKS, SHEET])}.")
    OUT.mkdir(parents=True, exist_ok=True)
    if SHEET in wanted:
        wanted.remove(SHEET)
        for light in LIGHTS:
            print(surface(light))
    if not wanted:
        return
    jobs = [
        (name, cut, light)
        for name in wanted
        for cut in (CUTS[:1] if name in SINGLE else CUTS)
        for light in LIGHTS
    ]
    with ProcessPoolExecutor(WORKERS) as pool_of_workers:
        for line in pool_of_workers.map(paint_mark, *zip(*jobs)):
            print(line)


if __name__ == "__main__":
    main()
