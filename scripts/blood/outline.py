"""Traces the edge of a painted field into TrueType curves."""

import numpy as np

from brush import CELL

# For every corner pattern of a cell, the sides its edge enters and leaves by,
# with the inside on the left. Corners count from bottom left, counterclockwise.
# Sides: 0 bottom, 1 right, 2 top, 3 left.
SIDES = {
    1: [(0, 3)], 2: [(1, 0)], 3: [(1, 3)], 4: [(2, 1)], 5: [(0, 3), (2, 1)],
    6: [(2, 0)], 7: [(2, 3)], 8: [(3, 2)], 9: [(0, 2)], 10: [(1, 0), (3, 2)],
    11: [(1, 2)], 12: [(3, 1)], 13: [(0, 1)], 14: [(3, 0)],
}


def trace(field, origin):
    """Closed rings along the zero line of `field`, inside on the left."""
    inside = field < 0
    pattern = (
        inside[:-1, :-1] * 1 + inside[:-1, 1:] * 2 + inside[1:, 1:] * 4 + inside[1:, :-1] * 8
    )
    following, place = {}, {}

    def crossing(row, column, side):
        """A name for the point where the edge crosses a side, shared by both cells."""
        if side == 0:
            ends = (row, column), (row, column + 1)
        elif side == 1:
            ends = (row, column + 1), (row + 1, column + 1)
        elif side == 2:
            ends = (row + 1, column), (row + 1, column + 1)
        else:
            ends = (row, column), (row + 1, column)
        if ends not in place:
            a, b = field[ends[0]], field[ends[1]]
            part = a / (a - b)
            place[ends] = (
                origin[0] + CELL * (ends[0][1] + part * (ends[1][1] - ends[0][1])),
                origin[1] + CELL * (ends[0][0] + part * (ends[1][0] - ends[0][0])),
            )
        return ends

    for row, column in zip(*np.nonzero((pattern > 0) & (pattern < 15))):
        row, column = int(row), int(column)
        for enter, leave in SIDES[int(pattern[row, column])]:
            following[crossing(row, column, enter)] = crossing(row, column, leave)
    rings = []
    while following:
        start, at = next(iter(following.items()))
        del following[start]
        ring = [place[start]]
        while at != start:
            ring.append(place[at])
            at = following.pop(at)
        rings.append(np.array(ring))
    return rings


def area(ring):
    x, y = ring.T
    return 0.5 * float(np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y))


def controls(ring, detail):
    """Control points of a closed quadratic spline through evenly spaced
    points of `ring`. TrueType stores such a spline without the points between."""
    closed = np.vstack([ring, ring[:1]])
    along = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(closed, axis=0), axis=1))])
    count = max(6, round(along[-1] / detail))
    at = np.linspace(0, along[-1], count, endpoint=False)
    points = np.stack([np.interp(at, along, closed[:, axis]) for axis in (0, 1)], axis=1)
    matrix = 0.75 * np.eye(count)
    index = np.arange(count)
    matrix[index, (index + 1) % count] = matrix[index, (index - 1) % count] = 0.125
    return np.linalg.solve(matrix, points)


def outline(painted, detail, smallest_hole):
    """Contours of control points, wound the way TrueType wants them."""
    if painted is None:
        return []
    contours = []
    for ring in trace(*painted):
        size = area(ring)
        if -smallest_hole < size < 90:
            continue
        # Small drops and gaps need closer points to keep their shape.
        step = min(detail, max(8.0, abs(size) ** 0.5 / 2.2))
        contours.append(np.rint(controls(ring, step)).astype(int)[::-1])
    return contours
