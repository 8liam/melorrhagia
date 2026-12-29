# Porting a panel from gpui

This page tells you how to port one panel or editor of `crates/panels`, `crates/editors` or `crates/app` to Blood. Read [porting.md](porting.md) first: it has the rules for packages, tests and the language. [blood.md](blood.md) says what the marks mean.

You need three packages. `ui` is our copy of Blood's interface package ([daw/ui-fork](../daw/ui-fork/PATCHES.md)). It lays out the view, routes input and shows text and layers. `bloodkit` ([daw/blood-kit](../daw/blood-kit/README.md)) has marks, themes, glyphs and all widgets. `bloodkit.glyphs` names the glyphs. The best thing to copy from is [daw/blood-kit/desk](../daw/blood-kit/desk/desk.blood), a small studio with a playlist, a rack, a mixer, menus and tests.

## The idea

A gpui view is an object that owns state, handles events in closures and paints in `render`. In Blood these are four things:

| Part | What it is | Where |
| --- | --- | --- |
| State | a struct. The only owner of what the panel shows | `rack.blood` |
| Messages | a small enum. The only way state changes | `rack.blood` |
| View | says which boxes there are and what they listen to. Changes nothing | `draw` |
| Painter | fills the canvases the view left | `paint` |

`ui` calls `draw` after a message, never on its own. So a panel at rest costs nothing.

## Port one panel

1. List what the Rust view shows, every gesture, every key and every menu. The tests of the Rust panel are part of this list.
2. Write the state. Values that come from the project stay in the project. The panel keeps only what is its own: scroll, selection, what is open.
3. Make a function for each family of widgets that builds the widget from the state. The view, the painter and the messages all call it, so they cannot disagree.
4. Write `draw`, then `paint`, then `on`.
5. Take a picture and lay it next to the one of the Rust app (`scripts/blood/capture.sh`). Sizes and places should match to the point.
6. Port the tests as posted events.

## A panel from start to end

```blood
/// Two faders and a mute button.
namespace mixer

// Families of canvases. The index tells the members of one apart.
const FADER: u32 = 1
const MUTE: u32 = 2

@derive(Copy)
pub enum Msg { Touch(bloodkit.Event), Close }

pub struct Mixer {
    touch: bloodkit.Touch = bloodkit.Touch.new()
    theme: bloodkit.Theme = bloodkit.Theme.of(.Clot)
    levels: Vec<f32> = [0.8, 0.8]
    muted: bool = false
}

fn Mixer.fader(m: Mixer, i: u64) -> bloodkit.Fader {
    bloodkit.Fader {
        range: bloodkit.Range { value: m.levels[i], default: 0.8 }
        label: "Level", words: .Some(bloodkit.format_db)
    }
}

fn Mixer.mute(m: Mixer) -> bloodkit.ToolButton { bloodkit.ToolButton { glyph: .Mute, active: m.muted, label: "Mute" } }

fn id(family: u32, index: u64 = 0) -> ui.CanvasId { ui.CanvasId { family, index: index.to_u32() } }
fn sent(e: bloodkit.Event) -> Msg { .Touch(e) }

impl ui.App<Msg> for Mixer {
    fn draw(m: Mixer, mut v: ui.View<Msg>) {
        v.key(.Escape, ui.Mods {}, .Close)
        v.stack("root", ui.Box.fill()) { mut v =>
            v.row("strips", ui.Box { w: .Fill, h: .Fill, gap: 8.0 }) { mut v =>
                for i in 0..m.levels.len() {
                    v.stack_at("strip", i, ui.Box { w: .Fixed { pt: 24.0 }, h: .Fill }) { mut v =>
                        m.fader(i).view(mut v, "fader", id(FADER, i), m.touch, sent)
                    }
                }
                m.mute().view(mut v, "mute", id(MUTE), m.touch, sent)
            }
        }
    }

    fn on(mut m: Mixer, msg: Msg, mut cmds: ui.Cmds<Msg>) {
        match msg {
            .Close => {}
            .Touch(e) => {
                m.touch.hear(e, mut cmds, sent)
                let i = e.id.index.to_u64()
                match e.id.family {
                    FADER => {
                        let turn = m.touch.turn(e, m.fader(i).range)
                        m.levels[i] = turn.value
                        // Write the undo step when `turn.committed`, not at each move.
                    }
                    MUTE => if m.touch.press(e) { m.muted = !m.muted }
                    _ => {}
                }
            }
        }
    }
}

impl bloodkit.Painter for Mixer {
    fn paint(m: Mixer, mut b: bloodkit.Brush, spot: ui.CanvasSpot) {
        let area = bloodkit.whole(spot)
        let seed = bloodkit.Seed.canvas(spot.id)
        let state = m.touch.state(spot.id)
        match spot.id.family {
            FADER => m.fader(spot.id.index.to_u64()).paint(mut b, area, m.theme, state, seed)
            MUTE => m.mute().paint(mut b, area, m.theme, state, seed)
            _ => {}
        }
    }

    fn look(m: Mixer) -> bloodkit.Look {
        bloodkit.Look { cursor: m.touch.cursor, light: m.theme.light, paper: m.theme.choice.name().len() }
    }
}
```

`paper` must change with everything that no `rev` tells of: the theme and the accent.

A panel is part of a window with other panels. Give it functions `view(m, mut v, touch, send)`, `paint(m, mut b, spot)` and `heard(mut m, e, mut touch)` instead of the two `impl`s, and let the window call them. One `Touch` belongs to the whole window. Families are numbers of the window, so take them from its config. Those from 1000 on belong to the kit: `PANELS`, `MENUS`, `MENU_BAR`, `TIPS`.

## Idioms

| gpui | Here |
| --- | --- |
| `Entity<T>`, `cx.new` | a field of the app's state |
| `impl Render`, `div()` | `draw` with `v.row`, `v.col`, `v.stack` |
| `div().flex().gap_2().px_3()` | `ui.Box { gap: 8.0, pad: ui.Insets.xy(12.0, 0.0) }` |
| `.w_full()`, `.w(px(80.))` | `w: .Fill`, `w: .Fixed { pt: 80.0 }` |
| `.absolute().left(x).top(y)` | a `stack` whose child is a box with `pad: ui.Insets { left: x, top: y }` |
| `.id("mute")`, `.id(("step", i))` | the key: `v.stack("mute", ..)`, `v.stack_at("step", i, ..)` |
| `canvas(prepaint, paint)` | `v.painted(key, size, id, rev)` or `v.painted_sized`, and `paint` |
| `window.paint_quad`, `paint_path` | `b.pool`, `b.smear`, `b.fill`, `b.stroke`, `b.follow` |
| `ShapedLine`, `paint_text` | `b.words(text, x, y, w, h, type, ink)` |
| `cx.theme().colors().panel` | `theme.panel`, an `Ink` |
| `color.opacity(0.4)` | `ink.veil(0.4, face)`, see [Traps](#traps) |
| `on_click` | `Sense.Press` in `bloodkit.listen`, `touch.press(e)` in `on` |
| `on_drag`, `on_mouse_move` with state in the view | `Sense.Drag` or `Sense.Surface` and the acts `Down`, `Drag`, `Up`, `Cancel` |
| `on_scroll_wheel` | `Sense.Surface` and `Act.Scroll`. Positive goes right and down |
| `.hover(..)`, `.active(..)` | `touch.state(id)`: `hover`, `held`, `focus`, `shown` |
| `.cursor_pointer()` | `cursor` in the `Control`, and `look()` returns `touch.cursor` |
| `FocusHandle`, `track_focus` | `tab: true` in the `Control`. `touch.keyed()` tells whether a control has the keys |
| `actions!`, `KeyBinding` | `v.key(key, mods, msg)`. The focused control hears a key first |
| `cx.notify()` | nothing. A message always draws |
| `cx.spawn`, `Timer::after` | `cmds.after(time, msg)` |
| `cx.request_animation_frame` | `advance` returns true while something moves, and the canvas is `live` |
| `cx.subscribe`, `cx.emit` | a message, or a return value of the function that handled the event |
| `Tooltip` | `touch.tip_owner()` and `bloodkit.Tip` |
| `PopupMenu`, `ContextMenu` | `ui.Menu` with `bloodkit.menu_view`, `menu: true` in the `Control` |
| `Dropdown` | an `Lcd` with `menu: true`, and `touch.drop_down(e)` |
| `TextInput` | `v.field` with `theme.field(..)` |
| `FloatingPanel` | `bloodkit.Panel` |
| `uniform_list` | one canvas that paints the rows that show, see [Speed](#speed) |
| `overflow_y_scroll` | `v.scroll` for boxes, an offset in the state for a canvas |
| cached views | the `rev` of a canvas |

## Gestures

`Touch` has the rules of the Rust widgets, so no panel writes them again.

- A drag up turns a value up. Command makes it finer. It stops at the default, except with Shift. Option and a click go back to the default.
- The wheel turns by one step for each notch. With `page: true` in the `Range` the wheel belongs to the page, unless the control has the focus or a modifier is held.
- Arrow keys step, with Shift finely. Page Up and Page Down go further. Home resets.
- `Turn.changed` comes with each move, `Turn.committed` once at the end. Send the value to the engine with the first and write the undo step with the second.

Always call `touch.hear(e, ..)` first. It keeps hover, focus, cursor, tooltip and the open menu. Then hand the event to the one reader for its family: `turn`, `press`, `steps`, `pulled`, `panel`, `pick` or `menu_bar`. The reader is also what ends a drag, so an editor that reads `Act.Up` by itself calls `touch.press(e)` there.

## Tests

`bloodkit.Seat` is a window without a graphics card. It runs the view, paints every canvas and takes the events a real window sends, so a test covers layout, hit testing, messages and painters.

```blood
test "a click on Mute mutes" {
    provide { std.sys.Host, ui.WindowHost } {
        let s = bloodkit.Seat.new<Msg, Mixer>(Mixer {}, 400.0, 300.0)
        assert s.click_on(id(MUTE)) && s.app.muted
        s.drag([10.0, 100.0], [10.0, 60.0])
        s.at(ui.engine.EV_SCROLL, 0.0, -20.0)
        s.key(ui.tokens.KEY_TAB)
        s.wait(500)
        assert s.app.levels[0] > 0.8
    }
}
```

The package needs `test_caps: [.Env, .Fs, .Clock]`. `EV_SCROLL` has the way the content moves, so the opposite sign of `Act.Scroll`. `seat.blood` has the codes of the arrow keys and the modifiers.

Do not test colors with numbers from a picture. Compare inks from the theme, or the marks in `s.stage.brush.out`.

## Pictures

`bloodkit.capture<Msg, Mixer>(Mixer {}, 400.0, 300.0, "out/mixer.png")` draws one frame without a window, at two pixels for each point. It needs a graphics card, so it is a mode of a program and not a test. To show a tooltip or a hover, open a `Host` with `.Headless`, send it input and call `capture` on it. `pictures` in [main.blood](../daw/blood-kit/desk/main.blood) does that.

Look at the picture in all four themes. Then run `python3 scripts/blood/check-hue.py` on each.

## Windows, files and the system

| Need | Use |
| --- | --- |
| Menu bar of macOS | `Window.set_menu_bar(menu)`, choices arrive as `ui.NativeNote` |
| Files dropped on the window | `Window.accept_files(true)`, then `ui.NativeNote` and `Window.dropped_files()` |
| Room for the window of a plugin | `v.surface` in the view, `Window.open_child()`, and `ChildView.place` after each layout |
| Dialogs to open and save | `ui.desktop.open_files`, `ui.desktop.save_file` |
| Clipboard | text through `Window`, files and PNG through `ui.desktop.clipboard_*` |
| A second window | another `Host`. `ui` allows 16 |

The first three are our own, in `daw/ui-fork/native.blood`. Nobody has tried them with a real plugin, or a file dragged by hand.

## Speed

A frame of the whole desk takes 0.1 to 0.3 ms of the UI thread and allocates nothing. Keep it there.

- **Count what a canvas shows.** `Rev {}.state(..).num(..).flag(..).count()` goes into `v.painted`. The kit then copies the canvas from the frame before. Leave something out and the canvas shows old things. Put a value in that always changes and it is painted each time. 0 means that nobody counts.
- **A big canvas has a cheap `rev`.** Keep a number in the state that goes up with each edit, and add the scroll offsets. Do not hash 2,000 clips.
- **One canvas for each thing that changes alone.** A grid is one canvas, the playhead over it another one, `live`. Each knob is one, because it has its own hover.
- **Skip what does not show.** `b.shows(x, y, w, h)` and `b.visible()`. Marks outside the canvas cost nothing on the graphics card, but the loop that makes them does.
- **Work things out once.** `theme.project_color` and `theme.ink_on` do color maths. The desk keeps their results for each project color and makes them again with a new theme. For each clip of each frame they cost as much as all painting.
- **Build a menu only while it is open.** The menu bar takes the titles alone.
- **Watch the hidden allocations** in `draw` and `paint`: `"$x"`, `.clone()`, a list literal typed as `Vec`. A number that changes rarely belongs in the state as text.
- **Meters and the playhead do not send messages.** The engine hands over a small snapshot, `advance` reads it, and live canvases show it.

Measure with `blood run daw/blood-kit/desk --release -- bench`. It counts the time this thread spends on a core, so other programs disturb it less than a clock on the wall would. They still do: compare two versions by running them in turns.

## Traps

Things that cost us time.

1. **A view has one root stack.** Nodes beside the root share the window like a column. A menu laid beside the root gets no room, shows nothing and hears nothing. Call `menu_view` and `Tip.view` last, inside the root stack.
2. **`ui` mixes colors in linear light, gpui does not.** `ink.fade(0.4)` looks too strong on a dark face and too weak on a light one. `ink.veil(0.4, face)` gives what gpui showed. Use `fade` only for marks whose ground you do not know.
3. **Text lies over the marks of its layer.** The order in a layer is boxes, triangles, images, strokes, icons, text. A mark cannot cover a word of the same layer. Clip the text, or put what covers it into a node with a layer of its own, as `Panel` does.
4. **A closure in a block cannot use the `v` of the block around it.** The compiler says `block_expand` or `view_escapes`. Open the box by hand: `let g = v.open_stack(..)`, then `v.end(move g)`. A helper that takes a block and calls `listen` is refused with a misleading `cannot_mutate_immutable_borrow`. That is why a panel is `open`, `body` and `close`.
5. **A stored function captures nothing.** `sent` above is a plain function for this reason. A closure that captures goes straight into a call.
6. **A widget that borrows a list cannot borrow a constant.** A function that returns `CurveView { level: GRID }` is refused with `view_escapes`. Keep the list in the state.
7. **Structs with a private field have a `new`.** `Touch.new()`, `Holds.new()`, `Clock.new()`.
8. **Two handlers for input on one node are refused.** Put a second box over the first, or use one `Control` with `part`.
9. **`Meter.hold` and `Holds.value` are shares of the length**, `Meter.peak` is linear. `meter_share` turns one into the other.
10. **`Theme` moves.** Make it again with `Theme.of(choice)`, or clone it.
11. **`loop` and `region` are keywords.** Arrays need their length written out.
12. **A window that is resized by hand stands still** without the callback in the README of the kit.
13. **Project colors are stored as the user picked them** and shown as blood by `theme.project_color(stored)`. Do not port the lift in `channel_row.rs`: it made candy.

14. **Each event runs the view an extra time**, to find out who wants it. Do no work in `draw` that a message could do once.
15. **A message with a `str` cannot be `@derive(Copy)`.** Send a number and look the text up.
16. **`host.app` replaced from outside shows nothing** until `host.scene.invalidate()`. Messages do that by themselves.
17. **Tooltips and timers wait for `.Tick`.** In a capture send `.Tick { now_ns }` past the 400 ms first.

## Accessibility

Every control in a canvas gets a role and a name through its `label`. Toggles also say whether they are on. Give each control of a panel a label that makes sense alone, "Level of Drums" and not "Level". For things inside one canvas that a person must reach, lay a node over each and call `v.describe_label`.

`ui` does not deliver "increment" and "decrement" of a screen reader. Knobs and faders change with the arrow keys instead.
