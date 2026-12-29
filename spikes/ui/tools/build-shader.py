#!/usr/bin/env python3
"""Write shader/blood.metal: the shaders of Blood's ui package with our image pass.

    python3 tools/build-shader.py /path/to/blood/pkg/ui

`Window.reload_shaders` takes the source of every pipeline at once, so the file
holds a copy of the package's shaders (MIT) with three parts replaced. Run this
again after each update of the package. It stops when the source has changed too
much to patch.
"""

import sys
from pathlib import Path

OUTPUT = Path(__file__).resolve().parents[1] / "shader" / "blood.metal"
PARTS = Path(__file__).resolve().parents[1] / "shader" / "parts"
INCLUDE = '#ifndef UI_TYPES_METAL\n#include "ui_types.metal.inc"\n#endif\n'
OUTPUT_STRUCT = "struct ImageVOut {"
VERTEX = "// One image instance is its rect as two triangles"
FRAGMENT = "// The texture holds sRGB texels the sampler reads back linear, straight alpha unless"
AFTER = "// Frosted backdrop."


def cut(source, start, end):
    """The text before `start` and the text from `end` on."""
    if source.count(start) != 1:
        sys.exit(f"cannot patch: {start!r} is there {source.count(start)} times")
    first = source.index(start)
    return source[:first], source[source.index(end, first) :]


def main():
    package = Path(sys.argv[1])
    types = (package / "mac" / "ui_types.metal.inc").read_text()
    source = (package / "mac" / "shaders.metal.inc").read_text()
    if INCLUDE not in source:
        sys.exit("cannot patch: the include of the types moved")
    source = source.replace(INCLUDE, types)
    before, after = cut(source, OUTPUT_STRUCT, "// Abramowitz & Stegun")
    source = before + (PARTS / "varyings.metal").read_text() + after
    before, _ = cut(source, VERTEX, FRAGMENT)
    _, after = cut(source, FRAGMENT, AFTER)
    OUTPUT.write_text(before + (PARTS / "image.metal").read_text() + after)


main()
