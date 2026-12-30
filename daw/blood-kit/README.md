# The blood kit

Everything a screen of Melorrhagia is drawn with: marks, glyphs, four themes, the widgets, and the host that joins a window of `ui` with our canvases. It is the port of `crates/ui`. How to write a panel on it is in [docs/porting-ui.md](../../docs/porting-ui.md), and what the marks mean is in [docs/blood.md](../../docs/blood.md).

The package is called `bloodkit`, so names read `bloodkit.Knob`. `ui` is taken by the package of Blood under it.

| Folder or file | Content |
| --- | --- |
| `ink`, `seed`, `brush`, `marks`, `ribbon`, `age` | Colors, chance that repeats, and the brush with every mark |
| `palettes`, `theme`, `contrast` | Clot, Gauze, Flesh, Vein, and readable ink on any face |
| `clock` | The pulse and the Bleeding setting |
| `stage`, `host` | Canvases in a frame of `ui`, the window, captures, the loop |
| `seat` | A window without a graphics card, for tests |
| `touch/` | From input to `Event`, `Turn` and `State`: drags, fine mode, reset, wheel, keys, focus, tooltips |
| `widgets/` | The widgets |
| `glyphs/` | 84 glyphs as shapes (package `bloodkit.glyphs`) |
| `pack/`, `pictures/` | The program that packs sheets and glyphs, and the source it writes |
| `gallery/` | Every mark, glyph, widget and state in the four themes |
| `desk/` | A small studio: the example to copy from, and the benchmark |

## Widgets

`Knob`, `Fader`, `Meter` with `Holds`, `LevelBar`, `ClipLight`, `StepButton`, `StepStrip`, `ToolButton`, `Lcd`, `KeyStrip`, `SampleView`, `CurveView`, `Panel`, `Tip`, and `Brush.wave` for waveforms are the ones of `crates/ui`. gpui-component gave the Rust app its buttons, tabs, menus and text fields. Here they are `TextButton`, `Tab`, `menu_view`, `menu_bar_view` and `Theme.field`, and for forms `Dialog`, `FormButton`, `Check`, `Selector`, `LineTab`, `field_spec` and `icon_view`, all flat as in Rust.

## Run it

Start in the root of the repository.

```sh
blood test daw/blood-kit                        # also the tests of the desk
blood run daw/blood-kit/gallery -- FOLDER       # marks-*.png and widgets-*.png in four themes
blood run daw/blood-kit/desk                    # the window
blood run daw/blood-kit/desk -- capture FOLDER  # pictures of the desk
blood run daw/blood-kit/desk --release -- bench # the cost of frames
blood run daw/blood-kit/pack                    # after a change to a sheet or a glyph
python3 scripts/blood/check-hue.py PICTURE      # nothing but blood in it?
```

## Open a window

```blood
extern service Live {
    @c_symbol("mixer_live")
    fn callback() -> std.ffi.CFn<ui.LiveEventCAbi>
}

@c_fn("mixer_live")
pub fn on_live(_window: u64, event: ui.engine.HostEvent, state: u64) -> u64 needs { ui.WindowHost } {
    bloodkit.live_frame<Msg, Mixer>(event, state)
}

let host = bloodkit.Host.open<Msg, Mixer>("Mixer", 900.0, 400.0, .Standard { min_w_pt: 400.0, min_h_pt: 200.0 }, Mixer {})?
bloodkit.run<Msg, Mixer>(move host, Live.callback())
```

The callback is there for one case. While a hand holds the edge of a window on macOS, AppKit runs a loop of its own and `poll` does not return. `ui` would redraw from its last view, and it knows nothing of canvases. The kit cannot have the callback itself, because C calls it without a type for the app. Name its symbol in `ffi: Ffi { symbols: ["mixer_live"] }` of the package.

## How a frame comes about

1. `ui` runs the view when a message changed something, lays it out and encodes its own boxes and text. `View.painted` leaves an empty box with a typed id and a `rev`.
2. `Stage.open` takes the lists and goes through the boxes. A canvas whose `rev`, place and clip are the same is copied from the frame before. The others are painted.
3. Canvases marked `live` come last. While only they move, for meters and the playhead, `Stage.again` cuts the lists back to that point and paints them again. Such a frame has no layout.
4. The lists go back to the window and out in one instanced draw for each layer.

All marks and glyphs lie in one texture of 2048 by 1664 pixels, 13.6 MB on the graphics card. Its channels hold tone, gloss, the tone once dried, and coverage. The shader tints, so a color costs no memory. The Rust kit bakes a texture for each tint and caps them at 96 MiB.

Blood cannot embed a file. `pack` writes the texture as deflated lines of base64 in [pictures/atlas.blood](pictures/atlas.blood), 2.6 MB of source. It adds about 2.4 MB to a program and nothing you notice to the build: a release build takes 2.6 s after a change, 20 s with an empty cache.

## Numbers

Milliseconds of the UI thread for one frame, view, layout and painting together. Apple M6, release build, window of 1440 by 810 points at two pixels each, without a window on the screen. Each phase ran 600 frames, and the table has the best of six runs. The proof is the first try at this look in Blood (`spikes/ui`, in the history before this folder). Its runs alternated with these on the same machine.

| Phase | Proof p50 | p95 | p99 | Desk p50 | p95 | p99 | Sprites, proof and desk |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Meters and playhead | 0.118 | 0.144 | 0.163 | 0.142 | 0.162 | 0.182 | 7,652 and 11,610 |
| Scroll the playlist | 0.289 | 0.319 | 0.376 | 0.398 | 0.426 | 0.443 | 7,742 and 11,245 |
| Zoom at the pointer | 0.264 | 0.340 | 0.386 | 0.334 | 0.379 | 0.398 | 5,787 and 8,317 |
| Scroll, zoomed far out | 0.129 | 0.165 | 0.205 | 0.145 | 0.164 | 0.190 | 10,554 and 11,182 |
| Scroll the piano roll | 0.262 | 0.295 | 0.309 | 0.342 | 0.368 | 0.373 | 3,891 and 6,748 |
| Turn a knob | 0.267 | 0.294 | 0.299 | 0.317 | 0.402 | 0.595 | 7,654 and 11,288 |

The desk is slower in total because it shows about half as much again: a menu bar, more widgets, more marks. For each sprite it costs the same or less, 35 against 37 ns while the playlist scrolls. The proof allocated up to once in a frame, the desk never does. The p95 and p99 of the knob come from bursts in which the whole frame, layout included, takes 2.5 times as long. With the phases in another order the same slowdown hit the piano roll, 0.93 instead of 0.34 ms, so it comes from the machine and not from the knob. Compare only runs that alternate.

A release build takes 19.5 s with an empty cache and 2.6 s after a changed constant, `blood check` 0.6 s. The desk is a program of 4.9 MB with everything inside. Its window uses 132 MB of memory and no processor time at rest.

## What differs from the Rust kit

- The stains of Flesh are a little darker, or muted text on the lightest spot of one would fall to 3.8:1.
- The line around a control with the keyboard is drawn by hand. The Rust app draws it straight, two points inside the edge.
- The glow of a button with the keyboard lies inside its edge, because a canvas ends there. The one of a text field lies outside, as in Rust.

Everything else that is plain in the Rust app is plain here: buttons, menus, tooltips, panels, number displays, steps, faders, meters, level bars, keys, caps, dots, the dials of knobs, and curves with their handles. `Brush.path`, `Brush.bow` and `Brush.rule` draw such smooth lines, and `Brush.trace` and `Brush.arc` the wet ones.

## Plain boxes, dots and signs

`Brush.plate` is a box with smooth round corners, `Brush.edged` the same with a line around it, `Brush.dot` a smooth dot. `Brush.sign` draws the check mark and the chevrons of assets/icons/blood. A plate is seven sprites and a dot is one.

A menu item with a glyph before its label sets `m.picture(bloodkit.picture_of(glyph))` right after `m.item(..)`.

Number displays use `FACE_DISPLAY`: Menlo, Consolas or DejaVu Sans Mono, as in the Rust app. Empty slots of the mixer use `FACE_ITALIC`, the slanted face of the system. `upload_atlas` registers both.

A channel button shows its project color as a light tint with dark text: `theme.project_color(stored).lifted(0.73)`.

## Limits

- A screen reader sees a name, a role and for toggles the state. It can press. It cannot step a value: `ui` does not deliver increment and decrement, so knobs need the arrow keys. What lies inside one canvas, such as the clips of a playlist, has no name unless the view adds a node for it.
- Text lies over the marks of its own layer. A panel over a canvas needs a face, and `Panel` has one.
- An instance with an unknown image stops the program. The hosts would drop the whole frame without a word.
- Windows and Linux compile and pass the tests that need no screen. Nobody has looked at a frame there.
- Not tried: a screen with 120 Hz, moving a window between screens of different density, VoiceOver.
