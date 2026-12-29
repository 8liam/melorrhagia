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

## How the app fits together

The Rust app has about 20 gpui entities that watch each other. Here there is one value and one loop.

| Part | Package | What it is |
| --- | --- | --- |
| `Studio` | `state` | everything the interface reads: project, workspace, library, samples, what the engine said last. Plain data. None of its functions reads a file, a clock or the engine |
| `Rig` | `state.rig` | everything that touches the world: the engine and its device, the instances of the plugins, decoded audio, files, workers |
| a panel | its own | its own state, its own messages, and functions that take the `Studio` |
| the app | `app` | the window, one `Studio`, one field for each panel, and `panels.blood`, the one file that joins them |

One turn of the loop in `app/main.blood`:

1. The window hands over events. Each becomes a message, `on` runs, and panels change the `Studio`. What they want from the world is written down in it as an `Order`.
2. `rig.serve(mut s, lanes, now)` takes the orders, sends the song if an edit made it stale, collects what workers finished, and copies the state of the engine into the `Studio`. It returns how long the window may sleep.
3. The app takes the `News`, such as "another project is open", and hands them to the panels.
4. The window draws if a message came or a live value moved, and sleeps if not.

### 1. Who owns what

The app owns the `Studio` and passes it down: `view` to a panel that draws, `mut` to a panel that handles a message. Nothing is copied, and nobody needs to be told that something changed.

| What | Where |
| --- | --- |
| project, history, file name, unsaved mark | `s.project()`, `s.is_dirty()`, `s.path()`; change with `s.apply(edit)` |
| selection, tools, play mode, snap, open panels, hint | `s.workspace`; change with `s.set_mode`, `s.select_channel`, `s.set_hint` and so on |
| browser folders and search | `s.library` |
| waveforms and lengths of samples | `s.samples`. The audio itself is in the rig |
| playhead, meters, parameters, health, crashed plugins | `s.engine` |
| the open menu, tooltip and focus | the one `bloodkit.Touch` of the window, in the app |
| dialogs | the app, as one `Option<Dialog>`. A panel asks for one with a message or `News` |
| scroll, zoom, a drag that is under way, what is folded | the panel |

A panel keeps nothing that the project knows. Example: the name of a channel.

```blood
fn Rack.name_line(_r: Rack, s: state.Studio, at: u64) -> view str from { s } { s.project().channels[at].name }
```

### 2. A panel is a package

A panel has a struct for its state, a `Msg` enum, and these functions. Leave out what it does not need.

```blood
/// Two buttons and the tempo.
namespace toolbar

pub enum Msg { Touch(bloodkit.Event), Play }

pub struct Toolbar { typed: str = "" }

fn sent(e: bloodkit.Event) -> Msg { .Touch(e) }

/// The boxes. `touch` belongs to the window.
pub fn Toolbar.view(t: Toolbar, mut v: ui.View<Msg>, s: state.Studio, touch: bloodkit.Touch) { .. }

/// One canvas. The app calls it for the families from `FAMILIES` on.
pub fn Toolbar.paint(t: Toolbar, mut b: bloodkit.Brush, spot: ui.CanvasSpot, s: state.Studio, look: Look) { .. }

pub fn Toolbar.on(mut t: Toolbar, msg: Msg, mut s: state.Studio, mut touch: bloodkit.Touch, mut cmds: ui.Cmds<Msg>) { .. }

/// Something happened that is no value to look up.
pub fn Toolbar.told(mut t: Toolbar, news: state.News, s: state.Studio) { .. }
```

`v.scope` and `cmds.scope` turn the messages of the panel into those of the app, so the panel never names the app. The app joins it in one file, with one line in each place:

```blood
// app/panels.blood
pub enum Msg { Toolbar(toolbar.Msg), Levels(levels.Msg) }          // one variant
pub struct Panels { toolbar: toolbar.Toolbar, levels: levels.Levels }  // one field

// in `view`
v.scope("toolbar", { move m => Msg.Toolbar(m) }) { mut v => p.toolbar.view(mut v, s, touch) }
// in `on`
.Toolbar(m) => cmds.scope({ move m => Msg.Toolbar(m) }) { mut c => p.toolbar.on(m, mut s, mut touch, mut c) }
// in `paint`
toolbar.FAMILIES => p.toolbar.paint(mut b, spot, s, look)
```

Canvas families are numbers of the whole window, so each panel gets a hundred of them. `spot.id.family / 100` finds the panel. Take the next free number and add it to this table in the same change:

| From | Panel | From | Panel |
| --- | --- | --- | --- |
| 100 | toolbar | 600 | mixer |
| 200 | levels, until the rack is there | 700 | browser |
| 300 | channel rack | 800 | performance |
| 400 | playlist | 900 | dialogs |
| 500 | piano roll | 1000 and up | the kit |

An editor window counts on its own, because it is a window of its own.

### 3. One way to change the project

`s.apply(edit)` is the only door. It changes the project, writes the inverse into the history, raises counts, lets go of a selection that is gone, asks for samples nobody has decoded, and marks the song stale. The rig compiles the song once at the end of the turn, for any number of edits, and sends it.

```blood
.Touch(e) => {
    let turn = touch.turn(e, l.fader(s, at).range)
    // Every move goes to the engine and is no undo step.
    if turn.changed { s.send(.SetChannelParam { channel: at.to_u32(), param: .Volume, value: turn.value }) }
    // The end of the gesture is one.
    if turn.committed { let _ = try s.apply(.SetChannel { id, field: .Volume(turn.value) }) }
}
```

`s.undo()`, `s.redo()` and `s.undo_toggle()` take the same way back. `s.apply_all(label, edits)` makes one step of several edits. Ids for new things come from `s.allocate`.

A view knows from `s.revs` that it has to paint. Each area of the project has a count that only goes up: `channels`, `notes`, `patterns`, `playlist`, `mixer`, `tempo`, `samples`, and `workspace`, `library`, `audio`, `processors` for the rest. Put the counts of what a canvas shows into its `rev`, next to its own scroll and size:

```blood
let rev = bloodkit.Rev {}.num(s.revs.channels).num(s.revs.workspace).num(at).state(touch.state(spot)).count()
v.painted("level", size, id(LEVEL, at), rev)
```

The kit copies a canvas whose `rev` is that of the frame before. With no message and no live value there is no frame at all. `bloodkit.Seat` tells in a test how many canvases were painted.

### 4. Work in the background

A function of `Studio` that takes time returns a `Ticket` and writes an `Order`. The rig hands the work to a worker. The result comes back at the start of a later turn, on the UI thread, through another function of `Studio`, which checks whether it is still wanted. Whoever asked finds the ticket in the news.

```blood
// The browser drops a file on the playlist.
p.waiting = .Some((s.load_sample(path), track, tick))

// Later, in `told`.
.SampleReady { ticket, id } => if p.waiting is .Some((asked, track, tick)) && asked == ticket { .. }
.Finished { ticket, failure: .Some(why) } => ..
```

There are two lanes. Projects go through one worker in the order they were asked for, both saved and opened. An older save can therefore never overwrite a newer one. Decoding, peaks, stretching, scans and analysis go to a pool on the other cores. The settings and the list of folders are a few kilobytes and are written at once.

Stale answers are the state's business and not the caller's: a file opened after an edit is dropped with `Superseded`, a sample of a project that is gone is thrown away, and a slow preview does not play over a later one.

A panel with work of its own, such as the pitch editor, makes a `state.rig.Crew<Job, Done>`: a queue of jobs and a queue of results. The worker is a loop in the package of the panel, because a `fork` cannot call a function it was handed:

```blood
pub fn work(jobs: std.sync.Channel<Job>, done: std.sync.Channel<Done>) {
    while state.rig.next(jobs) is .Some(job) { let _ = done.send(track(job)) }
}
```

`app/main.blood` starts it with one `fork` next to the others. The panel calls `crew.give(job)` and later `crew.collect()`. In a test nothing runs beside: `lanes.pump()` does the waiting jobs of the rig at once, and `crew.waiting()` hands out those of a crew.

### 5. Values 60 times a second

The engine publishes a small state after each block. `rig.serve` copies the newest into `s.engine.state` and raises one of three counts: `transport` for play, record and launches, `playhead`, and `meters`. No message is sent and `draw` does not run.

`advance` of the app returns true while one of the three moved. Then only the canvases marked `live` are painted again:

```blood
v.painted("playhead", size, id(PLAYHEAD), live: true)
v.painted("meter", size, id(METER, at), live: true)
```

So a grid with 2,000 clips is one canvas with a `rev`, and the playhead over it is another one that is live. When everything is silent the counts stand still, `advance` returns false, and the loop looks at the engine only 20 times a second without drawing.

Text that follows a live value, such as the position in the toolbar, is painted on a live canvas too. A panel that looks different while the song plays, such as the lit Play button, puts `s.revs.transport` into the `rev` of that canvas. The app runs the view again when that count moved, which is a few times in a song and not 60 times a second.

### 6. Keys, menus, dialogs, drags, tooltips and windows

There is one enum of everything a user can ask for by name, `state.Command`. A key, a menu item, a toolbar button, the command palette and the control server all make a `Command`, and `app.run(command)` is the one place that carries it out.

```blood
// app/keys.blood: the table of keys
(.Space, ui.Mods {}, .PlayStop),
(.S, ui.Mods { cmd: true }, .Save),

// app/run.blood
.PlayStop => if s.engine.state.playing { s.send(.Stop) } else { s.play() },
.Save => p.saving = .Some(s.save()),
```

- **Keys.** The app puts the table into `v.key`. The control with the focus hears a key first, so letters go into a text field. A key that means something only inside one panel is that panel's own `v.key`, inside its scope.
- **Menus.** `state.MAIN_MENU` is the menu as data. The native bar, the toolbar menu and the tests read the same list. `ToggleState.of(s.workspace)` says which items have a check mark. The menu of a thing in a panel is a `ui.Menu` with messages of the panel. The app draws the open menu, one for the window, last in the root stack.
- **Dialogs.** The app has `dialog: Option<Dialog>` and draws it over everything. A panel asks through `Command` or `News.OpenLinkDialog`. The answer is a message like any other.
- **Drags between panels.** `touch` belongs to the window, so a drag that starts in the browser is still heard over the playlist. The app keeps `carried: Option<state.Dragged>`, the payload. The panel under the pointer gets it with the `Up`.
- **Tooltips.** Each panel answers `tip(id, s) -> Option<str>` for its canvases. The app draws the one tip.
- **A second window** is another `Host` with its own app struct, for a plugin editor or the settings. All hosts share one `Studio` in the loop, see [Several windows](#several-windows).

### 7. The control server

The server reads its socket on a thread of its own and puts each request with a place for the answer into a queue. The loop takes them at the start of a turn, before it draws, and runs them with the functions a click calls:

```blood
for request in server.waiting() {
    let answer = match request.command {
        .SetTempo { bpm } => done(try s.apply(.SetTempo { tempo: bpm })),
        .Undo => named(s.undo()),
        .Play => run(mut app, .PlayStop),
        ..
    }
    server.reply(request, answer)
}
if served { host.scene.invalidate() }
```

A command from outside is an undo step, raises the same counts and reaches the engine in the same turn. Nothing has a second path, so a feature that works by hand works over MCP once it has its line here.

### 8. A trap in the audio callback

A trap ends a Blood program, and there is no unwinding to catch it with. In a dynamic library it does not: the call into the library returns with a status, and the process goes on. So the app ships as a dynamic library with a small program that opens it ([daw/audio-io](../daw/audio-io/README.md)).

1. The callback of the device calls the engine through such a door. When it gives a bad status, the device gets silence from then on.
2. `rig.serve` finds that the stream says `RendererFailed` and puts `News.Device` into the news.
3. The app calls `rig.recover`. It drops the engine and keeps the project, the `Studio` and the decoded audio, which the callback never owned. It opens another stream and sends the song again, unless three were opened within the last 30 seconds.
4. The playhead goes back to where it was. After a trap playback stays paused, because the same bar would likely trap again. After a device that was unplugged it plays on.
5. The hint bar says what happened. When engines keep dying the app runs silently and offers "Restart audio".

```blood
.Device(event) => s.set_hint(match rig.recover(mut s, event, now) {
    .Restarted => RESTARTED,
    .NoDevice => NO_DEVICE,
    .GaveUp => GAVE_UP,
})
```

A trap on the UI thread ends the app. The autosave and the crash report are for that.

### Several windows

`Host` owns its app struct, and a `Studio` cannot be in two of them. The loop holds the `Studio` of the main window and lends it: before it turns a second window it swaps the `Studio` into that window's struct with `std.mem.swap`, and back afterwards. That moves a few kilobytes and copies nothing the `Studio` points at. A second window therefore draws the same project, and an edit there raises the counts the main window looks at.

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
