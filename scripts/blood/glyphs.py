"""Which characters the fonts have and how each is put together."""

import unicodedata
from dataclasses import dataclass, field

from skeletons import (
    DIGITS, LIGATED, LOWER, MARKS, PARTS, SAME, SYMBOLS, UPPER,
)

# How far marks move up for a capital.
CAPITAL_LIFT = 182
# Letters under accents lose their dot.
UNDOTTED = {"i": "dotlessi", "j": "dotlessj"}
# A caron beside a tall small letter is written as a comma.
TALL_CARON = {"d": 520, "l": 210, "t": 322, "L": 330}
# Middle of the top of a letter, where it is not the middle of its width.
TOP_MIDDLE = {
    "dotlessi": 110, "dotlessj": 124, "l": 100, "h": 130, "L": 120, "E": 290, "J": 384,
    "A": 318, "C": 370, "G": 370, "a": 256, "d": 256, "g": 256,
}
# Where the tail of an ogonek starts.
OGONEK = {"a": 440, "e": 330, "i": 100, "u": 420, "A": 540, "E": 400, "I": 170, "U": 350}


@dataclass
class Glyph:
    name: str
    advance: int
    strokes: list[str] = field(default_factory=list)
    # Other glyphs and where they go. A glyph has strokes or parts, not both.
    parts: list[tuple[str, int, int]] = field(default_factory=list)
    codes: list[int] = field(default_factory=list)
    # Glyphs of one letter, accented or not, take turns between its drawings.
    letter: str | None = None


def name_of(character):
    if character.isascii() and character.isalpha():
        return character
    return f"uni{ord(character):04X}"


def accented(character):
    """The glyph for a letter with marks, or none if we cannot build it."""
    base, *marks = unicodedata.normalize("NFD", character)
    if not marks or any(mark not in MARKS for mark in marks):
        return None
    letters = {**LOWER, **UPPER}
    if base not in letters:
        return None
    advance = letters[base][0]
    body = UNDOTTED.get(base, base) if marks[0] not in "\u0327\u0328\u0326" else base
    lift = CAPITAL_LIFT if base.isupper() else 0
    middle = TOP_MIDDLE.get(body, advance // 2)
    parts = [(body, 0, 0)]
    for mark in marks:
        if mark == "\u030c" and base in TALL_CARON:
            parts.append((name_of("\u0315"), TALL_CARON[base], 0))
            advance += 60 if base != "L" else 0
        elif mark == "\u0328":
            parts.append((name_of(mark), OGONEK[base], 0))
        elif mark == "\u0327" and base == "g":
            # Below a descender there is no room, so it goes on top.
            parts.append((name_of("\u0315"), middle, 20))
        elif mark in "\u0327\u0326":
            shape = mark if base in "cCsStT" else "\u0326"
            parts.append((name_of(shape), advance // 2, 0))
        elif base in "hl" and mark in "\u0302\u0301":
            parts.append((name_of(mark), middle, CAPITAL_LIFT + 24))
        else:
            parts.append((name_of(mark), middle, lift))
    return Glyph(name_of(character), advance, parts=parts, codes=[ord(character)], letter=base)


def catalogue():
    """Every glyph of a font, without its other drawings."""
    found = {}

    def add(glyph):
        found[glyph.name] = glyph

    add(Glyph(".notdef", 560, ["*0.7 80,700 480,700| 480,0| 80,0| 80,700"]))
    for table in (LOWER, UPPER, DIGITS, LIGATED):
        for character, (advance, strokes) in table.items():
            add(Glyph(name_of(character), advance, strokes, codes=[ord(character)],
                      letter=character))
    for name, (advance, strokes) in PARTS.items():
        add(Glyph(name, advance, strokes, letter=UNDOTTED_LETTER[name]))
    found["dotlessi"].codes = [0x131]
    found["dotlessj"].codes = [0x237]
    for mark, strokes in MARKS.items():
        add(Glyph(name_of(mark), 0, strokes, codes=[ord(mark)], letter=mark))
    for character, (advance, strokes) in SYMBOLS.items():
        add(Glyph(name_of(character), advance, strokes, codes=[ord(character)]))
    for code in [*range(0xC0, 0x180), 0x218, 0x219, 0x21A, 0x21B]:
        character = chr(code)
        if name_of(character) not in found and (glyph := accented(character)):
            add(glyph)
    for character, twin in SAME.items():
        found[name_of(twin)].codes.append(ord(character))
    return found


UNDOTTED_LETTER = {name: letter for letter, name in UNDOTTED.items()}

# Kerning between groups of letters, in thousandths of an em. Handwriting
# closes up less than type, so only the holes are filled.
KERN = [
    ("T", "aceoszgqdsuvwxyr", -58), ("T", "AJ", -62), ("T", ".,-", -72),
    ("VWY", "aceogqds", -34), ("VWY", "A", -52), ("VWY", ".,", -76), ("Y", "aceogqds", -26),
    ("A", "TVWY", -52), ("A", "vwy", -18), ("A", "CGOQ", -14),
    ("L", "TVWY", -64), ("L", "vwy", -26),
    ("FP", "A", -56), ("FP", ".,", -88), ("F", "aeo", -20), ("P", "aeo", -12),
    ("K", "COGaeo", -20), ("k", "aeocdgq", -14),
    ("r", ".,", -60), ("r", "acdegoq", -14), ("vwy", ".,", -52), ("vwy", "aceogdq", -10),
    ("f", ".,", -34), ("DOQ", "TVWYA", -20), ("DOQ", ".,", -20),
    ("7", ".,", -40), ("7", "4", -20), ("R", "TVWY", -14), ("ao", "vwy", -8),
]
