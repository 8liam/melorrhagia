"""Paints wet and dried blood: strokes, to a liquid surface, to lit pixels.

A mark is a signed distance field in units. Inside it, surface tension gives the
blood a height, and light on that height gives the pixels. Everything is seeded,
so the same call always paints the same mark.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np
from numpy.typing import NDArray
from PIL import Image
from scipy import ndimage, sparse
from scipy.sparse.linalg import spsolve

Field = NDArray[np.float64]
Point = tuple[float, float, float]
"""x, y and radius, in units."""

FAR = 1e3


@dataclass(frozen=True)
class Light:
    """How one cloth or wall shows blood."""

    thin: tuple[int, int, int]
    middle: tuple[int, int, int]
    thick: tuple[int, int, int]
    glow: tuple[int, int, int]
    glint: tuple[int, int, int]
    dry: tuple[int, int, int]
    dry_edge: tuple[int, int, int]
    shadow: tuple[int, int, int]
    shadow_alpha: float
    soak: float
    """How far blood wicks into the surface, in units."""


ROOM = Light(
    thin=(206, 18, 32),
    middle=(166, 8, 22),
    thick=(96, 3, 13),
    glow=(244, 58, 56),
    glint=(255, 226, 216),
    dry=(98, 24, 24),
    dry_edge=(124, 32, 30),
    shadow=(6, 0, 1),
    shadow_alpha=0.75,
    soak=0,
)
CLOTH = Light(
    thin=(176, 14, 26),
    middle=(130, 6, 18),
    thick=(80, 3, 12),
    glow=(208, 34, 38),
    glint=(255, 240, 234),
    dry=(138, 48, 42),
    dry_edge=(112, 26, 26),
    shadow=(96, 20, 20),
    shadow_alpha=0.34,
    soak=5,
)


def smoothstep(low: float, high: float, value: Field) -> Field:
    t = np.clip((value - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def smooth_min(a: Field, b: Field, k: float) -> Field:
    """Joins two shapes the way two drops join, with a fillet of size `k`."""
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0, 1)
    return b + (a - b) * h - k * h * (1 - h)


def spline(points: list[Point], steps: int = 24) -> Field:
    """Catmull-Rom through `points`, so a hand-drawn line has no corners."""
    p = np.array(points, float)
    q = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]])
    t = np.linspace(0, 1, steps, endpoint=False)[:, None]
    parts = []
    for i in range(1, len(q) - 2):
        a, b, c, d = q[i - 1 : i + 3]
        parts.append(
            0.5
            * (
                2 * b
                + (c - a) * t
                + (2 * a - 5 * b + 4 * c - d) * t**2
                + (3 * b - a - 3 * c + d) * t**3
            )
        )
    curve = np.vstack([*parts, p[-1:]])
    curve[:, 2] = np.maximum(curve[:, 2], 0.05)
    return curve


class Sheet:
    """A blank piece of wall or cloth, `width` by `height` units."""

    def __init__(
        self, width: float, height: float, density: float, seed: int, wrap: bool = False
    ):
        self.width, self.height = width, height
        self.density = density
        """Pixels per unit in the finished picture."""
        self.work = max(1.0, density / 2)
        """Cells per unit while shaping. The surface is smooth, so half is plenty."""
        shape = (round(height * self.work), round(width * self.work))
        rows, columns = np.mgrid[0 : shape[0], 0 : shape[1]]
        self.x: Field = (columns + 0.5) / self.work
        self.y: Field = (rows + 0.5) / self.work
        self.seed = seed
        self.edge = "wrap" if wrap else "reflect"
        """A sheet that wraps repeats without a seam."""

    def blank(self) -> Field:
        return np.full(self.x.shape, FAR)

    def noise(self, across: float, down: float, salt: int) -> Field:
        """Soft noise with features `across` by `down` units, unit variance."""
        rng = np.random.default_rng((self.seed, salt))
        raw = rng.standard_normal(self.x.shape)
        soft = ndimage.gaussian_filter(
            raw, (down * self.work, across * self.work), mode=self.edge
        )
        return soft / (soft.std() + 1e-9)

    def stroke(self, points: list[Point], into: Field | None = None, k: float = 0) -> Field:
        """Distance to a stroke whose radius changes along the way."""
        field = self.blank() if into is None else into
        curve = spline(points)
        reach = max(14.0, 2 * k) + 6
        own = self.blank()
        for (x0, y0, r0), (x1, y1, r1) in zip(curve[:-1], curve[1:]):
            pad = max(r0, r1) + reach
            left = max(0, int((min(x0, x1) - pad) * self.work))
            right = int((max(x0, x1) + pad) * self.work) + 1
            top = max(0, int((min(y0, y1) - pad) * self.work))
            bottom = int((max(y0, y1) + pad) * self.work) + 1
            if right <= 0 or bottom <= 0:
                continue
            cut = np.s_[top:bottom, left:right]
            x, y = self.x[cut], self.y[cut]
            dx, dy = x1 - x0, y1 - y0
            t = np.clip(((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy + 1e-9), 0, 1)
            distance = np.hypot(x - x0 - t * dx, y - y0 - t * dy) - (r0 + t * (r1 - r0))
            own[cut] = np.minimum(own[cut], distance)
        if into is None:
            return own
        return smooth_min(field, own, k) if k else np.minimum(field, own)

    def ellipse(self, x: float, y: float, a: float, b: float, degrees: float = 0) -> Field:
        angle = np.radians(degrees)
        u = (self.x - x) * np.cos(angle) + (self.y - y) * np.sin(angle)
        v = -(self.x - x) * np.sin(angle) + (self.y - y) * np.cos(angle)
        k0 = np.hypot(u / a, v / b)
        k1 = np.hypot(u / a**2, v / b**2) + 1e-9
        return np.where(k0 < 1e-6, -min(a, b), k0 * (k0 - 1) / k1)

    def bar(
        self, x0: float, x1: float, y: float, start: float, end: float, tilt: float = 0
    ) -> Field:
        """A note one finger smeared: `start` and `end` are its half heights."""
        along = np.clip((self.x - x0) / (x1 - x0), 0, 1)
        half = start + (end - start) * along
        corner = 0.82 * min(start, end)
        qx = np.abs(self.x - (x0 + x1) / 2) - (x1 - x0) / 2 + corner
        qy = np.abs(self.y - y - tilt * (along - 0.5)) - half + corner
        outside = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0))
        return outside + np.minimum(np.maximum(qx, qy), 0) - corner

    def rough(self, field: Field, amount: float, still: Field | float = 1.0) -> Field:
        """Shakes an edge the way a hand and an uneven wall do.

        `still` is 0 where an edge has to meet the next picture and 1 elsewhere.
        """
        size = max(amount, 0.01)
        shake = (
            self.noise(7 * size, 7 * size, 1) * 0.5 * size
            + self.noise(18 * size, 18 * size, 2) * 1.2 * size
            + self.noise(2.2, 2.2, 3) * 0.16 * size
        )
        return field + shake * still

    def drops(self, field: Field, spots: list[tuple[float, float, float]]) -> Field:
        """Spatter: round where it fell straight, longer where it flew."""
        rng = np.random.default_rng((self.seed, 99))
        for x, y, r in spots:
            spot = self.ellipse(x, y, r * rng.uniform(1, 1.35), r * rng.uniform(0.8, 1), rng.uniform(-60, 60))
            field = np.minimum(field, spot)
        return field


def _surface(inside: NDArray[np.bool_], cell: float) -> Field:
    """Height of a liquid skin held at the edge of `inside`, in units."""
    count = int(inside.sum())
    height = np.zeros(inside.shape)
    if not count:
        return height
    index = np.full((inside.shape[0] + 2, inside.shape[1] + 2), -1)
    index[1:-1, 1:-1][inside] = np.arange(count)
    rows, columns = np.nonzero(index >= 0)
    here = np.arange(count)
    i, j, v = [here], [here], [np.full(count, 4.0)]
    for down, across in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        other = index[rows + down, columns + across]
        # Blood that leaves the picture carries on past its edge.
        off = (
            (rows + down == 0)
            | (rows + down == index.shape[0] - 1)
            | (columns + across == 0)
            | (columns + across == index.shape[1] - 1)
        )
        i.append(here[other >= 0])
        j.append(other[other >= 0])
        v.append(np.full(int((other >= 0).sum()), -1.0))
        i.append(here[off])
        j.append(here[off])
        v.append(np.full(int(off.sum()), -1.0))
    matrix = sparse.csc_matrix(
        (np.concatenate(v), (np.concatenate(i), np.concatenate(j))), (count, count)
    )
    height[inside] = spsolve(matrix, np.full(count, cell**2))
    return np.sqrt(np.maximum(height, 0) * 2)


def _mix(a: Field, b: tuple[int, int, int] | Field, t: Field) -> Field:
    return a + (np.asarray(b, float) - a) * t[..., None]


def paint(
    sheet: Sheet,
    wet: Field,
    light: Light,
    *,
    dry: Field | None = None,
    ran_out: Field | None = None,
    mirror: Field | None = None,
    depth: float = 11.5,
    bump: float = 1.0,
    shade: float = 1.0,
    streak: tuple[float, float] = (26, 1.1),
    margin: float = 0,
) -> Image.Image:
    """Lights `wet` as liquid, over `dry` as a thin rubbed stain.

    `ran_out` goes from 0 to 1 where the finger ran dry and only streaks are left.
    `mirror` is how strongly a flat pool reflects what stands over it.
    `bump` is how uneven a flat pool is, and how much of the room it shows.
    `depth` is the height where a pool goes flat, `shade` darkens old blood, and
    `streak` is the size of the brush marks in the stain, and `margin` keeps the
    soaked edge off the edge of a picture that nothing continues.
    """
    d = sheet.density
    shape = (round(sheet.height * d), round(sheet.width * d))
    zoom = (shape[0] / wet.shape[0], shape[1] / wet.shape[1])

    def enlarge(field: Field) -> Field:
        if zoom == (1, 1):
            return field
        return ndimage.zoom(field, zoom, order=3, mode="nearest", grid_mode=True)

    height = _surface(wet < 0, 1 / sheet.work)
    height = depth * np.tanh(height / depth) * (1 + 0.05 * bump * sheet.noise(11, 11, 7))
    swell = sheet.noise(2.6 * depth, 1.5 * depth, 8) * 0.075 * depth * bump
    height += swell * smoothstep(0.35 * depth, 0.95 * depth, height)
    height = ndimage.gaussian_filter(height, 0.09 * depth * sheet.work)
    z = enlarge(height)
    edge = enlarge(np.minimum(wet, 40))

    slope_y, slope_x = np.gradient(z, 1 / d)
    steep = 1.45
    nz = 1 / np.sqrt(1 + (steep * slope_x) ** 2 + (steep * slope_y) ** 2)
    nx, ny = -steep * slope_x * nz, -steep * slope_y * nz

    thick = np.clip(z / depth, 0, 1)
    color = _mix(np.broadcast_to(np.array(light.thin, float), (*shape, 3)).copy(),
                 light.middle, smoothstep(0.15, 0.6, thick))
    color = _mix(color, light.thick, smoothstep(0.55, 1.0, thick))
    lit = nx * -0.5 + ny * -0.86
    color *= (1 + 0.42 * np.clip(lit, 0, 1) - 0.5 * np.clip(-lit, 0, 1))[..., None]
    # Light goes in at the top and comes out of the far edge, where blood is thin.
    size = depth / 11.5
    far_edge = smoothstep(0.22, 0.8, -lit) * smoothstep(0.6 * size, 3.4 * size, -edge)
    color = _mix(color, light.glow, 0.62 * far_edge)
    color *= (0.5 + 0.5 * smoothstep(0, 2.6 * size, -edge))[..., None] * shade

    # A window up and to the left, seen in the skin of the blood.
    rz = np.maximum(2 * nz * nz - 1, 0.02)
    u, v = 2 * nz * nx / rz, 2 * nz * ny / rz
    ahead = 2 * nz * nz - 1 > 0.02

    def pane(cx: float, cy: float, w: float, h: float, blur: float) -> Field:
        return (
            smoothstep(-blur, blur, w - np.abs(u - cx))
            * smoothstep(-blur, blur, h - np.abs(v - cy))
            * ahead
        )

    window = pane(-0.95, -1.5, 0.78, 0.7, 0.16)
    window *= 1 - 0.8 * smoothstep(0.1, 0.03, np.abs(u + 0.95))
    sill = pane(-0.4, -2.6, 2.6, 0.55, 0.5) * 0.3
    sky = pane(-0.34, -0.5, 0.3, 0.2, 0.2) * 0.2 * min(bump, 1)
    lamp = pane(1.7, 1.5, 0.35, 0.6, 0.3) * 0.22
    sheen = np.clip(nx * -0.33 + ny * -0.5 + nz * 0.8, 0, 1) ** 26 * 0.12
    glint = np.clip(np.maximum(window, np.maximum(sill, lamp)) + sky + sheen, 0, 1)
    glint *= smoothstep(0.5 * size, 2.2 * size, -edge)
    color = _mix(color, light.glint, glint * (0.96 if shade > 0.8 else 0.96 * shade))
    if mirror is not None:
        # A tall window across the room, broken up by the skin of the pool.
        far = smoothstep(0.75, 0.97, thick)[..., None]
        color += (np.array(light.glint, float) - color) * enlarge(mirror)[..., None] * far
    alpha = smoothstep(0.55 / d, -0.55 / d, edge)

    under = np.zeros((*shape, 3))
    under_alpha = np.zeros(shape)

    def lay(rgb: Field | tuple[int, int, int], a: Field) -> None:
        nonlocal under, under_alpha
        total = a + under_alpha * (1 - a)
        rgb_field = np.broadcast_to(np.asarray(rgb, float), under.shape)
        under = (rgb_field * a[..., None] + under * (under_alpha * (1 - a))[..., None]) / np.maximum(
            total, 1e-6
        )[..., None]
        under_alpha = total

    if light.soak:
        # Threads of the cloth draw thin blood away from the mark, along the weave.
        weave = np.maximum(sheet.noise(5, 0.7, 21), sheet.noise(0.7, 5, 22))
        reach = light.soak * min(size, 1.2) * (0.7 + 0.3 * weave)
        halo = np.exp(-((np.maximum(wet, 0) / np.maximum(reach, 0.4)) ** 1.3)) * (wet < 30)
        if margin:
            rim = np.minimum(
                np.minimum(sheet.x, sheet.width - sheet.x), np.minimum(sheet.y, sheet.height - sheet.y)
            )
            halo = halo * smoothstep(0, margin, rim)
        lay(light.thin, np.clip(enlarge(halo), 0, 1) * 0.5)
    blur = 0.34 * depth
    drop = ndimage.shift(alpha, (0.3 * depth * d, 0.2 * depth * d), order=1, mode="nearest")
    lay(light.shadow, ndimage.gaussian_filter(drop, blur * d * 0.6) * light.shadow_alpha)

    if dry is not None:
        lines = sheet.noise(*streak, 31) * 0.7 + sheet.noise(streak[0] * 3, streak[1] * 1.6, 32) * 0.6
        grain = sheet.noise(0.8, 0.8, 33)
        body = smoothstep(0.6, -0.8, dry)
        ring = np.exp(-((dry + 1.1) / 1.0) ** 2)
        crack = smoothstep(0.1, 0.02, np.abs(sheet.noise(5, 5, 34)))
        cover = body * np.clip(0.62 + 0.24 * lines + 0.1 * grain - 0.4 * crack, 0.06, 1)
        cover = np.clip(np.maximum(cover, ring * 0.8), 0, 1)
        if ran_out is not None:
            cover = cover * smoothstep(-0.35, 0.55, 1.5 + 0.9 * lines + 0.25 * grain - 4.2 * ran_out)
        tone = _mix(np.broadcast_to(np.array(light.dry, float), (*shape, 3)).copy(),
                    light.dry_edge, np.clip(enlarge(ring), 0, 1))
        lay(tone, np.clip(enlarge(cover), 0, 1))

    lay(color, alpha)
    rgba = np.dstack([np.clip(under, 0, 255), np.clip(under_alpha, 0, 1) * 255])
    return Image.fromarray(rgba.round().astype(np.uint8), "RGBA")


def _hue_guard(image: Image.Image) -> None:
    """Fails when a visible pixel is not blood: hue 340 to 20 degrees."""
    data = np.asarray(image.convert("RGBA"), float)
    r, g, b, a = (data[..., i] for i in range(4))
    top, low = np.maximum(np.maximum(r, g), b), np.minimum(np.minimum(r, g), b)
    chroma = top - low
    seen = (a > 40) & (chroma > 14)
    hue = np.where(top == r, 60 * (g - b) / np.maximum(chroma, 1), 180)
    if np.any(seen & ((hue > 22) | (hue < -22))):
        raise ValueError("A pixel is not blood.")


def save(image: Image.Image, path: str, quality: int = 78) -> None:
    _hue_guard(image)
    image.save(path, "WEBP", quality=quality, alpha_quality=72, method=5)
