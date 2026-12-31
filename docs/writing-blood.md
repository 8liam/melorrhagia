# Writing Blood

Melorrhagia is written in [Blood](https://github.com/anomalyco/blood). This page has the rules of this repository and the traps we met. [architecture.md](architecture.md) says how the parts fit together, [interface.md](interface.md) how to write a panel, [performance.md](performance.md) how to write a fast loop and [parity.md](parity.md) how the frozen answers work.

## Set up

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH=$HOME/.blood/bin:$PATH    # Blood 0.0.26, pinned in workspace.blood
blood guide language                  # the language, also: std, tests, perf, concurrency, style
```

[development.md](development.md) lists what each system needs beside Blood.

Blood keeps build results in a cache in your home folder, and it grows quickly when several checkouts build. Move it to a disk with room and limit it with two variables:

```sh
export BLOOD_CACHE_DIR=/path/on/a/big/disk BLOOD_CACHE_MAX_GB=60
```

`blood show NAME` prints a definition with its documentation and `blood map --sig PREFIX` lists signatures. Look there before you write a helper: `std` is large. There is no formatter. Keep lines under 120 characters and indent by four spaces.

## Check your work

```sh
blood check --all-errors    # every error in the workspace
blood lint
blood test plugin.delay     # one package, blood test alone runs them all
daw/parity.sh audio         # one part of the frozen answers
```

A [parity](parity.md) part belongs to a change of audio, project files, edits or the control protocol. CI runs all of this on Linux, macOS and Windows.

## Packages and files

```text
daw/serde             JSON for projects, presets, settings and the control protocol
daw/utils             pure helpers, with utils.paths, utils.parallel and utils.zip below it
daw/plugin            the processor API: parameters, events, state, chains
daw/plugin/dsp        filters, delay lines, smoothing (package dsp)
daw/plugin/dynamics   band splitter, band compressor, peak limiter (package dynamics)
daw/plugin/visual     meters and what the visualizers show (package visual)
daw/plugin/kit        what processors share: effect wrapper, voices, sample playback (package kit)
daw/plugin/layout     editor layouts and their pictures (package layout)
daw/plugin/display    curves the effect pictures share (package display)
daw/plugin/<family>   one processor (package plugin.<family>)
daw/plugin/builtins   every processor in one enum, and the catalog
daw/plugin/files      reads the audio files processors play and makes them (package plugin.files)
daw/plugin/preset     the preset format, randomizing, the words of a search
daw/plugin/preset/factory  the factory presets as tables, their tags, genres and sound roles
daw/plugin/preset/files  writes the factory presets to assets/presets
daw/core              the project model, every edit with its inverse, musical time
daw/compose           chords, melodies, bass lines, grooves, song plans, and what reads them back
daw/analysis          tempo, key and class of audio files, the cache of results, folder batches
daw/analysis/<part>   features, slices, notes, scan, picture, song: the same for buffers in memory
daw/media             reading and writing audio files, the peak cache, audio editor sessions
daw/media/signal      resampling, stretching, peaks, loudness (package media.signal)
daw/media/edit        what the audio editor does to samples (package media.edit)
daw/media/pitch       following and changing the pitch of a voice (package media.pitch)
daw/codec-*           the file formats
daw/engine            the audio engine: renderer, voices, mixer, and the handle that controls them
daw/engine/driver     the engine on a device: opening, faults, inputs, recording, MIDI input
daw/engine/export     songs and stems to files, faster than real time
daw/engine/hosted     hosted plugins as `engine.Guests`
daw/library           sample folders: scan, index, search, favorites
daw/library/packs     installed sample packs and `pack:/` references
daw/project           reading, checking and writing `.osp` files
daw/project/flp       opens FL Studio projects
daw/project/compile   a project as the song that the engine plays
daw/project/history   undo and redo
daw/project/processors  keeps processors and sounds of the engine in step with a project
daw/project/controller  what a knob of a MIDI controller does to a project
daw/project/midi      MIDI files, and the notes played lately
daw/project/settings  the settings of the app
daw/project/templates  projects to start from
daw/project/presets   presets on disk and the favourites among them
daw/project/package   a project and its files in one zip
daw/control           commands, answers and errors of the control protocol
daw/control/outside   errors of packages that touch files, on the wire
daw/control/library   the library as the protocol shows it
daw/control/apply     turns commands into edits and applies them
daw/control/query     answers questions about a project: the snapshot, one item, statistics
daw/control/catalog   lists processors and their parameters, and checks commands against them
daw/control/chop      analyses, cuts and transcribes audio for the protocol
daw/control/render    songs, stems and bounces as files, and mixes in memory
daw/control/session   one open project without a window, which answers every request but the live ones
daw/mixassist         measures a mix, plans gain, pan and EQ, and builds sets of songs
daw/reference         analyses a reference song, plans a rebuild and compares
daw/mcp               the MCP server: tools, backends and transport (package `studio_mcp`)
daw/mcp/server        the program `melorrhagia-mcp`
daw/mcp/proof         drives the whole program from outside, `daw/mcp/prove.sh` runs it
daw/mcp/trapping      the server with a tool that traps, for the proof
daw/mcp/client        starts the program and talks to it
daw/mcp/bench         the tests of the tools, and a fake app for them
daw/mcp/bench/hosted  the tests with the Audio Units of macOS
daw/state             everything the interface reads, and every way to change it
daw/state/rig         the engine, device, files and workers behind `state`, and measuring sounds
daw/panels/*          one package for each panel: `browser`, `toolbar`, `performance`, `channel_rack`, `mixer`, `dialogs`, `history`, `notes`, and `parts` for what they share
daw/panels/param_editor  the window of a plugin: controls, pictures, presets
daw/editors           the playlist and the piano roll, and the timeline they share
daw/editors/pitch     the pitch editor, and the worker that detects and renders
daw/editors/audio     the audio editor, and the worker that edits and saves
daw/editors/automation  the dialog with the envelope of an automation clip
daw/editors/strip     the small buttons and knobs of the clip editors' toolbars
daw/editors/bench     pictures of both, and what their frames cost in a long song
daw/host-system       light or dark, files to open, and on Linux the portal for dialogs and links (package system)
daw/dbus              a client of the session bus of Linux
daw/app               the window, the loop, the keys and the commands
daw/app/live          recording, keyboards, monitoring, and devices that come and go
daw/app/control_server  the socket through which the MCP server works in the open project
daw/app/launcher      the small program that opens the library of the app
daw/testkit           test signals, measurements, an offline rig for processors
daw/parity            the frozen answers, see parity.md
daw/blood-kit         marks, themes and widgets of the interface
daw/ui-fork           our copy of Blood's `ui`
```

- Every file of a package shares one namespace, whatever its folder. There are no imports. A name from another package is always written in full: `plugin.ParamId`, `dsp.Biquad`. That is why shared packages have short names. `dsp.X` cannot stand for `plugin.dsp.X`.
- A package may not have the name of one that comes with Blood. The MCP server is `studio_mcp` and the interface kit is `bloodkit` for this reason.
- A file starts with a `///` comment and `namespace <package>`.
- Names are unique in a package. When two parts both want a `Curve`, rename one or give the part a package of its own.
- Constants go to `config.blood`. Tests go to `<file>_tests.blood` beside the code.
- Split at 500 lines, by topic. Methods of one type may be spread over files.
- Visibility: `pub` is for other packages, nothing for this package. `priv` before a free function or a constant hides it from other packages, and other files of this one may still call it by its bare name. `priv` before a method means this file only. Fields need `pub` or `priv` too.

A new package is found through `members: ["daw/**"]`. Its `package.blood` lists the packages it uses:

```blood
/// The subtractive synth: one oscillator, a linear envelope and a low-pass filter per voice.
Package {
    name: "plugin.synth"
    caps: []
    deps: [Dep { name: "plugin" }, Dep { name: "dsp" }, Dep { name: "kit" }]
}
```

`package.lock` is committed, and `blood build` fails without it. Run `blood pkg lock` after a change to a `package.blood`, and commit the result.

## Authority

`caps` lists what a package may touch: `.Fs`, `.Env`, `.Scheduler`, `.Process`, `.Clock`, `.Net`, `.Random`, `.Stdio`, `.Tty`, `.Db`. A package that uses another one must carry its caps too. One file helper in `utils` would have forced `.Fs` on the synth, so `utils.paths` and `utils.parallel` are separate packages.

- Model, DSP, compile and layout code has `caps: []`. Keep it so: split off the part that needs more.
- A function says what it uses with `needs { std.sys.Fs }`, and `main` or a test provides it. Pass data in, instead of a service, where the caller has the data already.
- Code without access to files gets paths as text.
- The folder of the packs is an argument of `load_project` and `save_project`. The app finds it once with `library.packs.root(std.sys.Process.self_path()?)`.
- Tests of code with file access use `std.sys.MemFs`, `std.sys.Env.Test` or `std.test.TempDir`.
- No C. Packages that ship with Blood and carry C themselves are fine.

## Shape of the code

### Closed sets are enums

Blood has no trait objects. The set of built-in processors is known, so [any_processor.blood](../daw/plugin/builtins/any_processor.blood) has one enum with a boxed variant each. Three functions match on it: `serve` for calls that change the processor, `facts` for what it says about itself, and `fill` for what its editor shows. Everything else goes through those three. A payload cannot be changed in place, so its box is moved out and put back, which copies a pointer and allocates nothing.

Generic code takes the trait as a bound: `EffectProcessor<E: Effect>`. It is compiled for each type.

### Values that an editor shows

A processor owns what its editor shows, such as levels, the gain reduction or a pitch, and copies it out in `plugin.Processor.report(p, mut live)`. The host lends it a `plugin.Live` that was allocated on the UI thread and cleared. The default reports nothing.

- An effect made with `kit.EffectProcessor.metered(..)` fills `live.meters` by itself. Its own values go through `report` of `kit.Effect`.
- `kit.GainMeters` fills `live.readout`.
- `dsp.SpectrumTap` fills `live.output` or `live.input` with `live.output.fill(tap)`. `visual.VisualTap` fills the visualizer's part.

### Ownership

There are no lifetimes to write and no reference counts behind your back. `let a = b` moves or copies. A copy of a value that owns memory is only made by `.clone()`, and the compiler asks for it where a view would outlive its owner.

- `xs[i]` and a pattern `.Some(x)` are views. Clone before you store one. To change what is inside an option or enum, build the new value and assign it.
- A struct that holds a slice, such as `plugin.Block`, can be passed down and never kept.
- `match move x` takes the value apart.
- A method that changes its receiver needs a place. `make().render()` is refused: bind the value first.
- A view inside a `Box` cannot leave the function. `Project.processor(key)` therefore returns a copy, and `Project.set_processor(key, move config)` writes one back.
- Return an index and use it twice: `project.channel_index(id)?`, then `project.channels[at].volume = 0.5`.

### JSON

Projects, presets, settings and the control protocol go through `daw/serde`. Blood's own `std.Json` writes enums in another way, so do not use it for them: files that people have saved would no longer open.

| To get | Write in `@serde.Json(..)` |
|---|---|
| a field that may be missing | a default on the field |
| a field that is not written while it has its default | a default on the field and `omit: true` |
| the same, but keep `-0.0`, as for the swing of a song | `omit_plain_zero: true` |
| another name, an old name, snake case | `rename`, `alias`, `rename_all = "snake_case"` |
| a struct with one field, written as that field | `transparent: true` on the struct |
| an enum with its variant in a field | `tag: "type"` |
| an enum with variant and value in two fields | `tag: "op", content: "value"` |
| unknown fields refused | `deny_unknown_fields: true` |
| the fields of a struct among those around it | `flatten: true` |
| anything else | `impl serde.Json` by hand |

An `Option` field without a default may be missing in the text.

The derive also describes the type. `serde.schema_of<T>()` returns its JSON Schema, with the doc comments as descriptions. `serde.decode_exact<T>(bytes)` refuses a text with the full message that people and programs outside read, as the control protocol does, where `serde.decode` has shorter messages. A type with a hand-written `impl serde.Json` writes its own `shape`. `default: "<json>"` states a default that the schema shows and the field cannot express, and `rust: "path"` sets the type name that a message or a schema uses for a text. Its name comes from the Rust version of the app, whose messages the protocol kept.

## Numbers and maths

Blood never joins `a * b + c` into one operation, so code with `+ - * /` and square roots gives the same bits on every system. A plain `+` that overflows traps, also in release builds. Use `wrapping_add` or `saturating_sub` where a number comes from outside.

Take maths for sound from `dsp`, not from `std`. [performance.md](performance.md#fast-loops) has the numbers.

A test with a tolerance keeps it. Do not widen one: a test that only passes with a wider tolerance has found a bug.

## The audio thread

`process`, `reset` and `set_param` allocate nothing, take no lock and do no input or output.

- Allocate in `prepare`, with `Vec.filled(count, 0.0)`. Clear with `reset`.
- `testkit.Rig` compares `std.perf.heap_allocs()` before and after every `process` and `set_param`, so each test that renders sound also proves this. For other code put `@budget(max_heap_allocs: 0)` on a private wrapper in the test: it traps on the line that allocates.
- Hidden allocations are `.clone()` on a `Vec` or `str`, text interpolation, a list literal typed as `Vec`, `push` beyond the capacity, and `Box.new`.
- Data for the audio thread arrives by `try_recv` or `drain` on a channel. What it replaces goes back over another one and is freed on the UI thread.
- An index out of range, an overflow and a failed `requires` stop the program in release builds too. Clamp values from files and from the host before they become an index.

## Tests

The name of a test is a sentence. Never write a test that passes without checking anything. `testkit` has `noise`, `sine`, `sweep`, `hits`, `rms`, `peak`, `level_at`, and `Rig` for a prepared processor:

```blood
test "output never passes the threshold" {
    let rig = testkit.Rig.new(new(), params())
    rig.set(THRESHOLD, -6.0)
    let output = rig.mono(testkit.noise(1.0, 48_000, 5))
    assert testkit.peak(output) <= std.f32.pow(10.0, -6.0 / 20.0)
}
```

## Add a processor

The compressor, [daw/plugin/compressor](../daw/plugin/compressor/compressor.blood), is the model:

| File | What is in it |
|---|---|
| `package.blood` | the first comment and the packages it uses |
| `config.blood` | name, parameter ids, names, choices, ranges, defaults |
| `compressor.blood` | `info()`, `params()`, `new()` and the sound |
| `layout.blood` | `editor()` and its pictures |
| `compressor_tests.blood` | the tests |

1. Give it an id in [ids.blood](../daw/plugin/ids.blood). Ids, ranges, defaults, names and the order of choices are saved in projects and automation, so they may never change afterwards. Keep them `priv const`.
2. Write `params()` with the shorthands of `kit`: `db_param`, `ms_param`, `hz_param`, `percent_param`, `number_param`, `.choice(..)`, `.toggle(..)`.
3. Write the sound. An effect implements `kit.Effect` and `new()` wraps it: `kit.EffectProcessor.metered(X.new())` when its editor shows levels, else `kit.EffectProcessor.new(X.new())`. An instrument implements `plugin.Processor` and `kit.Segmented`, as [the synth](../daw/plugin/synth/synth.blood) does, and takes voices, envelopes, filters and oscillators from `kit`. Override `latency`, `sidechain_input`, `take_reduction_db`, `accepts_notes` and `report` where they apply.
4. Write `editor()` in `layout.blood`. `layout.page(.Medium, [..])` is a layout with one page, `layout.section(title, [rows])` a section. One with a prefix or a switch in its heading is written `layout.SectionSpec { title, prefix: .Some("Mod "), rows }`. A picture is a function of `layout.Values`, and `values.of(THRESHOLD)` reads one.
5. Write the tests with `testkit.Rig`. The rig fails when `process` or `set_param` allocates.
6. Register it in `daw/plugin/builtins`:
   - `package.blood`: the dependency.
   - `any_processor.blood`: one variant and one arm in each of `serve`, `facts` and `fill`. The enum is in alphabetical order.
   - `catalog.blood`: one `Entry` with `info`, `params`, `editor` and `build`, at its place in the menu.
7. Join the shared tests. Most of them walk through the catalog and need nothing. `instrument_tests.blood` (`EXPRESSIVE`, `BENDING`, `TONAL`, `WHEEL`) and `layout_tests.blood` (`level_metered`) have lists.
8. Add its factory presets, its icon, its line in [plugins.md](plugins.md) and its picture for the site.

```sh
blood check --all-errors
blood lint
blood test plugin.compressor plugin.builtins
```

Listen to it too. No unit test noticed a loop that stored an envelope before it fell and so ran one frame late.

### Factory presets

The factory presets are tables in [packs](../daw/plugin/preset/factory/packs), one file or more for each family. A preset names only the parameters it changes:

```blood
atlas("Frost Music Box", ["Music Box"], [("Level", 0.6), ("Layer 1 Transpose", 12.0), ("Reverb Mix", 0.3)])
```

A misspelled parameter, an unknown Atlas patch and a value out of range are errors with the name in them. To add or change a preset:

1. Edit the row in `packs`. A new preset of an instrument also needs a row in `palette/tags.blood`.
2. Run `blood run plugin.preset.files.main -- assets/presets`. The app and the packages use those `.ospreset` files, so commit them too.
3. Run `blood test plugin.preset.factory plugin.preset.files`. One test compares the files with the tables byte for byte, others play the presets of a family.
4. Run `daw/parity.sh presets preset-sound`, and [record](parity.md#a-change-that-is-meant) what you meant to change.

### Processors that play files

A processor never opens a file. It says which files its state names, and whoever may read files hands them over decoded. [The sampler](../daw/plugin/sampler/sampler.blood) is the short example, [the pads](../daw/plugin/pads/pads.blood) the one with many files.

1. `new(..)` takes `kit.Sample` values, one or two channels at the rate of the file. `sample.view_of()` gives both sides as a `plugin.Stereo`, `sample.overview(columns)` the peaks for the editor. `kit.Playhead` plays one through once.
2. `file_of(blob)`, or `files_of(blob)`, returns the references in the state: `pack:/` or an absolute path.
3. `restored(blob, mut files)` takes each with `kit.take_file(mut files, reference)`. A file that could not be read arrives with its reason. The sampler cannot be made then, a pad stays silent. A file that the host never looked for is always an error.
4. In `daw/plugin/builtins/catalog.blood` the family gets an arm in `files_of` and one in `built`, besides its `Entry`.
5. Tests with made-up samples stay in the family. Those with real files go to `daw/plugin/files`, which may read them.
6. Settings at their lowest and highest are often silent. Test the processor with settings that sound.

A host makes every processor through `plugin.files`, which does the whole job:

```blood
let packs = library.packs.root(std.sys.Process.self_path()?)
let instance = plugin.files.instantiate(config, packs, setup)?
```

It asks `plugin.builtins.files_of(config)` for the references, decodes each with `plugin.files.load`, and calls `plugin.builtins.instantiate_with_files`. The convolver's impulse goes the same way. So does Filament's file, except that `plugin.files.load_resynthesis` first makes it into a map, which takes seconds for a long file: the app runs that on a worker, keeps the maps in a `plugin.filament.MapCache` and hands them over in `Files.resynthesis`. A host that decodes on several threads, or keeps files between two calls, does those three steps itself. To save a file that the user picked, turn its path into `plugin.files.reference(path, packs)`. `Instance.blob` is the state to save and `Instance.overview` what the sample display draws.

Atlas names patches instead of sounds: SFZ files that name samples of their own, or presets of an SF2 file. `plugin.files.load_patches` reads them into `Files.patches`, and `plugin.atlas` parses the text and the font without touching a file. The samples of an SFZ file are decoded one after the other: `instantiate` asks for no `std.tasks.Tasks`, which only `main` and tests can provide. Load a large patch on a worker. All Atlas processors of a host share a loaded patch.

Wavetable and Prism get their files from `plugin.files.load_wavetable`. It reads them with `media.decode_interleaved`, which keeps every channel, because a wavetable is the average of all channels and `media.decode_file` folds those after the second into the first two. The parity cases `imported` play a file with four channels.

Grain Cloud starts with the sound of the sampler and takes it with `plugin.sampler.loaded`.

Blood has no way to embed a file, so the empty state of a sampler names `pack:/Instruments/Synth/Lead - Soft [A3].wav`, and the sampler cannot be made without the packs. Two processors or pads with the same file share one copy, see [what instances share](#what-instances-share).

### A curve drawn while the song plays

The Slackline owns its curves, and a change from the editor travels as a value:

1. The editor keeps the `plugin.slackline.SlacklineBank` it draws in. After an edit, `old.changes_to(new)` returns one `CurveChange` for each slot that differs. This allocates, so it belongs on the UI thread.
2. The host sends each `CurveChange` to the audio thread, which calls `Slackline.redraw(change)`. That does not touch the heap, keeps what was recorded and fades to the new curve.
3. `SlacklineBank.blob()` is the state to save.

`ProcessorHost.sync` does steps 1 and 2. It compares the blobs of the running and the wanted state, returns a `HostCommand.Edit`, and `deliver` hands it to `EngineHandle.edit_processor`. The app only calls `sync` after an edit, as for everything else.

### What changes while it plays

Two processors take a new blob without being made again: Slackline its curves (`plugin.builtins.live_edit`), and Weave its chain. No other built-in has data that can move under a playing note. All others are made again when their blob changes. Parameters are always live.

For a chain `sync` calls `ChainController.update`. Nodes that stay keep their sound, new ones fade in and old ones come back through a mailbox. What the app has to do:

- Call `ProcessorHost.sync` after each edit and undo.
- While a control is dragged, call `set_node_param` or `set_cable_gain`. The project gets the final value with an ordinary edit.
- Call `ProcessorHost.idle` on every frame of the interface. It frees the nodes that chains let go of and the files nobody plays.
- Close every processor with `EngineProcessor.close`. A Weave that is only dropped leaks its mailbox, and a shared table that is not closed stays in memory.

### What instances share

Large tables are made once and shared by all instances. `std.sync.Shared` is linear, and would make every type around a processor linear too. [`kit.Lent`](../daw/plugin/kit/lent.blood) is the way around it: a value that is the instance's own, or the handle of a `std.hot` box that holds this instance's `Shared`.

- `lent.with({ table => .. })` reads in place. It takes no heap and no lock that another instance could hold. Each instance has a box of its own, so two threads never meet at one.
- A closure cannot change `p` while it reads a field of `p`. Take the field out first: `let held = std.mem.replace(mut p.tables, kit.Lent.away())`, and put it back after.
- A `kit.Shelf` keeps the values of one kind by key and lends them. `plugin.builtins.Shelves` has one for each kind. `ProcessorHost` owns them, and `plugin.files.instantiate_sharing` takes them. `plugin.files.instantiate` and tests go without, and then every instance has its own.
- The generated tables stay until the host closes. Kernels of the convolver and files go when `sweep` finds that no instance reads them. A file is known by path, time and length, so a changed one is read again.
- Read once for each block or voice, not for each sample: a read costs about 25 ns.

### Hosted plugins in a project

`daw/project/hosted` is the layer of `project.processors.Plugins` over `daw/hosting`. A `Session` holds the plugins the interface thread knows, `HostedPlugins(session)` serves `Plugins`, and `engine.hosted` plays the other half.

```blood
let session = project.hosted.Session.new(known, modules)?
provide { project.hosted.HostedPlugins(session) } {
    let commands = host.sync(model)     // makes, reloads and closes plugins
    let _ = session.collect()           // often: closes what the engine let go of
}
```

A plugin that is no built-in becomes a guest, on a channel, in an effect slot or as a node of a chain. `host_param_changed` tells the editor of a node when a macro or an undo moved its parameter. `project.processors.prepare_export` makes the processors of a project for a file, plugins included.

## Traps

- `find` and `contains` with a closure exist on `Vec<T>`, not on `[T]`. Let a helper that needs them take a `Vec<T>`.
- `let (a, b) = (xs[i], ys[i])` is refused for borrowed elements. Use two `let`s.
- `assert (try f(x)) is .Err(..)` needs the parentheses.
- A test that plays many presets can pass the time limit of one test. Split it by family or folder.
- Literals without a place that gives them a type are refused or become `i64`. Write `0u64`, `[0.0f64, 1.0]`, `(0.0f64, 0u64)`.
- The words `test`, `region`, `scope`, `recur` and `const` are reserved. A field called `region` needs another name, or `r#region`.
- `x?` on an option works only in a function that returns an option. In a test or a function with `fails`, write `x.get()?`.
- A method with `priv` is not found from another file of the package. A `priv` free function is, and so are the helpers in test files: give each a name of its own.
- `X {}.method()` and `== X {}` before a block need parentheses: `(X {}).method()`.
- A `str` constant is no pattern. Write `id if id == plugin.EQ_ID => ..`.
- A `match` on a view copies nothing out: `for x in move xs` and `match move x` do.
- `std.path.relative` folds `..` before it compares, which is wrong when a folder on the way is a link. Use `daw/project/paths.blood`.
- A name that shadows a parameter is reported. `let t = t.clamp(..)` becomes `let share = t.clamp(..)`.
- A closure in the condition of an `if` needs parentheses around the call: `if (xs.any { x => x.on }) { .. }`.
- `for` binds one pattern and has no index form.
- `X {}` works outside the package only when every field has a default and none is `priv`. Offer an `X.new()` otherwise.
- A default on a field is a literal, a constant, a struct of constants or a plain function call. Name anything that has to be computed.
- `.default()` and other functions that come from a trait need the type in front: `dsp.Lfo.default()`. Functions written for the type can be shortened to `.new()`.
- Inside `impl Processor`, call another method of the trait as `plugin.Processor.reset(mut p)`. The short form finds an inherent method of the same name first.
- A default on a field cannot be a tuple literal or a list of tuples either. Name it as a constant.
- A stored function captures nothing, so a picture for each of three oscillators is three small functions that call a shared one.
- A struct that holds a function cannot move to the audio thread. Hold an enum of what the function would do, as `kit.Map` does for the knobs of the effects inside a synth.
- `argument aliasing`: a method with `mut p` takes no `p.field` beside it. Copy the field to a local first.
- `$` in text is written `$$`.
- `f.to_u32()` of a negative float is 0. To keep the bits write `.to_i32().to_u32()`.
- `[a, b]` without a type is an array of fixed length and has no `push`, `map` or `contains`. Write `let xs: Vec<T> = [a, b]`.
- A struct that holds a slice and is passed as `mut` keeps everything borrowed that it is given. Pass the slice as a parameter of its own.
- A function cannot return a view out of a `match` on a boxed payload. Let it fill a `mut` parameter.
- `-1000.0f32.ln()` is the logarithm of a negative number. Write `-(1000.0f32.ln())`.
- Floats have no `cmp` or `total_cmp`. Sort with a small function that returns `.Less`, `.Greater` or `.Equal`.
- A failed `assert a == b` shows text and numbers, and no lists. Collect what fails in a `Vec<str>` and assert that `std.text.join(failures, ", ") == ""`.
- More than one `bool` parameter on a public function, and a local with the name of a parameter, are lint errors.
- `Copy` is refused for a type that holds a `str` or `Vec`. The lint asks to add it to a small type without one. Above 100 bytes or so leave it out: parameters are borrowed anyway, so dropping it costs nothing. A type inside `[.None; 32]` has to be `Copy`.
- Generic wrappers can never be `Copy`, and the lint does not see that. They are listed under `affine` in `blood-lint.json`.
- `catch { _ => x }` is reported as a silent catch. Name the errors you expect, or write `f() ?? return false`.
- `Vec.pop`, `get`, `remove` and `insert` can fail. Use `last()`, an index after a length check, `try_remove`, or `?? ()`.
- `Channel.recv` and values handed to a callback count as borrowed. Use `drain(mut list)` or clone.
- `text[..at]` counts bytes and is a view.
- `Processor`-like types that call C cannot implement a trait, because trait methods cannot ask for services. Give them plain methods and a case of their own in an enum.
- A `shareable` layer cannot hold `std.Unsafe` or a window service, and cannot provide them inside a function. When its calls need them, put each into an exported `@c_fn`, which may provide anything, and call it through a `shareable extern service`. `daw/engine/hosted` does that.
- `fork` cannot take a linear value along. Park it in a shared `std.hot` box and claim it on the other side, as `TakeWriter.park` does.
- A pattern cannot bind `mut`, so a linear value inside an enum or an `Option` cannot be changed in place. Keep it in a `Vec` and use `xs[0].method()`, or take it out with `std.mem.replace` and put it back.
- A test program takes no arguments of its own. A test that needs a second process starts itself with `std.os.args()` and a variable in the environment, as `daw/hosting/sandbox/sandbox_tests.blood` does.
- A `CStr` or `Ptr` parameter of a C callback traps on NULL. Take a `u64` where a caller may pass none.
- `NSApplication.sharedApplication` connects to the window server and starts threads. Ask for it only in a process that shows windows.
- `std.sys.config_dir()` answers `~/.config` on macOS. The app keeps its files in `~/Library/Application Support`: use `utils.paths`.
- `xs.view_of_mut()[a..b]` is read only. Take `xs.slice_mut(a, b)`.
- A function stored in a field cannot fail or take an argument with `move`, and what it returns counts as a view of its arguments.
- `let kernel = if fresh { x.a } else { x.b }` copies the one it picks when it owns memory, on the heap and without a message. Call the function in each branch, or `match` with one call per arm.
- There is no `static` list. What instances share belongs to whoever makes them, see [what instances share](#what-instances-share).
- `package.lock` is committed, and `blood build` fails without it. Run `blood pkg lock` after a change to a `package.blood`, and commit the result.
- `match move x { .A(a) => .., other => x = other }` clones the payload of the arm that catches the rest, on the heap. Ask `if !(x is .A(_)) { return }` first.
- A closure given on to another function needs `from {}` in its type: `|mut GuestNode| -> () from {}`.
- `.clone()` on a value of a type parameter is refused when the result leaves a closure. Clone where the type is known.
- A layer can only be provided in `main` and in tests. Any other function asks for the service with `needs`.
- `for each in mut list` does not take elements that only move. Use `for each in move list`, or `Vec.drain_with` for linear ones.
- A `linear struct` can only be taken apart in its own package. Give it a `close`.
- `Dep { name: "utils.paths" }` is not enough for a package with capabilities. Grant them: `Dep { name: "utils.paths", caps: [.Env, .Fs] }`.
- A `Vec` cannot hold slices. A parameter of the type `[[f32]]` takes a literal: `f([left[..], right[..]])`.
- A tuple is no place: `(a, b) = f()` is refused. Bind new names and assign each.
- A `catch` arm names its type: `PitchError.Stretch(_) => ..`. An arm that covers several types cannot read the error. Where `main` only prints it, let `main` fail with it.
- An argument for a `mut` parameter is a place, so `f(mut v[a..b])` works and `f(mut v.slice_mut(a, b))` does not. To write to a part in a loop bind `let part = v.slice_mut(a, b)`.
- `Vec.push` in a loop is not turned into vector code. Fill a small array and append it with `items.copy_from_slice`: taking stereo apart became twice as fast.
- `Fs.exists` and `Fs.stat` do not follow links. Go through `Fs.resolve` first.
- `std.f32.exp2` is often not the nearest `f32`. In sound code write `dsp.exp2(x.to_f64()).to_f32()`, which is, and is faster.
- `if !(x is .Some(y)) { return }` does not bind `y` for the lines after it. Write `let y = x ?? return`.
- `std.simd` cannot turn floats into bits, so a power of two has no `f32x8` form. A plain loop over a `[f32; 32]` that holds one kind of maths becomes vector code by itself.
- `match move x` passed straight to `push` counts as a view. Push in each arm.
- A type called `Eq` breaks every `@derive(Eq)` of its package.
- `type` names a refined type only. A tuple type cannot get a short name: write a small struct.
- A function whose error holds text borrows its text argument, so `parse(text[..n])?` on a local view is refused. Let an inner function return an option and build the error outside of it.
- `(try f(x)) is .Err(.Missing(_))` tests a failure in one expression.
- `Fs.resolve` also answers for a file that is not there. Ask `Fs.stat` whether it exists.
- A function may fail with several types, `fails { A, B }`, and `fail .Variant` picks the right one. `try f()` into a `Result` takes exactly one type. To turn several into one, write an arm for every variant of all but the last, then `other =>` for the last, as `daw/control/apply/joined.blood` does.
- There is no function that panics. A test writes `else { assert false; return }`.
- `"$error"` of a `std.sys.IoError` starts with the path and has no number. `utils.os_error_text(error.kind)` gives `No such file or directory (os error 2)`.
- `"$value"` prints `60.0` and `1e38`. For `60` and all 39 digits use `utils.plain` or `utils.plain_f32`. An enum prints with the name of its type.
- `while at < end { at += step }` traps when the step comes from outside and the sum passes the largest number. Use `saturating_add`.
- A closure for a function without `needs` cannot touch files. `project.map_file_refs` therefore runs twice in `project.package`: first to list the files, then to put in the new names.
- `catch` takes a borrowed view of what the error holds. Clone a text before you keep it or fail with it.
- A struct with an `Fd` is linear. Close it on every path with `defer x.close()`, and use `errdefer` in the function that opens it.
- Entries of a file that point at others may overlap. Check the sum of the work, not just each entry: 2,000 zones that each play the same 2,000 zones fit in a SoundFont of 50 KB.
- Blood keeps atomics at an address for its own library, and Windows has no function to link to for them. `native.add` and `native.swap` are two steps there. Count owners with `native.count_up` and `count_down`, and lock with `native.try_lock`.
- `std.compress` reads gzip but no bare deflate stream. `daw/utils/zip` puts a gzip header before it and a trailer after it.
- An `assert` cannot run in a callback that is passed to a function with `needs { std.tasks.Tasks }`. Take notes in the callback and assert afterwards.
- In `f(g()?) catch { .. }` a failure of `g` lands in the `catch` too. Bind the result of `g` first.
- `utils.parallel.map` gives each worker one run of items when it has fewer workers than cores, since the scheduler starts a worker for each run. A few long jobs of unequal length finish sooner with `std.tasks.for_n_bounded(n, workers, f)`, which hands them out one by one.
- Text takes values as `$name` and `${expression}`. `{name}` stays as it is, without a warning.
- `"${value}"` of an enum prints the type too: `DrumPart.Kick`.
- A closure that captures something cannot be kept in a `let`. Pass it straight to the function that calls it.
- `try f()` gives `.Ok` or `.Err`. There is no `std.panic`: `assert` works outside tests too.
- A service with a default layer still has to be in `needs`, and `main` or the test still has to provide it.
- Names of test helpers, their methods and the tests themselves are unique in the whole package.
- A test that counts heap allocations also counts its own mock. A mock that logs events needs a fixed capacity.
- A pattern borrows, so `match try f()` cannot move the value out. Write `let made = f() catch { .. }` and take `move made` apart.
- `Renderer.settle_offline` stops when the queue of garbage is full, after 256 commands. To empty a full command queue, call it in turns with `collect_garbage`.
- A parameter called `project` hides the package `project.compile`. Call it `model`.
- `sample` and `blood profile --sample` may time out on a busy Mac. Time the steps with `std.perf.now_ns()`.
- `rem_euclid(1.0)` gives 0.0 just under a whole turn. For a phase `x - x.floor()` is faster. `dsp.part_of_turn` does it.
- `blood test` prints `refused .. superseded before execution` when a source changes while it runs. Those tests did not run: start it again.
- An index into a `Vec` in a loop checks the length and the sharing at every frame. Copy small state structs into locals before the loop, and write a ring in runs with `slice_mut`: the visualizer went from 7.4 to 2.7 ns, Reelcut from 18 to 14.
- Biquads in series that run one after the other over a block wait for their own last sample. Run two of them in one loop: the equaliser with everything high went from 65.7 to 47.5 ns.
- When one oscillator hears another, only a true loop has to run frame by frame. Sort the rest so that each hears a finished block, and inside the loop read all unison voices of a frame at once: Prism with three coupled oscillators went from 129 to 64 ns.
- A line that starts with `.new(..)` goes on with the `let` above it. Write the type: `Voice.new(..)`.
- Filters side by side, such as the bands of a vocoder, have the same trouble when each band runs alone over a chunk. Put two bands into the lanes of a `simd<f64, 2>`: 16 bands went from 79.1 to 52.4 ns, and every bit stayed. Convert the lanes one by one, since `std.simd` has no step from `f32` to `f64`.
- A parameter that takes a closure with captures is written `f: T -> bool`. `f: fn(T) -> bool` takes only one that captures nothing.
- A processor with a transform is slow in a debug build. When a test over the whole catalog or a whole song nears the limit of 30 s, split its cases over more tests, which run side by side.
- Work out a resting point with the function the loop uses. The Drawbar took `tanh(bias)` from the library and the curve from `kit.fast_tanh`, and silence came out as 2.8e-18 in place of 0.
- A feedback loop with a resonant filter in it gains at the cutoff. The Delay at full resonance reached infinity, so its loop now bends what is above twice full scale.
- Two poles in a row write `x = state` after each step. Without it both filters run beside each other on the same `x`. The rotary speaker of the Drawbar was off by -24 dBFS over this.
- A default can hide a processor. The first slots of the Slackline change nothing, so its tests give it curves and keys of their own.
- A callback cannot be called in code that a `fork` runs. The compiler says `cannot_mutate_immutable_borrow`. Give out the queue, and let each owner write its own loop, as `daw/state/rig/crew.blood` does.
- A `fork` shares `std.sync.Channel` and `std.sync.Atomic`, and no `linear` type of ours that holds them. Bind them to locals first: `let (jobs, done) = (crew.jobs(), crew.done())`.
- `?` with a linear value at hand is refused as `linear_not_consumed`, because nobody lets the value go on the way out. Write `defer b.close()` right after you make it. The value stays usable.
- A list of linear values starts with `Vec.new_linear<T>()` and ends with `Vec.drain_with(move xs, { move x => x.close() })`.
- `std.hot.try_box_claim` takes the box away from every other thread until `box_put`. The interface thread must not claim a box that the audio thread plays, not even to read a flag: that block is lost. Keep the flag beside the box in a `std.sync.Shared<Atomic<..>>`.
- The first input of a program on macOS waits until the user has answered about the microphone, and nobody can cancel that call. Open it with `AudioHost.start_input`. A `fork` is no way out, because its `scope` waits for it when the app quits.
- `std.hot.box_new_shared` wants a type that can be dropped. For a linear value take `try_box_new_shared` and `try_box_into_inner`.
- A `match` pattern takes a constant only when its value is one literal. `const NAME: i32 = TEXT + 1` is refused there, so write the number out.
- Every `Dep` on a package with `ffi`, or on one whose tests provide `ui.WindowHost` or a callback, needs `allow_ffi: true`. If one package of the workspace leaves it out, the tests of the package it names are refused with "package does not declare capability `.Ffi`".
- An `extern service` is provided in the body of `main`, a `test` or an `@export` function, and nowhere else. Helpers take it with `needs`. One with `@indirect` functions goes into a second `provide` inside that of `std.Unsafe`.
- A `fork` cannot reach `std.sys.Env` or `std.sys.Stdio`. Read what a worker needs before, and put it into the job.
- A dynamic library sees no arguments of the process. The program that opens it hands them over. `ffi.symbols` lists the names of its `@export` functions too.
- `std.sys.Host` holds the environment, files and clock. Next to `std.sys.MemFs` or `std.sys.Env.Empty` provide `std.sys.Clock.Live` alone. `std.sys.Env.Test.set(NAME, value)` sets a variable for one test.
- `mut` is refused in a return type. Return an index, or take a closure that gets the value.
- An arm for errors of several types cannot print them. Name the variants that carry a text.
- A default on a field cannot call a function whose types have to be inferred.
- `assert x is .P { b }` does not bind `b` for the lines after it. Write `let .P { b } = x else { fail .. }`.
- `\x` in a text takes ASCII only.
- The arms of a `catch` cover every case of an error. `_ => ?` passes the rest on and is not reported as a silent catch.
- Type arguments stand in `<..>` in code and in `::<..>` inside `quote { .. }`.
- `text + text` does not exist, and neither does `trim_end_matches`. Write `"$a$b"`.
- A `match` arm `.Err(error)` binds what `catch { error => .. }` binds. An enum error takes no `Type(error)` pattern.
- `std.path.is_under_in(flavor, path, folder)` is false for the folder itself.
- A package without capabilities cannot name the errors of one that has some. `control` keeps such an error as its code and message, and `control.outside` makes it from the typed error.
- `"$x"` allocates a string for each number. `serde` writes whole numbers straight into its buffer, which made the snapshot of a large project 16 % faster.
- A generic type that a `quote` builds is a borrowed view until it has a name: `let made = quote { .. }` first.
- The machine may be shared. Never raise `BLOOD_JOBS`.

- A list of numbers in a `for` needs a type as well: `for x in [0.0f64, 0.5]`.
- `mut` slices cannot be bound with `let`. Take them as parameters.
- `Vec.filled(count, 0.5)` passed straight to a `[f32]` parameter has no element type. Bind it to a typed `let` first.

## Before a pull request

These pass:

```sh
blood check
blood lint
blood test          # the packages you changed, CI runs the rest
daw/parity.sh       # the parts your change can reach
```

Then check by hand:

- No stub, no `trap("todo")`, no constant that stands in for a result.
- `caps` is as small as before, or the pull request says why it grew.
- A trap that cost you time is in the list above.
