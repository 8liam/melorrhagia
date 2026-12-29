#!/usr/bin/env python3
"""Write kit/sheet.blood from the cell tables of the Rust kit.

    python3 tools/build-sheets.py
"""

import re
from pathlib import Path

SPIKE = Path(__file__).resolve().parents[1]
SOURCE = SPIKE.parents[1] / "crates" / "ui" / "src" / "blood" / "sheet.rs"
OUTPUT = SPIKE / "kit" / "sheet.blood"
KEBAB = re.compile(r"(?<=[a-z])(?=[A-Z])")
SHEETS = [
    "SmearH4", "SmearH8", "SmearH14", "SmearH24", "SmearH44", "SmearH88",
    "SmearV4", "SmearV8", "SmearV14", "SmearV24", "Pool", "Splat", "Drip", "Wet", "Stain",
]
CELL = re.compile(r"Cell::new\((\d+), (\d+), (\d+), (\d+)\)")

cells = []


def spans(text, names):
    """The cells of each named list as a range of the one flat table."""
    found = []
    for name in names:
        body = re.search(name + r": &\[(.*?)\],\n?", text, re.S).group(1)
        first = len(cells)
        cells.extend(CELL.findall(body))
        found.append(f"{name}: .{{ from: {first}, count: {len(cells) - first} }}")
    return ", ".join(found)


def table(source, name):
    return re.search(r"const " + name + r": &\[\w+\] = &\[\n(.*?)\n\];", source, re.S).group(1)


def entries(text, kind):
    return re.split(kind + r" \{\n", text)[1:]


def smears(source, name):
    rows = []
    for entry in entries(table(source, name), "SmearSheet"):
        sheet = re.search(r"Sheet::(\w+)", entry).group(1)
        thickness = re.search(r"thickness: ([\d.]+)", entry).group(1)
        lists = spans(entry, ["start", "short", "long", "end", "dab"])
        rows.append(f"    SmearSheet {{ sheet: .{sheet}, thickness: {thickness}, {lists} }},")
    return f"pub const {name}: [SmearSheet; {len(rows)}] = [\n" + "\n".join(rows) + "\n]\n"


def main():
    source = SOURCE.read_text()
    parts = [smears(source, "ACROSS"), smears(source, "UPRIGHT")]
    rows = []
    for entry in entries(table(source, "SPLATS"), "SplatSheet"):
        side = re.search(r"side: ([\d.]+)", entry).group(1)
        rows.append(f"    SplatSheet {{ side: {side}, {spans(entry, ['cells'])} }},")
    parts.append(f"pub const SPLATS: [SplatSheet; {len(rows)}] = [\n" + "\n".join(rows) + "\n]\n")
    rows = []
    for entry in entries(table(source, "DRIPS"), "DripSheet"):
        width = re.search(r"width: ([\d.]+)", entry).group(1)
        rows.append(f"    DripSheet {{ width: {width}, {spans(entry, ['foot', 'trail', 'head'])} }},")
    parts.append(f"pub const DRIPS: [DripSheet; {len(rows)}] = [\n" + "\n".join(rows) + "\n]\n")
    names = ",\n    ".join(f'"{KEBAB.sub("-", s).lower()}"' for s in SHEETS)
    listed = ",\n".join("    Cell { x: %s.0, y: %s.0, w: %s.0, h: %s.0 }" % cell for cell in cells)
    OUTPUT.write_text(
        "// Written by tools/build-sheets.py from crates/ui/src/blood/sheet.rs.\n"
        "namespace kit\n\n"
        "/// The pictures, in the order of `SHEET_FILES`.\n"
        "@derive(Copy, Eq)\npub enum Sheet {\n    " + "\n    ".join(SHEETS) + "\n}\n\n"
        "fn sheet_index(sheet: Sheet) -> u64 {\n    match sheet {\n"
        + "".join(f"        .{name} => {i}\n" for i, name in enumerate(SHEETS)) + "    }\n}\n\n"
        f"pub const SHEET_FILES: [str; {len(SHEETS)}] = [\n    {names},\n]\n\n"
        "/// Every piece, in picture pixels of its sheet.\n"
        f"pub const CELLS: [Cell; {len(cells)}] = [\n{listed},\n]\n\n" + "\n".join(parts)
    )


main()
