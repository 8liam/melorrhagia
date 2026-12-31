# The interface

How the window of Melorrhagia is built, and how to write a panel, an editor or a dialog for it. Read [writing-blood.md](writing-blood.md) first: it has the rules for packages, tests and the language. [blood.md](blood.md) says what the marks mean.

You need three packages. `ui` is our copy of Blood's interface package ([daw/ui-fork](../daw/ui-fork/PATCHES.md)). It lays out the view, routes input and shows text and layers. `bloodkit` ([daw/blood-kit](../daw/blood-kit/README.md)) has marks, themes, glyphs and all widgets. `bloodkit.glyphs` names the glyphs. The best thing to copy from is [daw/blood-kit/desk](../daw/blood-kit/desk/desk.blood), a small studio with a playlist, a rack, a mixer, menus and tests.

## The idea

A panel is four things:

| Part | What it is | Where |
| --- | --- | --- |
| State | a struct. The only owner of what the panel shows | `rack.blood` |
| Messages | a small enum. The only way state changes | `rack.blood` |
| View | says which boxes there are and what they listen to. Changes nothing | `draw` |
| Painter | fills the canvases the view left | `paint` |

`ui` calls `draw` after a message, never on its own. So a panel at rest costs nothing.

## How the app fits together

There is one value that everything reads and one loop that turns.

| Part | Package | What it is |
| --- | --- | --- |
| `Studio` | `state` | everything the interface reads: project, workspace, library, samples, what the engine said last. Plain data. None of its functions reads a file, a clock or the engine |
| `Rig` | `state.rig` | everything that touches the world: the engine and its device, the instances of the plugins, decoded audio, files, workers |
| a panel | `daw/panels/<name>` | its own state, its own messages, and functions that take the `Studio` |
| the app | `daw/app` | the window, one `Studio`, one field for each panel, and `panels.blood`, the one file that joins them |

One turn, in [loop.blood](../daw/app/loop.blood):

1. The window hands over events. Each becomes a message, `on` runs, and panels change the `Studio`. What they want from the world is written down in it as an `Order`, what they want from the app as a `Command`.
2. `a.settle()` carries out the commands, hands the `News`, such as "another project is open", to the panels, and compares `s.revs.shown()` with that of the last view.
3. `rig.serve(mut s, lanes, now)` takes the orders, sends the song if an edit made it stale, collects what workers finished, and copies the state of the engine into the `Studio`. It returns how long the window may sleep. Then `a.settle()` runs again, because all this makes news.
4. The app fulfils its `Wish`es: a file dialog, a new engine after a crash. They need the system or the rig, which `on` does not have.
5. The view is built again if anything it shows has changed. The window draws if a message came or a live value moved, and sleeps if not.

[daw/app/README.md](../daw/app/README.md) says how to build and run it.

### 1. Who owns what

The app owns the `Studio` and passes it down: `view` to a panel that draws, `mut` to a panel that handles a message. Nothing is copied, and nobody needs to be told that something changed.

| What | Where |
| --- | --- |
| project, history, file name, unsaved mark | `s.project()`, `s.is_dirty()`, `s.path()`; change with `s.change(edit)` |
| selection, tools, play mode, snap, open panels, hint | `s.workspace`; change with `s.set_mode`, `s.select_channel`, `s.set_hint` and so on |
| browser folders and search | `s.library` |
| settings of the app and recent projects | `s.settings`. Change with `s.change_setting(change)`, which also writes the file |
| waveforms and lengths of samples | `s.samples`. The audio itself is in the rig |
| playhead, meters, parameters, health, crashed plugins | `s.engine` |
| the open menu, tooltip and focus | the one `bloodkit.Touch` of the window, in the app |
| dialogs | the package `dialogs`. A panel asks for one with `s.ask(command)` or `News` |
| what is dragged between panels | `s.carried`, see [Drags between panels](#6-keys-menus-dialogs-drags-tooltips-and-windows) |
| scroll, zoom, a drag that is under way, what is folded | the panel |

A panel keeps nothing that the project knows. Example: the name of a channel.

```blood
fn Rack.name_line(_r: Rack, s: state.Studio, at: u64) -> view str from { s } { s.project().channels[at].name }
```

### 2. A panel is a package

A panel lives in `daw/panels/<name>`. It has a struct for its state, a `Msg` enum, and these functions. Leave out what it does not need.

```blood
/// The transport, the tempo and the position.
namespace toolbar

@derive(Copy)
pub enum Msg { Touch(bloodkit.Event) }

pub struct Toolbar { .. }
pub fn Toolbar.new() -> Toolbar { Toolbar {} }

fn sent(e: bloodkit.Event) -> Msg { .Touch(e) }

/// The boxes. `touch` belongs to the window.
pub fn Toolbar.view(t: Toolbar, mut v: ui.View<Msg>, s: state.Studio, touch: bloodkit.Touch, theme: bloodkit.Theme) { .. }

/// One canvas. The app calls it for the families of this panel.
pub fn Toolbar.paint(
    t: Toolbar, mut b: bloodkit.Brush, spot: ui.CanvasSpot, s: state.Studio, touch: bloodkit.Touch, theme: bloodkit.Theme,
) { .. }

/// The words of the tooltip of a canvas. An empty name shows none.
pub fn Toolbar.tip(t: Toolbar, at: ui.CanvasId, s: state.Studio) -> bloodkit.Tip { .. }

pub fn Toolbar.on(
    mut t: Toolbar, msg: Msg, mut s: state.Studio, mut touch: bloodkit.Touch, mut cmds: ui.Cmds<Msg>,
) { .. }

/// Something happened that is no value to look up.
pub fn Toolbar.told(mut t: Toolbar, news: state.News) { .. }

/// Takes over a value of the engine that the view is built from. True when the view has to be built again.
pub fn Toolbar.follow(mut t: Toolbar, s: state.Studio) -> bool { .. }

/// Moves on what falls by itself, such as the marks of a meter. True while something does.
pub fn Toolbar.advance(mut t: Toolbar, s: state.Studio, now_ns: u64) -> bool { .. }
```

`v.scope` turns the messages of the panel into those of the app and `pass_on` does so with its commands, so the panel never names the app. The app joins it in one file, with one line in each place:

```blood
// app/panels.blood
pub enum Msg { .., Toolbar(toolbar.Msg) }                          // one variant
struct Panels { .., toolbar: toolbar.Toolbar = toolbar.Toolbar.new() }  // one field

// in `view`
v.scope("toolbar", { move m => Msg.Toolbar(m) }) { mut v => p.toolbar.view(mut v, s, touch, theme) }
// in `paint` and `tip`
1 => p.toolbar.paint(mut b, spot, s, touch, theme)
1 => p.toolbar.tip(at, s)

// `on` in app/app.blood
.Toolbar(m) => {
    let own = ui.Cmds.new<toolbar.Msg>()
    a.panels.toolbar.on(m, mut a.studio, mut a.touch, mut own)
    pass_on(move own, mut cmds) { move m => .Toolbar(m) }
}
```

`told`, `follow` and `advance` get a line too, if the panel has them. So do `placed(spot)`, which tells a panel after the layout how large a canvas of its own became, and `dropped(what, mut s)`, which hands it something that was dragged there. The last place is the manifest of the app: `Dep { name: "toolbar", caps: [.Env, .Fs], allow_ffi: true }`. Without `allow_ffi: true` the tests of the panel itself are refused with "package does not declare capability `.Ffi`", because they open a window.

[daw/panels/toolbar](../daw/panels/toolbar/toolbar.blood) is the smallest complete panel. [daw/panels/channel_rack](../daw/panels/channel_rack/rack.blood) is one with rows, menus, fields and a dialog.

A panel that floats has three more functions. `header(mut v, s, touch, theme, width)` lays its part of the title bar. `keys(mut v)` declares its keys, and the app calls it before its own table while the panel is the active one, because the first binding of a key wins. `menu_view` and `menu_paint` show its open menu. The app adds a `Frame` to the stack in [floating.blood](../daw/app/floating.blood), which draws the frame, keeps the order and writes a finished drag to the project with `s.place_panel`. That is no undo step and does not mark the project as changed. [snap.blood](../daw/app/snap.blood) works out where a dragged panel goes, from plain rectangles, and [dragging.blood](../daw/app/dragging.blood) hands it the pointer and shows the guides. `Panels.fit` tells the panel its size and the path of its fields.

[daw/panels/parts](../daw/panels/parts/choices.blood) has what the menus of several panels share: automation, controllers, the lists of instruments and effects, and the badge of a crashed plugin. [text_area.blood](../daw/panels/parts/text_area.blood) is the field for text of many lines, in the Notes panel and in the settings. They are entries as data, because Blood 0.0.26 refuses a generic function that fills the menu of its caller from a block.

Canvas families are numbers of the whole window, so each panel gets a hundred of them. `spot.id.family / 100` finds the panel. In `config.blood` of the panel each is written out, `const FADER: u32 = 203`, because a `match` pattern takes only a constant that is one literal. Take the next free hundred and add it to this table in the same change:

| From | Panel | From | Panel |
| --- | --- | --- | --- |
| 10 | pitch editor | 20 | audio editor |
| 30 | automation editor | | |
| 100 | toolbar | 600 | mixer |
| 200 | history | 700 | browser |
| 250 | notes | | |
| 300 | channel rack | 800 | performance |
| 400 | playlist | 900 | dialogs |
| 500 | piano roll | 1000 and up | the kit |

The editors of a clip share the hundred from 0, ten families each. History and Notes share the hundred from 200, fifty each. The browser takes 701 for its menu. In the hundred of the dialogs, 900 to 908 are the controls of the forms (907 a list, 908 its rows; the right column of the plugin picker counts from `PICKER_COLUMN`), 910 to 912 belong to "Convert to MIDI", 920 to 923 to the pictures of a controller, 930 to 933 to notices and the request for a star, 950 to the edge of the browser, 951 to the glass over the window. Of the kit, 1004 is `ICONS` and 1005 `DIALOGS`.

The editor of a plugin counts on its own, from 1, and several can be open. So each has a space: `ui.CanvasId.space` is 0 for the panels and the number of the editor for its canvases. The editor knows nothing of it. The app reads `v.canvas_count()`, lets the editor lay its view, and marks what came since with `v.space_canvases(first, number)`. Events of a space go to that editor as `Msg.Plugin(number, ..)`. The one `Touch` of the window keeps the full ids, `touch.inside(number)` is what a view or a painter of that space gets to see, and `touch.swap_space(number)` stands before and after its `on`. Numbers of editors only go up, or a new one would show what an old one painted.

[plugin_panels.blood](../daw/app/plugin_panels.blood) does this, and [daw/panels/param_editor/README.md](../daw/panels/param_editor/README.md) says what the app calls in each turn.

A message that holds typed text is not `Copy`, and `cmds.scope` refuses it. `pass_on` in [desk.blood](../daw/app/desk.blood) hands the commands of such a panel on instead. [daw/editors/README.md](../daw/editors/README.md) tells what an editor has beside the functions above.

### 3. One way to change the project

`s.apply(edit)` is the only door, and `s.change(edit)` is the same for a panel that has nobody to tell about a refusal: it logs it and returns false. It changes the project, writes the inverse into the history, raises counts, lets go of a selection that is gone, asks for samples nobody has decoded, and marks the song stale. The rig compiles the song once at the end of the turn, for any number of edits, and sends it.

```blood
.Touch(e) => {
    let turn = touch.turn(e, fader(s, at).range)
    let level = volume(turn.value)
    // Every move goes to the engine and is no undo step.
    if turn.changed {
        s.send(.SetChannelParam { channel: at.to_u32(), param: .Volume, value: level })
        s.touch_automation(.Channel { channel, param: .Volume }, level.to_f64())
    }
    // The end of the gesture is one.
    if turn.committed { let _ = s.change(.SetChannel { id: channel, field: .Volume(level) }) }
}
```

`touch_automation` records the move while automation is being recorded, and remembers it as the value tweaked last.

`s.undo()`, `s.redo()` and `s.undo_toggle()` take the same way back. `s.apply_all(label, edits)` makes one step of several edits. Ids for new things come from `s.allocate({ mut model => .. })`, and a mode of the workspace changes with `s.set_mode({ mut w => .. })`.

A view knows from `s.revs` that it has to paint. Each area of the project has a count that only goes up: `channels`, `notes`, `patterns`, `playlist`, `mixer`, `tempo`, `samples`, and `workspace`, `hint`, `settings`, `library`, `audio`, `processors` for the rest. `Revs.shown()` is the sum of all but the live ones, and the app builds the view again when it moved. Put the counts of what a canvas shows into its `rev`, next to its own scroll and size:

```blood
let rev = bloodkit.Rev {}.state(touch.state(id(LEVEL, at))).int(s.revs.channels).int(s.revs.workspace).count()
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

There are two lanes. Projects go through one worker in the order they were asked for, both saved and opened. An older save can therefore never overwrite a newer one. Decoding, peaks, stretching, scans and analysis go to a pool on the other cores. The settings and the list of folders are a few kilobytes and are written at once. The rig makes the one change in the file that is there, so two running copies of the app keep each other's settings.

Stale answers are the state's business and not the caller's: a file opened after an edit is dropped with `Superseded`, a sample of a project that is gone is thrown away, and a slow preview does not play over a later one.

A panel with work of its own, such as the pitch editor, makes a `state.rig.Crew<Job, Done>`: a queue of jobs and a queue of results. The worker is a loop in the package of the panel, because a `fork` cannot call a function it was handed:

```blood
pub fn work(jobs: std.sync.Channel<Job>, done: std.sync.Channel<Done>) {
    while state.rig.next(jobs) is .Some(job) { let _ = done.send(track(job)) }
}
```

`app/main.blood` starts it with one `fork` next to the others. A worker cannot reach `std.sys.Env` or `std.sys.Stdio`, so what comes from there travels in the job. The panel calls `crew.give(job)` and later `crew.collect()`. In a test nothing runs beside: `lanes.pump()` does the waiting jobs of the rig at once, and `crew.waiting()` hands out those of a crew.

### 5. Values 60 times a second

The engine publishes a small state after each block. `rig.serve` copies the newest into `s.engine.state` and raises one of three counts: `transport` for play, record and launches, `playhead`, and `meters`. No message is sent and `draw` does not run.

`advance` of the app returns true while one of the three moved. Then only the canvases marked `live` are painted again:

```blood
v.painted("playhead", size, id(PLAYHEAD), 0, true)
v.painted("digits", size, id(TIME_TEXT), 0, true)
```

`live` is the fifth argument. Naming it, `live: true`, is refused. `bloodkit.Meter.view` does it by itself.

So a grid with 2,000 clips is one canvas with a `rev`, and the playhead over it is another one that is live. When everything is silent the counts stand still, `advance` returns false, and the loop looks at the engine only 20 times a second without drawing.

Text that follows a live value, such as the position in the toolbar, is painted on a live canvas too. A panel that looks different while the song plays, such as the lit Play button, puts `s.revs.transport` into the `rev` of that canvas. The app runs the view again when that count moved, which is a few times in a song and not 60 times a second. The tempo is in between: it follows an automation in some songs. `Toolbar.follow` keeps the last one and returns true only when it is another.

### 6. Keys, menus, dialogs, drags, tooltips and windows

There is one enum of everything a user can ask for by name, `state.Command`. A key, a menu item, a toolbar button, the command palette and the control server all make a `Command`, and `App.run` in [run.blood](../daw/app/run.blood) is the one place that carries it out. A panel asks with `s.ask(command)`. The command runs in the same turn, after `on`.

```blood
// app/keys.blood: the table of keys
Binding { key: .Space, mods: NONE, command: .PlayStop },
Binding { key: .Char { ch: 's' }, mods: CMD, command: .Save },

// a button of the toolbar
if touch.press(e) { s.ask(.PlayStop) }

// app/run.blood
.PlayStop => a.toggle_play(.Stop)
.Save => a.save(.None)
```

A command without code behind it says "Not available yet" in the hint bar. The change that writes it takes it out of that last arm.

- **Keys.** The app puts the table `KEYS` into `v.key`. What a panel hears by itself is listed in `PANEL_KEYS` of [panel_keys.blood](../daw/app/panel_keys.blood), so that the list of shortcuts has it. A key that has to be heard when it goes up, as for the typing keyboard, comes through `let_go` of the [painter](#a-panel-from-start-to-end). The control with the focus hears a key first, so letters go into a text field. A key that means something only inside one panel is that panel's own `v.key`, inside its scope. The first one to ask for a key gets it, so the app asks last. Otherwise Enter would open the playlist instead of loading the sound the browser has selected.
- **Menus.** `state.MAIN_MENU` is the menu as data, for the native bar, the toolbar menu and the tests. `s.workspace.is_on(toggle)` says which items have a check mark. The menu of a thing in a panel is a `ui.Menu` with messages of the panel. The app keeps one open menu in `touch.menu` and finds its panel by the hundred of its canvas. `App.menu_view` draws it and gives the pick to its panel. `editors.Editor.menu` is an example with submenus.
- **Dialogs.** They all live in [daw/panels/dialogs](../daw/panels/dialogs/dialogs.blood), one open at a time, drawn over the panels, and nothing below hears input. [rename.blood](../daw/panels/dialogs/rename.blood) is a short one, [settings_view.blood](../daw/panels/dialogs/settings_view.blood) has every control of a form. The kit has the parts: `Dialog`, `FormButton`, `Check`, `Selector`, `LineTab`, `field_spec` and `icon_view`. What a dialog wants of the app it leaves in `asks`, and `App` carries it out after the message. The first control gets the keyboard with `Dialogs.take_first`. A panel asks for a dialog through `Command` or `News.OpenLinkDialog`. For an editor that another panel draws there are `News.OpenProcessor`, `News.OpenController` and `News.Resample`, sent with `s.tell(news)`. The answer is a message like any other.
- **Files to open and save.** `on` has no access to the system. It leaves a `Wish`, and `App.fulfil` opens the dialog after the turn and goes on with the path. A test answers with `ui.desktop.MemoryDesktopCtrl.push_open_reply`.
- **Drags between panels.** `touch` belongs to the window, so a drag that starts in the browser is still heard over the playlist. The panel it starts in calls `s.carry(..)` with each move and `s.drop_carried()` at the end. The app draws the name at the pointer, looks for the panel on top under it, and calls `dropped(what, mut s)` of that panel. Files from another program take the same way. The playlist takes it in `drop(payload, at, mut s)` with the place of the pointer, and it answers `carries()` while a pattern leaves its picker.
- **Tooltips.** Each panel answers `tip(id, s)` for its canvases. The app draws the one tip.
- **Editors of plugins** are panels too, see [Plugin panels](#plugin-panels).

### 7. The control server

`app.control_server` reads its socket on a thread of its own and puts each request into a queue. The loop takes them after `rig.serve` and before it draws, with `app.serve_clients`, and answers through a second queue. A request that reads files or renders goes to a worker of the server in between, so the window does not wait for it.

A command from outside is an undo step, raises the same counts and reaches the engine in the same turn. Nothing has to ask for a frame: the counts do. Nothing has a second path either, so an edit over MCP and one with the mouse cannot differ.

| File | What is in it |
| --- | --- |
| `listen.blood`, `client.blood`, `door.blood` | the socket, its place and rights, the lines and their limits |
| `desk.blood`, `handle.blood` | a turn of requests, and which part answers each kind |
| `live.blood`, `view.blood` | the commands and answers about the window: panels, focus, transport, recording |
| `work.blood`, `reading.blood` | renders, analysis and files, away from the window |

A new command of the protocol that changes the project needs nothing here. One about the window gets an arm in `live.blood`, a line in `daw/parity/live/script.jsonl` and a test.

`control.apply.plan(mut model, command, files)` turns every command that edits the project into one labelled `core.Edit` and the answer to send. Give the edit to `s.apply`. `apply_batch` and `apply_recorded` change a project directly, for programs without a window.

`files` is a `control.apply.Files`: the packs folder, and what is known of the files that commands name. Fill it off the main thread before the command runs, because a command that finds nothing there reads the file itself: `probe_audio_clips` for the length of audio clips, `pending_resynthesis` for the sounds that a Filament still has to analyze, which can take seconds.

### 8. A trap in the audio callback

A trap ends a Blood program, and there is no unwinding to catch it with. In a dynamic library it does not: the call into the library returns with a status, and the process goes on. So the app ships as a dynamic library with a small program that opens it, [daw/app/launcher](../daw/app/launcher/main.blood). [daw/audio-io](../daw/audio-io/README.md) has the measurements. A library sees no arguments of the process, so the launcher hands them over.

1. The callback of the device calls the engine through such a door. When it gives a bad status, the device gets silence from then on.
2. `rig.serve` finds that the stream says `RendererFailed` and puts `News.Device` into the news.
3. The app calls `rig.recover`, as a wish. It drops the engine and keeps the project, the `Studio` and the decoded audio, which the callback never owned. It opens another stream and sends the song again, unless three were opened within the last 30 seconds.
4. The playhead goes back to where it was. After a trap playback stays paused, because the same bar would likely trap again. After a device that was unplugged it plays on.
5. The hint bar says what happened. When engines keep dying the app runs silently, and the command `RestartAudio` tries again.

```blood
// app/loop.blood, for the wish that `News.Device` left
.Recover(event) => {
    let outcome = rig.recover(mut a.studio, event, std.perf.now_ns())
    a.studio.set_hint(match outcome {
        .Restarted => if event == .RendererFailed { AUDIO_CRASHED } else { restarted(a.studio) }
        .NoDevice => NO_AUDIO
        .GaveUp => AUDIO_GAVE_UP
    })
}
```

A trap on the UI thread ends the app: the launcher sees that the library did not return by itself, says so and exits with 134. The app backs up a changed project every five minutes, or as often as the settings say. After a session that did not end well the next start offers the latest backup, see [autosave.blood](../daw/app/autosave.blood).

### Plugin panels

The editor of a built-in processor is a panel of the main window. `core.PanelKind` is part of the project file, so an editor has no kind: the stack in [floating.blood](../daw/app/floating.blood) holds a `Pane`, which is a kind or the `core.ProcessorKey` of a plugin. Where editors lie is in `PluginPanels` in the `App`, not in the project and not in its history. It is kept for a closed editor until another project opens. An editor has the keyboard when it is the top pane and `workspace.focus` is empty.

**A layout holds no functions.** `App` is `std.Storable`, because the callback of the system finds it in a global while a hand sizes the window, and a function cannot lie there. The layout of a plugin used to hold the functions that draw its curves, so editors stood in windows beside the `App`. Now a resolved layout has plain data only, a `layout.Sight` and a number for each picture. `plugin.builtins.editor_displays(id, params)` gives the functions back when a picture is painted. So a `ParamEditor` lies in the `App` like any other panel, and nothing outside keeps a second copy.

Only the front editor that shows and is not minimized gets live values. The others stand still, and with a silent plugin nothing is drawn.

A second window is still possible: another `Host` with its own app struct. A `Studio` cannot be in two of them, so swap it in with `std.mem.swap` for the turn of that window and back afterwards. The step `window` of `--script` does that for the picture of an editor.

### Windows of hosted plugins

The window of a hosted plugin belongs to the plugin. `project.processors.Plugins.open_editor` opens it on the main thread, and `turn` waits for a shorter time while one is open, because the plugin lives on the turns of this loop.

`ProcessorHost.attend_editors(letters, mut out)` tells those windows in each turn whether the app is in front, whether its window shows, and which letters play notes now. `out` gets the keys that they took. On macOS a window floats while the app is in front, goes right above the main window when it is not, and leaves the screen while the main window is hidden or minimized. A window in a helper process does the same, and its keys come back over the pipe. `hear_plugin_windows` in [plugins.blood](../daw/app/plugins.blood) plays them. [daw/hosting/README.md](../daw/hosting/README.md#windows) has the rules for the keys.

Three things follow from hosted plugins for work beside the main thread. A worker may not reach a plugin host, so the rig makes the processors of an export or a consolidated clip on the main thread, `state.rig.work_renders` renders with them, and the main thread closes them. The environment belongs to the main thread as well, so a scan first collects its folders there with `hosting.ScanPlaces.find()` and then runs on a thread. A plugin that the engine lets go of is freed by `Plugins.collect()`, once in each turn.

## Round and wet

Only the playlist, the levels and some marks have blood drawn on them. Dialogs, menus, lists, tabs and buttons are flat boxes with round corners. Draw those with boxes of `ui` or with `Brush.plate` and `Brush.edged`, and signs and icons with `Brush.sign` and `icon_view`. Lit rows are `theme.hover`.

## Write one panel

1. List what the panel shows, every gesture, every key and every menu.
2. Write the state. Values that come from the project stay in the project. The panel keeps only what is its own: scroll, selection, what is open.
3. Make a function for each family of widgets that builds the widget from the state. The view, the painter and the messages all call it, so they cannot disagree.
4. Write `draw`, then `paint`, then `on`.
5. Write the tests as posted events, see [Tests](#tests).
6. Add a scene to [scenes.txt](../daw/app/scenes.txt), take its picture in all four themes and look at it.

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

Two more functions of `Painter` have a default. `let_go(event)` hears that a key came up, that a modifier changed or that the window lost the keyboard. `drawn(cost, now_ns)` hears after each frame what it cost.

`paper` must change with everything that no `rev` tells of: the theme and the accent.

This is a window of its own. A panel of the app has the functions from [A panel is a package](#2-a-panel-is-a-package) in place of the two `impl`s, and the window calls them. One `Touch` belongs to the whole window. Families are numbers of the window. Those from 1000 on belong to the kit: `PANELS`, `MENUS`, `MENU_BAR`, `TIPS`.

## Idioms

| You want | Write |
| --- | --- |
| something to remember | a field of the app's state |
| boxes | `draw` with `v.row`, `v.col`, `v.stack` |
| gaps and padding | `ui.Box { gap: 8.0, pad: ui.Insets.xy(12.0, 0.0) }` |
| a width | `w: .Fill`, `w: .Fixed { pt: 80.0 }` |
| a box at a place | a `stack` whose child is a box with `pad: ui.Insets { left: x, top: y }` |
| a name for a box | the key: `v.stack("mute", ..)`, `v.stack_at("step", i, ..)` |
| to paint by hand | `v.painted(key, size, id, rev)` or `v.painted_sized`, and `paint` |
| marks | `b.pool`, `b.smear`, `b.fill`, `b.stroke`, `b.follow` |
| words on a canvas | `b.words(text, x, y, w, h, type, ink)` |
| a color of the theme | `theme.panel`, an `Ink` |
| a paler color | `ink.veil(0.4, face)`, see [Traps](#traps) |
| a click | `Sense.Press` in `bloodkit.listen`, `touch.press(e)` in `on` |
| a drag | `Sense.Drag` or `Sense.Surface` and the acts `Down`, `Drag`, `Up`, `Cancel` |
| the wheel | `Sense.Surface` and `Act.Scroll`. Positive goes right and down |
| hover, held and focus | `touch.state(id)`: `hover`, `held`, `focus`, `shown` |
| another cursor | `cursor` in the `Control`, and `look()` returns `touch.cursor` |
| keyboard focus | `tab: true` in the `Control`. `touch.keyed()` tells whether a control has the keys |
| a key | `v.key(key, mods, msg)`. The focused control hears a key first |
| to draw again | nothing. A message always draws |
| a timer | `cmds.after(time, msg)` |
| something that moves | `advance` returns true while something moves, and the canvas is `live` |
| to tell another part | a message, or a return value of the function that handled the event |
| a tooltip | `touch.tip_owner()` and `bloodkit.Tip` |
| a menu | `ui.Menu` with `bloodkit.menu_view`, `menu: true` in the `Control`. A glyph before a label is `m.picture(bloodkit.picture_of(glyph))` |
| a list to choose from | an `Lcd` with `menu: true`, and `touch.drop_down(e)` |
| a text field | `v.field` with `theme.field(..)`, and three points of room around it for the glow of the focus |
| a panel that floats | `bloodkit.Panel`. `touch.panel_pull(e)` tells what a drag pulls and how far, for a magnet |
| a long list | one canvas that paints the rows that show, see [Speed](#speed) |
| to scroll | `v.scroll` for boxes, an offset in the state for a canvas |
| to skip painting | the `rev` of a canvas |

## Gestures

`Touch` has the rules for every control, so no panel writes them again.

- A drag up turns a value up. Command makes it finer. It stops at the default, except with Shift. Option and a click go back to the default.
- The wheel turns by one step for each notch. With `page: true` in the `Range` the wheel belongs to the page, unless the control has the focus or a modifier is held.
- Arrow keys step, with Shift finely. Page Up and Page Down go further. Home resets.
- `Turn.changed` comes with each move, `Turn.committed` once at the end. Send the value to the engine with the first and write the undo step with the second.

`Control.every_button` lets the right and the middle button press too. `Event.button` says which one went down, and `touch.held_button()` which one a drag is held with. With `menu: true` the right one still opens the menu.

`touch.drop_down(e)` opens a menu on any event it is given, so write `if touch.press(e) { touch.drop_down(e) }`. Menus hang from menus up to four deep, and one that is taller than the window scrolls. The last argument of `menu_view` sets a smaller limit, as the mixer does for its lists of tracks.

A list that keeps its own scroll offset uses `v.open_list` with a `ui.ListAt`, and lays only the rows that show. See `list_view` in the rack.

To scroll sideways, or both ways, use a row as `open_page` does in [the mixer](../daw/panels/mixer/view.blood). A negative `pad` does not work: the layout takes it as zero, without a word.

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

A panel of the app has no `impl ui.App`, so its test puts a small window around it, with a `Studio` and nothing else:

```blood
struct Stand { panel: Toolbar, s: state.Studio, touch: bloodkit.Touch }

impl ui.App<Msg> for Stand {
    fn draw(a: Stand, mut v: ui.View<Msg>) { a.panel.view(mut v, a.s, a.touch) }
    fn on(mut a: Stand, msg: Msg, mut cmds: ui.Cmds<Msg>) { a.panel.on(msg, mut a.s, mut a.touch, mut cmds) }
}
```

[stand_tests.blood](../daw/panels/channel_rack/stand_tests.blood) is the one to copy. The tests beside it drag knobs and steps and ask the project and the history what happened. What the engine says is made up with `s.follow(heard, 0)`, and what a panel asked of the app is in `s.take_asked()`. Tests of several panels together, with commands and file dialogs, are in [app_tests.blood](../daw/app/app_tests.blood).

Do not test colors with numbers from a picture. Compare inks from the theme, or the marks in `s.stage.brush.out`.

## Pictures

`bloodkit.capture<Msg, Mixer>(Mixer {}, 400.0, 300.0, "out/mixer.png")` draws one frame without a window, at two pixels for each point. It needs a graphics card, so it is a mode of a program and not a test. To show a tooltip or a hover, open a `Host` with `.Headless`, send it input and call `capture` on it. `pictures` in [main.blood](../daw/blood-kit/desk/main.blood) does that.

For a panel of the app, `melorrhagia --capture FOLDER PROJECT.osp` opens a project, plays it without sound for three seconds and saves the window in all four themes. No window appears.

`FOLDER` has to exist. `melorrhagia --scenes FOLDER daw/app/scenes.txt WORDS SONG.osp` saves any state of the window: [scenes.txt](../daw/app/scenes.txt) lists clicks, keys and dialogs for each picture. Add a scene for whatever your panel can show.

Look at the picture in all four themes. Then run `python3 scripts/blood/check-hue.py` on each.

## Windows, files and the system

| Need | Use |
| --- | --- |
| Menu bar of macOS | `Window.set_menu_bar(menu)`, choices arrive as `ui.NativeNote` |
| Files dropped on the window | `Window.accept_files(true)`, then `ui.NativeNote` and `Window.dropped_files()` |
| Room for the window of a plugin | `v.surface` in the view, `Window.open_child()`, and `ChildView.place` after each layout |
| Dialogs to open and save | `ui.desktop.open_files`, `ui.desktop.save_file`. The app provides `system.Desktop`, which goes through the portal on Linux |
| Light or dark, files to open, the dot in the close button | `system.Desk` in `daw/host-system` |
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
2. **`ui` mixes colors in linear light.** `ink.fade(0.4)` looks too strong on a dark face and too weak on a light one. `ink.veil(0.4, face)` looks like 40 % on both. Use `fade` only for marks whose ground you do not know.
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
13. **Project colors are stored as the user picked them** and shown as blood by `theme.project_color(stored)`. A channel button lifts it to a light tint with `Ink.lifted`.
14. **Each event runs the view an extra time**, to find out who wants it. Do no work in `draw` that a message could do once.
15. **A message with a `str` cannot be `@derive(Copy)`.** Send a number and look the text up.
16. **`host.app` replaced from outside shows nothing** until `host.scene.invalidate()`. Messages do that by themselves.
17. **Tooltips and timers wait for `.Tick`.** In a capture send `.Tick { now_ns }` past the 400 ms first.
18. **A function that calls itself inside a block for a generic** makes the compiler run forever or say `bad_callback`. A menu in a menu in a menu is such a case. Write the levels out.
19. **`v.key` below a dialog that blocks input is not heard.** The keys of a dialog belong inside its own stack.
20. **Padding cannot be negative.** `pad: ui.Insets { left: -8.0, .. }` lays the content at 0.
21. **Tab stops only at what hears keys.** A canvas with `listen` and `tab: false`, or a box that only hears the pointer, is passed over. Upstream `ui` stops at both, and our copy does not.
22. **A block over the window hides the hover below it only for `ui`.** A canvas that was lit when the menu opened stays lit. Ask for `touch.menu is .None` before you light a row up.
23. **A box in a row is as wide as it can be** unless you say `w: .Hug`. Small columns side by side spread over the whole row.

## Accessibility

Every control in a canvas gets a role and a name through its `label`. Toggles also say whether they are on. Give each control of a panel a label that makes sense alone, "Level of Drums" and not "Level". For things inside one canvas that a person must reach, lay a node over each and call `v.describe_label`.

`ui` does not deliver "increment" and "decrement" of a screen reader. Knobs and faders change with the arrow keys instead.
