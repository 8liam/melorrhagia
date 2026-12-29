# The blood interface in Blood's `ui` package

Yes on macOS: the playlist, piano roll, channel rack and mixer run in Blood 0.0.26 with our look, 60 frames a second at 4% of a core, and nothing drawn at rest. No on Linux until we patch `ui`: its Linux host ignores custom shaders, and our marks need one. Windows takes custom shaders in HLSL, which nobody has written or tried yet.

The picture is `/Volumes/predator/melorrhagia-shots/port/ui-proof.png`, with `ui-proof-menu.png`, `ui-proof-roll.png` and `ui-proof-marquee.png` beside it. Next to `kit/main-clot.png` from the Rust app, clips, pads, channel names and colors match. Differences: this toolbar and browser hold fewer things, title bars and stains are stronger than in the Rust picture, and text uses the default font of `ui` at slightly different sizes. `scripts/blood/check-hue.py` passes on all four.

## Run it

Start every command in `spikes/ui`, because sheets and shader are read from disk by relative path.

```sh
export PATH=$HOME/.blood/bin:$PATH
blood build --release -o out/proof
blood test
./out/proof                     # the window
./out/proof capture out/a.png   # a picture without a window; also marks, roll, menu, marquee
./out/proof bench               # frame costs, 8 s
./out/proof check               # opens a real window for about 12 s and tries the Mac parts
```

## Numbers

Apple M6, 1440 by 810 points at double density, 2,000 clips on 40 tracks, 5,000 notes. Times are milliseconds of the UI thread for one frame, including the event that caused it, layout, painting and handing the frame to Metal. 600 frames each. Other builds were running (load 8), so read p99 as an upper bound.

| Phase | p50 | p95 | p99 | max | Allocations | Sprites | Texts |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 32 meters and playhead | 0.115 | 0.165 | 0.203 | 0.287 | 0 | 7,652 | 283 |
| Scroll the playlist | 0.290 | 0.393 | 0.481 | 0.593 | 1 | 7,742 | 278 |
| Zoom at the pointer | 0.308 | 0.435 | 0.486 | 0.541 | 1 | 5,787 | 231 |
| Scroll, nearly the whole song in view | 0.133 | 0.254 | 0.322 | 0.384 | 1 | 10,554 | 66 |
| Scroll the piano roll | 0.263 | 0.373 | 0.449 | 0.477 | 1 | 3,891 | 65 |
| Turn a knob | 0.258 | 0.290 | 0.316 | 0.324 | 1 | 7,654 | 283 |
| Rest | no frames | | | | 0 | | |

- Painting all 7,700 sprites and 280 texts takes about 0.04 ms, measured by the wall clock over 200 repeats. Most of a frame is layout and present inside `ui`.
- With the graphics card, a whole headless frame takes 2.0 to 2.2 ms on the wall clock.
- In a real window, playing: 60 frames a second, 3.7% of a core for the whole process. That is the pace the screen asked for.
- In a real window, at rest: 0 frames in 3 s, 0.02% to 0.09% of a core. The loop sleeps for up to 2 s at a time.
- Memory: 134 MB resident with the window open, of which 16 MiB is the atlas. Tinting costs no memory, because the shader does it. The Rust kit bakes a texture for each tint and caps them at 96 MiB.
- Build: 2.7 s into an empty store (packages already downloaded), 1.5 s after changing one line, both `--release`. A debug build took 0.6 s and `blood check` 0.4 s. The program is 2.5 MB.
- Start to a finished PNG without a window: 0.11 s.

There is no Rust number to hold this against. `docs/development.md` describes `frame_bench`, but the repository records no result, and I did not build the Rust app. So "within 15% of Rust" is unproven. `frame_bench` also has the real project with more panels in it, so compare only after running both on the same content.

## What works

| Thing | State | Where |
| --- | --- | --- |
| Tinted, stretched and sliced marks | Works, one instanced draw for all sprites of a band | `kit/`, `shader/blood.metal` |
| Playlist and piano roll: scroll, zoom at pointer | Works | `app/playlist.blood`, `app/model.blood` |
| Drag, resize at edges, marquee, undo | Works | `App.press`, `App.drag` |
| Knobs with fine drag, steps, meters, dropdown, text field, tooltip, menu with submenu | Works | `app/view.blood`, `app/panels.blood` |
| Glyphs at 15 points | Works, SVGs drawn into the atlas and set on whole pixels | `kit/atlas.blood`, `Brush.glyph` |
| Picture without a window | Works | `SurfaceMode.Headless`, `Window.screenshot` |

Mac features. Line numbers are those of the locked packages, `ui` and `ui.desktop` 0.0.26.

| Feature | State | Source |
| --- | --- | --- |
| Our own menus with shortcuts | Needs FFI, works here. `ui` builds a fixed menu bar | `mac/shell_mac.m:2423`, ours in `native/native.m` |
| Open and save dialogs | Works. `check` opens one and cancels it; saving was not tried | `desktop.blood:115` and `:120` |
| Files dropped from Finder | Missing in `ui`, which only reserves a capability. FFI view works here with an imitated drop. A drag by hand from Finder was not tried | `window/caps.blood:60` |
| Second window | Works, up to 16 | `ui_host_abi.h:30` |
| Text clipboard | Works | `window/core.blood:707` and `:712` |
| Files and PNG on the clipboard | In `ui.desktop`; reading was called on an empty clipboard, writing was not tried | `desktop.blood:155` to `:170` |
| High density | Works, drawn at double density | `mac/shell_mac.m:2880` |
| A view for a plugin | Works with FFI: `View.surface` reserves the room, we put an `NSView` there. No real plugin was loaded | `view.blood:3187`, `mac/shell_mac.m:5296` |
| Cursors | Arrow, hand, text, and both resize cursors. No pencil, scissors or grab | `host/abi.blood:102` |

## How marks are drawn

Three ways were on offer. Canvas nodes stop at 256 strokes and 128 triangles (`canvas.blood:97`). Material slots bind no texture. Image instances are 64 bytes each and are drawn thousands at a time, so I use those.

1. All 15 sheets, the glyphs and one white square go into a single 2048 by 2048 texture. Its channels hold wet tone, gloss, dried tone and coverage.
2. `Window.reload_shaders` (`window/core.blood:1572`) replaces the shaders of `ui` with a copy in which the image pass reads those channels and the tint. `tools/build-shader.py` makes the copy.
3. The view leaves an image box with a number where a canvas goes. After `ui` has encoded its frame, `Stage` takes the lists, removes the boxes and lets the app append sprites, strokes and text with the clip and stacking order of the box.
4. `ShellCore.plan_frame` runs again, because its plan names the textures in the lists. Then the frame is presented.

Meters, playhead and clock are painted last. While only they move, `Stage` cuts the lists back to that point and paints them again. There is no layout in such a frame and no allocation.

Step 3 uses fields that `ui` leaves public but tells people not to touch: `Window.core.fb`, and `scene.slab`. An update of `ui` can break it. The version is locked in `package.lock`.

Baking tints stays possible, for example on an unpatched Linux. That is what the Rust kit does, and its 96 MiB cap would come with it. I did not build that path.

## Architecture for the real interface

Four layers. Each knows only those before it.

1. `blood.kit`: atlas, brush, marks, stage, themes. No knowledge of a song.
2. `project`: the song and pure edits on it. Tested without a window.
3. `panels`: for each panel a state, a `Msg`, a view that places canvases, and painters.
4. `desk`: windows, menus, dialogs, drops, plugin views, and the loop.

```blood
// blood.kit
pub fn canvas<Msg>(mut v: ui.View<Msg>, key: str, w: f32, h: f32, id: u32)
pub fn Brush.pool(mut b: Brush, x: f32, y: f32, w: f32, h: f32, ink: Ink, seed: Seed)
pub fn Brush.smear(mut b: Brush, x: f32, y: f32, w: f32, h: f32, flow: Flow, ink: Ink, seed: Seed)
pub fn Brush.words(mut b: Brush, words: str, x: f32, y: f32, w: f32, h: f32, font: Type, ink: Ink)
pub fn Stage.open(mut s: Stage, mut window: ui.Window, bytes: [u8])
pub fn Stage.keep_still(mut s: Stage)

// panels
pub fn draw(app: App, mut v: ui.View<Msg>)
pub fn on(mut app: App, move msg: Msg, move cmds: ui.Cmds<Msg>) -> ui.Cmds<Msg>
pub fn paint(mut b: kit.Brush, app: App, spot: kit.Spot)
pub fn moves(id: u32) -> bool

// desk
pub fn Host.open(w: f32, h: f32, mode: ui.SurfaceMode) -> Host
pub fn Host.frame(mut h: Host, mut app: App, moving: bool) -> bool
pub fn Host.poll(mut h: Host, mut app: App, wait_ms: u64, mut asked: Vec<Choice>) -> bool
```

State has one owner, `App`. Messages are plain enums, one per panel, wrapped by the window's `Msg`. Use one canvas for each grid and one for each control that has its own hover. The engine should hand meters and playhead over as a small copied snapshot that `tick` reads, never as messages.

Before the real thing: give canvases a typed id (`enum Spot`) instead of number ranges, and keep the last encoded still part per canvas so that turning a knob does not repaint the playlist.

## Do we need to vendor `ui`?

For macOS, no. Everything here is our own package plus about 190 lines of Objective-C. For Linux, yes: `blood_ui_reload_shaders` in `linux/shell_linux.c:2619` returns 0 and does nothing. The patch is our image pass in `linux/shaders.wgsl.inc`. I recommend vendoring for all three systems. `ui` is under the MIT license, so we may. The same patch can then

- hold our image pass in Metal, HLSL and WGSL, with no recompiling at the start,
- add a real hook between encoding and presenting, in place of step 3 and 4 above,
- add menus, file drops and more cursors to the hosts.

The cost is that we merge 47,000 lines of Blood and the native hosts with each release. The Mac host alone is 22,000 lines. The three changes touch few places.

## Limits and bugs

- **A bad picture number loses the whole frame.** `v.image("a", size, ui.ImageId.external(ui.ExternalSlot { raw: 5000 }))` and then `window.present(...)` returns 0. No message, no error, an unchanged window. Numbers above the limit should fail where they are made.
- **Resizing the window freezes our canvases until the mouse is let go.** I read this in the source and have not watched it happen. During a resize AppKit keeps control, `ui` redraws by itself from its last view (`window/shell.blood:475`), and it does not know our canvases. `ui.poll_live` accepts a callback of our own, which is the way to fix it.
- **Text always lies over sprites of the same layer.** A panel needs a background color in its `Style`, or the names of the clips below show through it. The order in a band is boxes, triangles, images, strokes, icons, text.
- **Text over a menu layer has no public flag.** The host reads bit 128 of a text run (`mac/metal_mac.m:4130`), but 0.0.26 has no constant for it. `kit/config.blood` defines ours.
- **Each event runs the view an extra time** to find out who wants it. That is 0.04 ms here and grows with the view.
- **No way to embed files.** Sheets and shader must lie next to the program.
- **Shaders cannot be checked at build time here**, because the Metal toolchain is not installed. A mistake shows at start.
- **`ui.kit` widgets take only the light and dark theme**, so every control we show is our own.
- **Screen readers cannot see what lies in a canvas.** Clips, notes and our icon buttons need labels of their own. I did not try VoiceOver.

## Things the compiler taught me

- A closure that captures cannot be stored with `let`. Hand it straight to a call, or write a `priv fn`.
- `catch` with `_` cannot read the error when several types can fail. Write one arm for each type.
- A struct with a `str` in it cannot be `Copy`. Keep text out of messages that must be.
- A test takes no `fails`. Use `?` in its body.
- `std.os.args()` leaves out the name of the program.
- Post real `HostEvent`s in tests (`Window.post_event`, then `poll`). That way the right button and the modifier keys are covered, which `ui.Input` cannot express.
- `Vec.truncate` and `std.mem.swap` on kept lists make a frame without allocations easy.

## Not covered

- Linux and Windows. Nothing here ran there.
- A 120 Hz screen, moving between screens of different density, full screen, and input methods in the text field.
- Snapping notes, editing in the piano roll (it scrolls and zooms only), docking of panels, and more than one floating panel over another.
- `blood lint` leaves three warnings about catch-all arms, all on purpose: they report a failure to the user as text or skip a check.
