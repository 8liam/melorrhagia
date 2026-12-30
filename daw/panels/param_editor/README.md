# Plugin editors

The editor of a plugin: every knob, picture and meter of a built-in processor drawn from its layout, the preset bar and browser, the pages of Prism, Tideline and Weave, and the parameter list of a hosted plugin.

The app shows it in a panel of its window, and several can be open. Its canvas families start at 1, and the app puts them into a space of their own.

## Put an editor into the app

The app keeps a `ParamEditor` for each open plugin. [plugin_panels.blood](../../app/plugin_panels.blood) does it, and "Plugin panels" in [docs/interface.md](../../../docs/interface.md#plugin-panels) says why it can. `EditorWindow` is an app struct around one editor, for pictures, measurements and tests.

1. Make one `Shelf.new(program)` for all editors. It holds the presets and the installed packs. Give it the hosted plugins with `shelf.install(infos)`, where `infos` is `project.hosted.Session.infos`.
2. Make the editor with `ParamEditor.new(key, title)` and call `follow(s)` once. It wants to be `editor_width(processor, params)` wide and `full_height()` high. In less room it scrolls. `framed` says that a panel shows the title already.
3. Call `rig.watch_live(.Some(key))` for the editor in front, and with `.None` when none shows. One processor reports its live values at a time.
4. In each turn, after `Rig.serve`:

```blood
let moved = editor.attend(s, rig.processors(), rig.live(), now)
let changed = editor.work(mut s, mut rig.processors, mut shelf, now)
```

`moved` paints the live pictures again. `changed` builds the view again.

5. Pass on what comes from outside:

| What | Call |
|---|---|
| News of the state | `told(news, mut s)` |
| A sample dropped on a canvas | `dropped(canvas_id, path)` |
| The file a dialog returned | `picked(then, path)` |
| A sample that was cut | `sliced(done, mut s)` |

6. Collect what the editor wants. `take_asks()` returns `Close`, `Open` for a plugin inside a Weave, `Link` for "Link to controller", `PickFile` and `PickSave`. `take_slices()` returns the samples to cut. Send them to a `state.rig.Crew<SliceJob, Sliced>` whose worker is `param_editor.work`.

`show_tab`, `show_source` and `select_weave` open a tab, a source of Prism or a node of a Weave from outside.

## Files

| File | What is in it |
|---|---|
| `types`, `subject`, `follow`, `events` | The state, reading the project, and messages |
| `plan`, `measure`, `page`, `controls` | Where each control of a layout goes, and its gestures |
| `curves`, `visuals`, `readings`, `readouts` | Pictures and meters. `readings` keeps what the plugin reports |
| `rows`, `rows_view`, `files`, `slicer`, `jobs` | The rows for samples, wavetables, patches, pads and slices, and their work on files |
| `bar`, `presets`, `browser`, `compare` | The preset bar, the browser, A and B |
| `prism*`, `tideline`, `weave*` | The plugins with pages of their own |
| `window` | `EditorWindow`, one editor alone in a window |

## Pictures and speed

`gallery` is a program that needs no window, sound or device:

```sh
blood build daw/panels/param_editor/gallery --release -o editor-gallery
./editor-gallery capture FOLDER [WORDS]
./editor-gallery measure [WORDS]
```

`capture` draws each tab of the built-ins whose id has one of the words. `measure` plays a song through the eight heaviest editors and counts the time this thread spends on a repaint. An editor repaints 30 times a second at most while its plugin plays, and not at all once the plugin is silent.
