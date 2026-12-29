# codec-png

Reads PNG pictures into eight bits per channel, rows from the top. The namespace is `png`.

```blood
let image = png.decode(bytes, max_side)?
```

`channels` is 1 for grey, 2 for grey and alpha, 3 for RGB and 4 for RGB and alpha.

## What it handles

- **Pictures.** All five color types, 1 to 16 bits, palettes, transparent colors and interlacing. Sixteen bits lose their low byte.
- **Damage.** A wrong checksum in a chunk that the picture needs is an error. Other damaged chunks are skipped, as Rust's `png` crate does.
- **Size.** A picture with a side over `max_side` is refused before its pixels are unpacked.

## Missing

Writing, animation, and the color profile and gamma chunks, which are skipped.
