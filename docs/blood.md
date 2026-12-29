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

## Words

Names of tools, panels, menus and parameters stay plain, so the manual, the shortcuts and MCP still apply. The blood goes in what the app says around them: empty states, notifications, progress, dialogs, the about text. Short, dry, first person never. An error still says what failed and what to do.

## Done

Melorrhagia is finished when, on all four themes:

- `check-hue.py` passes on captures of the main window, the mixer, every dialog and every plugin editor
- no text renders in a system font where our typeface has the character
- the contrast tests pass as they were written
- `frame_bench` is within its limit and an idle window draws nothing
- the icon, installers, website, README and docs are Melorrhagia's own
