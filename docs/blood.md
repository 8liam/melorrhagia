# Blood

Melorrhagia is FeatherDAW written in blood. The name is *melos*, song, and *-rrhagia*, a flow of blood that does not stop. This is the specification of how it looks and moves. [design.md](design.md) still rules where things go and how large they are.

The premise: someone alone in a dark room ran out of ink and kept writing the song anyway. Every mark in the app was made by a finger, a brush or a drip. Blood is the only pigment there is. No skulls, knives, bodies or wounds are drawn, only what the blood wrote.

## Rules

1. **One pigment.** Every colored pixel is blood: hue between 340 and 20 degrees. That includes focus rings, links, success messages, selection, drag previews and colors stored in a project. `scripts/blood/check-hue.py` reads a window capture and fails on any other hue.
2. **Nothing is ruled.** Everything is drawn by hand: uneven edges, and ends that run thin or pool. A mark the eye can follow has no straight machine edge. Surfaces behind marks may be plain rectangles, and so may marks under 5 px high, where the wobble would be noise.
3. **All text is written.** The interface uses the app's own typeface, made for this. The system font is a fallback for characters it lacks, never a choice.
4. **State is wetness.** Without hue to tell things apart, use how fresh the blood is. Anything active or lit is wet: bright, and it drips. Anything off is dried: brown, matt and cracked. A difference that matters also has a difference in shape or lightness.
5. **It must still be a tool.** Text keeps WCAG AA (4.5:1) and shapes that carry meaning keep 3:1, on every theme. The tests in `crates/ui/src/theme/tests.rs` hold that and are not loosened. If a drip covers a value, the drip moves.
6. **No function goes away.** Same controls, same places, same shortcuts, same MCP tools. Hit areas do not change.
7. **It flows only while something flows.** Blood moves while the transport runs, an export renders or the pointer acts. A window where nothing happens draws no frames.
8. **It stays fast.** `frame_bench` stays within 15% of FeatherDAW at p95 in every phase. Marks are sprites from an atlas or cached paths, never built again for each frame.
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

A color stored in a project keeps its value in the file. On screen it is mapped to a blood shade: its hue picks the age and its lightness stays, so sixteen differently colored tracks remain sixteen tellable tracks. Files saved here open in FeatherDAW with their own colors.

## Themes

| Name | Was | The surface written on |
| --- | --- | --- |
| Clot | Dark | A black room, everything already dried except what is alive. The default |
| Gauze | Light | Blood on bandage: warm off-white cloth, dark red ink |
| Flesh | Classic | Raw mid-tone meat red, with marks lighter or darker than it |
| Vein | Lagoon | Deoxygenated: deep wine and purple-black, inside the allowed hues |
| System | System | Clot or Gauze |

Settings and MCP calls with the old names keep working.

## The typeface

Two families, drawn by `scripts/blood/build-fonts.py` from our own stroke skeletons. They contain no outline from another typeface and are under the repository's licence.

- **Melorrhagia Hand**, for the interface. Written with a fingertip, in Regular, SemiBold and Bold. It must read at 11 px, so its strokes are even in weight, its counters open and its widths close to the system font's. Digits have one width. Now and then a short run hangs off a foot. Each letter has at least three drawings, swapped by `calt`, so a word never shows the same letter twice.
- **Melorrhagia Gush**, for display from 20 px up: titles, the song position, empty states, the site. The same hand with pools, runs and drips. The runs hang below the line without making it taller, so leave room under it.

Name them with `studio_ui::HAND` and `studio_ui::GUSH`. The theme sets Hand for every window with a `Root`. A drag preview is drawn outside of it and names the font itself.

A character the app shows needs a skeleton in `scripts/blood/skeletons.py`. A test in `studio-ui` names the ones that are missing. After a change, build the fonts and look at them:

```sh
python3 -m venv /tmp/blood-venv
/tmp/blood-venv/bin/pip install -r scripts/blood/requirements.txt
/tmp/blood-venv/bin/python scripts/blood/build-fonts.py
/tmp/blood-venv/bin/python scripts/blood/specimen.py /tmp/specimen
```

## Moving blood

One clock, in `studio_ui::blood`, tells every widget how hard to bleed. It follows the output level and the beat, and it stops with the transport. The setting Options > Appearance > Bleeding picks how much:

| Setting | Does |
| --- | --- |
| Dry | Nothing moves. Also used when the system asks for reduced motion |
| Seep | Slow drips from the playhead and meters |
| Hemorrhage | All of it: pulses on the beat, runs down the panels, spatter when the master clips. The default |

## The kit

`studio_ui::blood` draws every mark. `cargo run -p studio-ui --example blood_gallery -- /tmp/gallery.png` shows them all, in every theme.

| To draw | Use |
| --- | --- |
| A note, clip caption, meter bar, fader fill, selected row, progress bar | `smear`, with `Flow::Right`, or `Flow::Up` for what fills upward |
| A button, cap, key, lit step, clip body, badge: anything raised or with text on all of it | `pool` |
| A divider, grid line, playhead, straight cable | `stroke` |
| A border, focus line or selection box | `frame`, or `.blood_frame(..)` on a `div` |
| An automation lane, envelope, spectrum, bent cable | `polyline` |
| A response you can compute for each x, such as an EQ | `curve` |
| A knob's value, a dial | `arc`. Its track is a `ring` or an `arc` in `Shade::Dried` |
| A dot, an automation point, a clip light | `splat` |
| What hangs from a lit or loud thing | `drips` |
| A large wet area with straight edges: a drop target | `wet_fill` |
| A well, groove, off area or empty lane | `dried_fill` |
| Old stains on a panel's background | `backdrop`, or `.blood_backdrop(..)` |

### Ink

A mark takes an `Ink`. `Shade::Venous.ink(&colors)` gives a shade in the current theme. A plain `Hsla` is wet blood of that color, so theme colors and `Theme::project_color` go in as they are. `Ink::dry(color)` is a dried film. `ink.dried()` turns a lit mark into its off state, and `ink.opacity(0.5)` thins it.

A mark has its ink's color on the whole. Text on it takes `colors.ink_on(ink.color())` and keeps its contrast.

Each ink colors a picture of its own the first time it is used. Fade in a few steps, not with a new opacity in each frame.

### Seed

`Seed::of` takes anything that hashes: `Seed::of(clip.id)`, `Seed::of(("rack", index))`. Take it from what the mark stands for, never from its position, or the mark crawls as the view scrolls. `seed.part(n)` gives the next mark of the same thing its own shape.

### In a canvas

```rust
use studio_ui::blood::{self, Flow, Ink, Seed, Shade};

let seed = Seed::of(note.id);
blood::smear(bounds, Flow::Right, Shade::Venous.ink(&colors), seed, window);
blood::stroke(top, bottom, px(2.0), Shade::Arterial.ink(&colors), Seed::of("playhead"), window);
blood::arc(center, px(14.0), start, end, px(3.0), Ink::wet(colors.accent), seed, window);
```

### On a `div`

```rust
use studio_ui::blood::{BloodExt as _, Seed, Shade};

div()
    .relative()
    .blood_pool(Shade::Clot.ink(&colors), Seed::of("save"))
    .child("Save")
```

The marks lie behind children added after them and take no mouse input. The parent needs `relative()`. Leave out its own `bg` and `border`.

### What moves

`blood::pulse(cx)` gives `flowing`, `level`, `beat` and `time`. All but `time` are 0 while nothing plays and on Dry, so a widget needs no check of its own:

```rust
let pulse = blood::pulse(cx);
blood::smear(bar, Flow::Right, ink, seed, window);
blood::drips(below, Drips { amount: pulse.level, time: pulse.time }, ink, seed, window);
```

Reading the clock asks for no frame. A widget that moves has to repaint while the song plays, by observing the engine as the meters do, and must not call `request_animation_frame` for this. The app feeds the clock in `crates/app/src/components/glass`, which also paints the spatter when the master clips.

gpui has a flag for reduced motion and the clock obeys it, but gpui sets it on no system yet. Until it does, the user picks Dry.

### Small marks

A smear under 3 px and a pool too small for round corners are plain rectangles. Boxes under 10 px get a plain outline, and ribbons under 1.75 px have no reflection. Call the kit at any size and let it choose.

The end of a smear runs dry inside its last two thicknesses. Where the exact end matters, put a `pool` under it, as playlist clips do in `crates/editors/src/playlist/paint.rs`, or use a `pool` alone.

### Colors the user picks

Offer `blood::BLOOD_SWATCHES`. Show stored colors with `Theme::project_color`, which keeps blood as it is and turns every other hue into blood that still differs from its neighbors. `studio_ui::aged` does the same for a color that is not stored, such as the bands of an equalizer.

### The pictures

`scripts/blood/build-sprites.py` draws `assets/blood/*.png` and writes `crates/ui/src/blood/sheet.rs`. It needs numpy, scipy and Pillow and gives the same files each time. Do not edit either by hand.

`python3 scripts/blood/check-hue.py capture.png` lists every box of pixels that is not blood.

## Words

Names of tools, panels, menus and parameters stay plain, so the manual, the shortcuts and MCP still apply. The blood goes in what the app says around them: empty states, notifications, progress, dialogs, the about text. Short, dry, first person never. An error still says what failed and what to do.

## Done

Melorrhagia is finished when, on all four themes:

- `check-hue.py` passes on captures of the main window, the mixer, every dialog and every plugin editor
- no text renders in a system font where our typeface has the character
- the contrast tests pass as they were written
- `frame_bench` is within its limit and an idle window draws nothing
- the icon, installers, website, README and docs are Melorrhagia's own
