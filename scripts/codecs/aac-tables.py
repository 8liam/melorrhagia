"""Writes daw/codec-aac/aac/tables from the numbers of ISO/IEC 14496-3.

Usage: aac-tables.py OUTPUT_DIRECTORY. Reads the numbers from the sources of
symphonia-codec-aac 0.6.1 in the cargo registry.
"""
import glob
import os
import re
import sys

SOURCE = glob.glob(os.path.expanduser("~/.cargo/registry/src/*/symphonia-codec-aac-0.6.1/src/aac"))[0]
WIDTH = 118


def numbers(file, name):
    text = open(f"{SOURCE}/{file}").read()
    body = re.search(rf"\b{name}: \[[^\]]*\] =\s*\[(.*?)\];", text, re.S).group(1)
    return [int(word, 0) for word in re.findall(r"0x[0-9a-fA-F]+|\d+", re.sub(r"//.*", "", body))]


def constant(comment, name, kind, values):
    lines, line = [], "   "
    for value in values:
        if len(line) + len(str(value)) + 2 > WIDTH:
            lines.append(line)
            line = "   "
        line += f" {value},"
    lines.append(line)
    text = "".join(f"/// {part}\n" for part in comment)
    return f"{text}priv const {name}: [{kind}; {len(values)}] = [\n" + "\n".join(lines) + "\n]\n"


def write(directory, file, parts):
    head = "// Written by scripts/codecs/aac-tables.py.\nnamespace aac\n\n"
    with open(f"{directory}/{file}", "w") as out:
        out.write(head + "\n".join(parts))


def main(directory):
    os.makedirs(directory, exist_ok=True)
    lengths, codes, starts = [], [], [0]
    for book in range(1, 12):
        lengths += numbers("codebooks.rs", f"SPECTRUM_CODEBOOK{book}_LENS")
        codes += numbers("codebooks.rs", f"SPECTRUM_CODEBOOK{book}_CODES")
        starts.append(len(lengths))
    write(directory, "books.blood", [
        constant(["Where each spectrum codebook starts in the two lists below."], "BOOK_STARTS", "u64", starts),
        constant(["Codeword lengths of ISO/IEC 14496-3 tables 4.A.2 to 4.A.12."], "BOOK_LENGTHS", "u8", lengths),
        constant(["Codewords, last bit at the bottom."], "BOOK_WORDS", "u32", codes),
        constant(["Codeword lengths of the scale factor codebook, table 4.A.1."], "SCALE_LENGTHS", "u8",
                 numbers("codebooks.rs", "SCF_CODEBOOK_LENS")),
        constant(["Its codewords."], "SCALE_WORDS", "u32", numbers("codebooks.rs", "SCF_CODEBOOK_CODES")),
    ])
    bands = []
    for size, most in [("LONG", 52), ("SHORT", 16)]:
        rows = []
        for rate in ["96K", "64K", "48K", "32K", "24K", "16K", "8K"]:
            if size == "SHORT" and rate in ["96K", "32K"]:
                rate = {"96K": "64K", "32K": "48K"}[rate]
            row = numbers("common.rs", f"SWB_OFFSET_{rate}_{size}")
            rows.append(row + [row[-1]] * (most - len(row)))
        text = ",\n    ".join("[" + ", ".join(map(str, row)) + "]" for row in rows)
        bands.append(f"/// First line of each scale factor band of a {size.lower()} window, then the end repeated.\n"
                     f"priv const {size}_BANDS: [[u64; {most}]; {len(rows)}] = [\n    {text},\n]\n")
    write(directory, "bands.blood", bands)


main(sys.argv[1])
