"""The fonts we make and how each is written."""

from dataclasses import dataclass, replace

from brush import Brush

# Changing this redraws every letter.
SEED = "melorrhagia"
HAND = "Melorrhagia Hand"
GUSH = "Melorrhagia Gush"

UNITS = 1000
# Near those of the system fonts, so a line of text is as tall and sits as high
# as in the layouts made for them. Runs may hang below.
ASCENT, DESCENT = 965, -215
X_HEIGHT, CAP_HEIGHT = 520, 710

# In the interface a run under `i` would make `j`, under `v` it would make `y`
# and under `c` it would make `ç`, so only some letters carry one.
FINGERTIP = Brush(
    radius=47,
    stray=17,
    lean=3.0,
    landing=0.34,
    rest=0.22,
    turn=0.10,
    speed=0.24,
    lift=0.46,
    pulse=0.17,
    edge=5.8,
    edge_grain=52,
    bleed=14,
    runs=0.58,
    most_runs=1,
    run_length=(115, 225),
    run_radius=24,
    runny="ABDEFHIKLMNPRTXbdfhkmnrtx1247",
    spatter=0,
    dry=0,
    detail=26,
)

PALM = Brush(
    radius=54,
    stray=21,
    lean=3.4,
    landing=0.36,
    rest=0.30,
    turn=0.20,
    speed=0.30,
    lift=0.55,
    pulse=0.22,
    edge=7.0,
    edge_grain=48,
    bleed=26,
    runs=0.62,
    most_runs=3,
    run_length=(90, 680),
    run_radius=19,
    runny="ABCDEFGHIJKLMNOPQRSTUWXYZabcdefghijklmnopqrstuwxyz0123456789",
    spatter=5,
    dry=0.75,
    detail=28,
)


@dataclass(frozen=True)
class Font:
    family: str
    style: str
    weight: int
    brush: Brush
    # Width added to every glyph for the thicker strokes.
    wider: int
    # Drawings of each letter and digit.
    drawings: int
    # Holes smaller than this, in square units, fill with blood.
    smallest_hole: float

    @property
    def file(self):
        return f"{self.family.replace(' ', '')}-{self.style}.ttf"


FONTS = [
    Font(HAND, "Regular", 400, FINGERTIP, 0, 4, 1400),
    Font(HAND, "SemiBold", 600, replace(FINGERTIP, radius=57, run_radius=27), 14, 4, 1400),
    Font(HAND, "Bold", 700, replace(FINGERTIP, radius=67, run_radius=30), 28, 4, 1400),
    Font(GUSH, "Regular", 400, PALM, 40, 4, 260),
]
