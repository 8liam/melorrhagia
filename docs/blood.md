# Blood

Melorrhagia is written in Blood, the language, and drawn in blood, the pigment. This page is about the second. The name is *melos*, song, and *-rrhagia*, a flow of blood that does not stop. [design.md](design.md) says where things go and how large they are.

The premise: someone alone in a dark room ran out of ink and kept writing the song anyway. Every mark in the app was made by a finger, a brush or a drip. Blood is the only pigment there is. No skulls, knives, bodies or wounds are drawn, only what the blood wrote.

## Rules

1. **One pigment.** Every colored pixel is blood: hue between 340 and 20 degrees. That includes focus rings, links, success messages, selection, drag previews and colors stored in a project. `scripts/blood/check-hue.py` reads a window capture and fails on any other hue.
2. **Nothing is ruled.** Everything is drawn by hand: uneven edges, and ends that run thin or pool. A mark the eye can follow has no straight machine edge. Surfaces behind marks may be plain rectangles, and so may marks under 5 px high, where the wobble would be noise.
3. **Text is type.** Labels, values and messages use the interface font of the system, in blood colors. There is no custom typeface: words are read, and everything around them is drawn. The logo's letters are a drawing.
4. **State is wetness.** Without hue to tell things apart, use how fresh the blood is. Anything active or lit is wet: bright, and it drips. Anything off is dried: brown, matt and cracked. A difference that matters also has a difference in shape or lightness.
5. **It must still be a tool.** Text keeps WCAG AA (4.5:1) and shapes that carry meaning keep 3:1, on every theme. The tests in `daw/blood-kit/theme_tests.blood` hold that and are not loosened. If a drip covers a value, the drip moves.
6. **No function goes away.** Same controls, same places, same shortcuts, same MCP tools. Hit areas do not change.
7. **It flows only while something flows.** Blood moves while the transport runs, an export renders or the pointer acts. A window where nothing happens draws no frames.
8. **It stays fast.** `melorrhagia --bench` is measured before and after a change to anything that is drawn. All marks are sprites in one atlas, so a frame of marks is one draw call.
9. **Repeatable.** The shape of a mark comes from a seed made of its id and never from a clock or a random call, so it does not crawl when the view scrolls and captures can be compared.

## Shades

Blood has an age. The shades, from fresh to old:

| Shade | Is | Used for |
| --- | --- | --- |
| Arterial | Bright, wet, just out | Accent, playhead, lit steps, record, selection |
| Venous | Deep red, wet | Notes, clips, meters, most fills |
| Serum | Thin and pale, blood in water | Text, highlights, muted text when dimmed |
| Clot | Near black, thick, glossy | Panels, raised controls, keys |
| Dried | Brown, matt, cracked | Off states, grid, borders, muted items |

A color stored in a project keeps its value in the file. On screen it is mapped to a blood shade: its hue picks the age and its lightness stays, so sixteen differently colored tracks remain sixteen tellable tracks. 

## Themes

| Name | Name in FeatherDAW | The surface written on |
| --- | --- | --- |
| Clot | Dark | A black room, everything already dried except what is alive. The default |
| Gauze | Light | Blood on bandage: warm off-white cloth, dark red ink |
| Flesh | Classic | Raw mid-tone meat red, with marks lighter or darker than it |
| Vein | Lagoon | Deoxygenated: deep wine and purple-black, inside the allowed hues |
| System | System | Clot or Gauze |

Settings and MCP calls with the old names keep working.

## Moving blood

One clock, `bloodkit.Clock`, tells every widget how hard to bleed. It follows the output level and the beat, and it stops with the transport. The setting Options > Appearance > Bleeding picks how much:

| Setting | Does |
| --- | --- |
| Dry | Nothing moves |
| Seep | Slow drips from the playhead and meters |
| Hemorrhage | All of it: pulses on the beat, runs down the panels, spatter when the master clips. The default |

## The kit

The package `bloodkit` in `daw/blood-kit` draws every mark. From the root of the repository, this saves pictures of all marks and widgets in every theme:

```sh
blood run daw/blood-kit/gallery -- FOLDER
```

All marks are functions of `bloodkit.Brush`, the thing a panel gets for each canvas it paints.

| To draw | Use |
| --- | --- |
| A note, clip caption, meter bar, fader fill, selected row, progress bar | `smear`, with `.Right`, or `.Up` for what fills upward |
| A button, cap, key, lit step, clip body, badge: anything raised or with text on all of it | `pool` |
| A divider, grid line, playhead, straight cable | `stroke` |
| A border, focus line or selection box | `frame` |
| An automation lane, envelope, spectrum, response of an EQ, bent cable | `follow` with the points, or `trace` along points that were collected before |
| A knob's value, a dial | `arc`. Its track is a `ring` or an `arc` in `.Dried` |
| A dot, an automation point, a clip light | `splat` |
| What hangs from a lit or loud thing | `drips` |
| A large wet area with straight edges: a drop target | `wet_fill` |
| A well, groove, off area or empty lane | `dried_fill` |
| Old stains on a panel's background | `backdrop` |
| A glyph, a line of text | `glyph`, `words` |

### Ink

A mark takes an `Ink`. `bloodkit.Shade.Venous.ink(theme)` gives a shade in the theme on screen. The colors of a theme, such as `theme.accent`, and `theme.project_color(stored)` are inks already. `Ink.wet(0x8a1020)` is wet blood of a color and `Ink.dry(..)` a dried film. `ink.dried()` turns a lit mark into its off state, and `ink.fade(0.5)` thins it.

A mark has its ink's color on the whole. Text on it takes `theme.ink_on(ink)` and keeps its contrast.

### Seed

`Seed.of("clip", id)` makes a seed from a family and a number. Take it from what the mark stands for, never from its position, or the mark crawls as the view scrolls. `seed.part(n)` gives the next mark of the same thing its own shape.

### In a canvas

```blood
let seed = bloodkit.Seed.of("note", note.id.raw)
b.smear(x, y, w, h, .Right, bloodkit.Shade.Venous.ink(theme), seed)
b.stroke(at, 0.0, at, spot.h, 2.0, bloodkit.Shade.Arterial.ink(theme), bloodkit.Seed.of("playhead", 0))
b.arc(cx, cy, 14.0, start, end, 3.0, theme.accent, seed)
```

[interface.md](interface.md) shows how a view leaves room for a canvas and how the painter finds it.

### What moves

`clock.now()` returns a `Pulse` with `flowing`, `level`, `beat` and `time`. All but `time` are 0 while nothing plays and on Dry, so a widget needs no check of its own:

```blood
let pulse = clock.now()
b.smear(x, y, w, h, .Right, ink, seed)
b.drips(x, y + h, w, room, bloodkit.Drips { amount: pulse.level, time: pulse.time }, ink, seed)
```

Reading the clock asks for no frame. The app feeds the clock while the song plays and draws a frame when a live value moved. It also paints the spatter when the master clips, with `Brush.spatter`.

The system's wish for less motion is not read yet. Pick Dry instead.

### Small marks

A smear under 3 points and a pool too small for round corners are plain rectangles. Boxes under 10 points get a plain outline. Call the kit at any size and let it choose.

The end of a smear runs dry inside its last two thicknesses. Where the exact end matters, put a `pool` under it, as the clips of the playlist do, or use a `pool` alone.

### Colors the user picks

Offer `bloodkit.SWATCHES`. Show stored colors with `Theme.project_color`, which keeps blood as it is and turns every other hue into blood that still differs from its neighbors. It takes any color as `0xrrggbb`, so the bands of an equalizer go through it too.

### The pictures

`scripts/blood/build-sprites.py` draws `assets/blood/*.png`, and `blood run daw/blood-kit/pack` packs them with the glyphs of `assets/icons/blood` into the atlas in `daw/blood-kit/pictures`. The script needs `scripts/blood/requirements.txt` and gives the same pictures each time. Do not edit pictures or atlas by hand. The table of where each piece lies on its sheet is `daw/blood-kit/sheet.blood`. The script does not write that file yet, so a new piece also needs a line there.

`python3 scripts/blood/check-hue.py capture.png` lists every box of pixels that is not blood.

## Words

Names of tools, panels, menus and parameters stay plain, so the manual, the shortcuts and MCP still apply. The blood goes in what the app says around them: empty states, notifications, progress, dialogs, the about text. Short, dry, first person never. An error still says what failed and what to do.

## Before you call a change done

On all four themes:

- `check-hue.py` passes on pictures of what you changed. [development.md](development.md#pictures-of-the-window) says how to take them
- all text is set in the interface font, in a blood color
- the contrast tests pass as they were written
- frame times are what they were, and an idle window draws nothing
