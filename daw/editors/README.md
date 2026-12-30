# Editors

The playlist and the piano roll in Blood, and the timeline they share. They port `crates/editors/src/shared`, `playlist` and `piano_roll`. The pitch editor is the package `editors.pitch` in `pitch/`, and the audio editor `editors.audio` in `audio/`. The automation editor, a dialog, is `editors.automation` in `automation/`.

An `Editor` keeps what is its own: scroll, zoom, tool, selection, a drag in progress. The project and the transport it reads from `state.Studio`, and it changes them only through `state`.

| Folder | What is in it |
|---|---|
| `timeline/` | Geometry, zoom and scroll, snapping, bars and beats, tools, resizing. No state and no drawing |
| `editor/` | What both editors do: presses, drags and releases, edits, commands, keys, menus, the title bar, property popovers, painting |
| `playlist/` | Clips, tracks, markers, fades, gain, the picker with patterns, audio and automation, drops |
| `piano_roll/` | Notes, chords, the keyboard, the lane under the grid, curves, note properties |
| `bench/` | Pictures and frame times without a window |

## Put an editor into the app

[docs/porting-ui.md](../../docs/porting-ui.md) has the contract for every panel. An editor adds this to it:

- `Editor.new(.Playlist)` or `Editor.new(.PianoRoll)` makes one. Its canvases are the families 400 and 500.
- `follow(mut s)` before each frame reads what changed. It answers whether something has to be drawn again.
- `header` draws the title bar and `view` the rest, both with the theme. `keys` declares the shortcuts while the panel has the focus.
- `told(news, mut s)` hears the news of the state.
- `drop(payload, at, mut s)` takes what was dragged from another panel, and `carries()` answers what this one lets out.
- `take_asks()` hands over what another part has to do. See the limits below.
- Its messages hold typed text and are not `Copy`. `daw/app/desk.blood` hands its commands on with `pass_on`.

A new editor adds a `Kind`, a family in `editor/ids.blood` and a folder of its own. Gestures, snapping, the title bar and the scrollbars are shared.

## Speed

`blood build editors.bench.main --release -o target/blood/editors-bench`, then `target/blood/editors-bench bench PROJECT`. The project is laid end to end until the playlist has 4,000 clips and the busiest channel 5,000 notes.

Time of the main thread for a whole frame in ms, night-drive at 1920 x 1080 on an M6 that other programs used too. The numbers are the slowest of the runs. Nothing is drawn at rest.

| | p50 | p95 | p99 |
|---|---|---|---|
| Playlist, song plays | 0.15 | 0.22 | 0.25 |
| Playlist, scroll | 0.36 | 0.49 | 0.56 |
| Playlist, zoom | 0.15 | 0.40 | 0.49 |
| Playlist, drag 1,000 clips | 0.21 | 0.50 | 0.55 |
| Whole song in view, scroll | 0.64 | 0.84 | 1.11 |
| Whole song in view, drag 1,000 clips | 0.65 | 1.28 | 1.34 |
| Piano roll, song plays | 0.03 | 0.09 | 0.13 |
| Piano roll, scroll | 0.12 | 0.24 | 0.30 |
| Piano roll, zoom | 0.11 | 0.18 | 0.22 |
| Piano roll, drag 1,000 notes | 0.22 | 0.33 | 0.38 |

Painting alone, against the bench of the Rust editors with the same number of things in view:

| | Rust, median | Blood, p50 |
|---|---|---|
| Playlist, 880 clips | 0.797 | 0.216 |
| Playlist, 2,800 clips with audio | 2.431 | 0.446 |
| Piano roll, 2,560 notes | 0.186 | 0.106 |

The time of the graphics card is in neither table.

### The editors of a clip

Time of the main thread for an event and its frame in ms. `melorrhagia --bench-clips` and the test `clip_bench` of `crates/app` make the same moves.

| | Rust, p50 / p95 / p99 | Blood, p50 / p95 / p99 |
| --- | ---: | ---: |
| Audio editor, ten minutes of stereo, scroll | 1.36 / 2.05 / 2.30 | 0.52 / 0.85 / 1.03 |
| The same, zoom | 1.47 / 2.15 / 2.28 | 0.39 / 0.67 / 0.92 |
| Pitch editor, five minutes of voice, scroll | 2.46 / 3.25 / 3.87 | 1.60 / 2.64 / 2.72 |
| The same, drag a note | 1.79 / 3.00 / 4.52 | 1.23 / 2.21 / 2.26 |
| The same, drag all notes | 1.83 / 2.77 / 3.15 | 1.21 / 2.08 / 2.30 |
| Automation editor, 5,000 points, drag a point | 7.23 / 9.05 / 10.78 | 0.97 / 1.63 / 1.70 |
| The same, drag all points | 7.09 / 8.01 / 8.51 | 0.66 / 0.94 / 1.32 |

Release builds, a window of 1600 x 1000 points, 400 frames of each move, on a Mac busy with other builds. Rust is the quietest of three runs and Blood the slowest of three. Rust is measured on the clock, Blood by the time its thread spent on a core, so a busy Mac counts against Rust only. In the quietest run of all, with the profile `quick`, Rust had a 95th percentile of 1.56, 1.75, 2.72 and 8.05 ms for the two moves of the audio editor, the scroll of the pitch editor and the drag of all points. The graphics card is in neither column. At rest Blood draws 0 of 400 frames.

A dense envelope was 7.6 ms at the median until the editor left out the handles that the squares of the points hide. The picture is the same to the pixel.

## Pictures

`target/blood/editors-bench capture PROJECT FOLDER PACKS` writes the scenes of the Rust app's `window_shot`, and a few more. `PACKS` is the whole path of `assets/packs`; without it the waveforms of built-in samples are missing.

## Limits

- `Editor.asks` holds what the app has to do: open the pitch editor or the automation editor, turn audio into notes, consolidate, find the tempo. `App.answer_asks` orders it from the rig. The search for a tempo gives its result to `tempo_found`.
- A press on another panel does not close an open property popover.
- The entry "Glue" in a menu has no glyph, because `ui.MenuNode` has none.
- An edit that is refused says why in the hint of the app.
- Menus, text fields and the colors of a project are drawn by the kit and differ a little from the Rust app: menus have a texture, smaller rows and a splat as the check mark, and pools have no dark streak.
