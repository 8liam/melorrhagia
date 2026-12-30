# Porting Melorrhagia to Blood

Melorrhagia is moving from Rust to [Blood](https://github.com/anomalyco/blood). This page tells you how to port one part. What to port and in which order is in [port-plan.md](port-plan.md). Panels and editors have a page of their own: [porting-ui.md](porting-ui.md).

The Rust code in `crates/` stays untouched and buildable until the last part is ported. It is the reference: ported code is right when it gives the same results.

## Set up

```sh
export PATH=$HOME/.blood/bin:$PATH    # Blood 0.0.26, pinned in workspace.blood
blood guide language                  # the language, also: std, tests, perf, concurrency, style
blood check --all-errors              # every error in the workspace
blood lint
blood test plugin.delay               # one package, blood test runs them all
daw/parity.sh                         # compares the port with the Rust code
```

`blood show NAME` prints a definition with its documentation and `blood map --sig PREFIX` lists signatures. Look there before you write a helper: `std` is large. There is no formatter. Keep lines under 120 characters and indent by four spaces.

Blood keeps build results in a cache in your home folder, and it grows quickly when several checkouts build. Move it to a disk with room and limit it with two variables:

```sh
export BLOOD_CACHE_DIR=/path/on/a/big/disk BLOOD_CACHE_MAX_GB=60
```

## Port one part

1. Read the Rust module and its tests from start to end.
2. Create `daw/<crate>/` with a `package.blood`, or a folder below it for a part that stands alone.
3. Port constants and types, then functions, then every test. Keep names, documentation comments and order, so that both sides can be read next to each other.
4. Run `blood check --all-errors` often. A check of every package takes about two seconds.
5. Add a parity comparison if the part computes audio, writes files or changes projects.
6. Go through the [finish gate](#finish-gate).

Port what the code does and write it the way Blood wants it. A line-by-line copy of iterator chains and builder types reads badly and often does not compile.

## Packages and files

```text
daw/serde             JSON with the layout Rust's serde writes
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
daw/mcp/client        starts the program and talks to it, for the comparison
daw/mcp/bench         the tests of the tools, and a fake app for them
daw/mcp/bench/hosted  the tests with the Audio Units of macOS
daw/state             everything the interface reads, and every way to change it
daw/state/rig         the engine, device, files and workers behind `state`
daw/host-system       light or dark, files to open, and on Linux the portal for dialogs and links (package system)
daw/dbus              a client of the session bus of Linux
daw/panels/*          one package for each panel: `browser`, `toolbar`, `performance`, `channel_rack`, `mixer`, `dialogs`, and `parts` for what they share
daw/panels/param_editor  the window of a plugin: controls, pictures, presets
daw/editors           the playlist and the piano roll, and the timeline they share
daw/editors/pitch     the pitch editor, and the worker that detects and renders
daw/editors/audio     the audio editor, and the worker that edits and saves
daw/editors/automation  the dialog with the envelope of an automation clip
daw/editors/strip     the small buttons and knobs of the clip editors' toolbars
daw/editors/bench     pictures of both, and what their frames cost in a long song
daw/app               the window, the loop, the keys and the commands
daw/app/live          recording, keyboards, monitoring, and devices that come and go
daw/app/control_server  the socket through which the MCP server works in the open project
daw/app/launcher      the small program that opens the library of the app
daw/testkit           test signals, measurements, an offline rig for processors
daw/parity            the comparison with the Rust code
daw/blood-kit         marks, themes and widgets of the interface
daw/ui-fork           our copy of Blood's `ui`
```

- A package has the name of its crate without `studio-`. Two crates would clash with packages that come with Blood and need another name: `crates/mcp` is `studio_mcp`, and `crates/ui` is `bloodkit`.
- Every file of a package shares one namespace, whatever its folder. There are no imports. A name from another package is always written in full: `plugin.ParamId`, `dsp.Biquad`. That is why shared packages have short names. `dsp.X` cannot stand for `plugin.dsp.X`.
- A file starts with a `///` comment and `namespace <package>`.
- Names are unique in a package. When two Rust modules both have a `Curve`, rename one or give the part a package of its own.
- Constants go to `config.blood`. Tests go to `<file>_tests.blood` beside the code.
- Split at 500 lines, by topic. Methods of one type may be spread over files.
- Visibility: `pub` for other packages, nothing for this package, `priv` for this package too when it stands before a free function or constant, and for this file only when it stands before a method. Use no keyword for a method that another file of the package calls. Fields need `pub` or `priv` too.

A new package is found through `members: ["daw/**"]`. Its `package.blood` lists the packages it uses:

```blood
/// The subtractive synth: one oscillator, a linear envelope and a low-pass filter per voice.
Package {
    name: "plugin.synth"
    caps: []
    deps: [Dep { name: "plugin" }, Dep { name: "dsp" }, Dep { name: "kit" }]
}
```

## Authority

`caps` lists what a package may touch: `.Fs`, `.Env`, `.Scheduler`, `.Process`, `.Clock`, `.Net`, `.Random`, `.Stdio`, `.Tty`, `.Db`. A package that uses another one must carry its caps too. One file helper in `utils` would have forced `.Fs` on the synth, so `utils.paths` and `utils.parallel` are separate packages.

- Model, DSP, compile and layout code has `caps: []`. Keep it so: split off the part that needs more.
- A function says what it uses with `needs { std.sys.Fs }`, and `main` or a test provides it. Pass data in, instead of a service, where the caller has the data already.
- Code without access to files gets paths as text. In Rust `SlicerLoop::new` turns a path into a `pack:/` reference, in Blood the caller passes the reference.
- The folder of the packs is an argument of `load_project` and `save_project`. The app finds it once with `library.packs.root(std.sys.Process.self_path()?)`.
- Tests of code with file access use `std.sys.MemFs`, `std.sys.Env.Test` or `std.test.TempDir`. They replace the global test folders the Rust tests share.
- No C. Packages that ship with Blood and carry C themselves are fine.

## Rust to Blood

| Rust | Blood |
|---|---|
| `struct Tick(pub u64)` | `pub struct Tick { pub raw: u64 }`. Tuple structs do not exist |
| `#[derive(Debug, Clone, Copy, PartialEq, Default)]` | `@derive(Show, Copy, Eq, Default)`. Every type can `.clone()`. `Eq` works with floats |
| `#[default]` on a variant | `@std.Default(default)` on the variant |
| `impl Default` with other values | defaults on the fields: `pub mix: f64 = 0.5`, then `Setting {}` |
| `enum E { A { x: u8 } }`, `E::A { x }` | the same, `.A { x }` where the type is known |
| `x as f32`, `x as usize` | `x.to_f32()`, `x.to_u64()`. Float to integer saturates as in Rust. Integer to a smaller integer traps when it does not fit |
| `usize` | `u64` |
| `&T`, `&mut T` parameters | `x: T`, `mut x: T`. The caller writes `f(mut x)`, a method call `x.f()` needs no mark |
| parameter by value | `move x: T`, `f(move x)` |
| `let mut x` | `let x`. Every local can change |
| `trait` with associated types | `trait`. Most traits of the app need no associated type |
| `dyn Trait`, closed set | an enum of the implementations, see [Traits without dyn](#traits-without-dyn) |
| `Box<dyn Fn>` in a field | `fn(T) -> R`. A stored function captures nothing. Store the captured data beside it |
| `impl FnMut(&T) -> R` handed on to a helper | the same `f: T -> R` parameter. A closure that captures cannot be stored in a `let`, so write a small function instead |
| `impl Fn(T) -> R` parameter | `f: T -> R`, `(A, B) -> R`. It may capture and may not be stored |
| `|x| x + 1`, `|| 0` | `{ x => x + 1 }`, `{ => 0 }` |
| `Option`, `?` on it | `Option`, `.Some(x)`, `.None`, `?` works in a function that returns an option |
| `Result<T, E>`, `?` | `fn f() -> T fails { E }`, `f()?` |
| `Err(e)` | `fail e` |
| `match f() { Err(E::Missing) => .. }` | `f() catch { E.Missing => .., error => .. }` |
| `thiserror` | an enum with `impl Show`. `"$error"` prints it |
| `serde` derive | `@derive(serde.Json)`, see [JSON](#json) |
| `Arc<T>`, never changed | a plain value where one owner is enough, else `std.sync.Shared<T>` |
| `Rc<RefCell<T>>`, `Cell` | one owner and `mut` parameters. An index into a `Vec` replaces a pointer |
| `Mutex`, atomics | `std.sync.Mutex<T>` with `m.with { mut v => .. }`, `std.sync.Atomic<T>` with the same orderings |
| `mpsc`, `crossbeam` | `std.sync.Channel<T>`: `try_send`, `try_recv`, `drain`. It is linear: somebody has to release it |
| `thread::scope`, `spawn` | `scope { fork { .. } }`, or `utils.parallel.map` for work over a list |
| `HashMap`, `BTreeMap`, `HashSet` | `Map` (keeps insertion order until a key is removed), `std.BTreeMap`, `Set` |
| `xs.iter().map(f).collect()` | `[f(x) for x in xs]`, with a filter: `[f(x) for x in xs if x.on]` |
| `.any`, `.all`, `.position`, `.fold`, `.retain`, `.sort_by_key` | methods of a `Vec`: `xs.any { x => x.on }`. `.position` is `.find_index` |
| `for (i, x) in xs.iter().enumerate()` | `for i in 0..xs.len() { let x = xs[i] .. }` |
| `for x in &mut xs` | `for x in mut xs { x.volume = 0.0 }`. Use an index when the body reads the list too |
| `a..b` as a value | two numbers. Indexing with `xs[a..b]` works |
| `let [a, b] = xs` | return a tuple: `let (a, b) = pair()` |
| `const N` as an array length | the number written out: `[f32; 24]`. State the relation in a comment and test it |
| `<const N: usize>` | a field with the size |
| `const TABLE: [E; 3]` | the same. A list that holds functions has to be a function that returns a `Vec` |
| `LazyLock` table | compute it in `prepare` or build it once and pass it along |
| operator traits | methods: `.plus()`, `.minus()`. Only `==` and `<` can be defined, by `Eq` and `Ord` |
| builder that takes `self` | a struct with default fields: `Param { id, name, range: (0.0, 1.0) }` |
| `wrapping_add`, `saturating_sub` | the same names. `@overflow(wrap)` on a function changes `+ - *`. Plain `+` traps in release builds too |
| `i.min(j)` for integers | `std.num.min(i, j)`, also `max` and `clamp`. Floats have the methods |
| `x.powi(2)`, `10f32.powf(x)` | `x * x`, `std.f32.pow(10.0, x)` |
| `x.mul_add(a, b)` | `std.f32.fma(x, a, b)` |
| `x.copysign(y)` | `std.f32.copysign(x, y)` |
| `#[test]`, `assert_eq!` | `test "a sentence" { assert a == b }`. A failed assert shows both sides |
| `#[should_panic]` | leave the test out and list it, or test the check behind it |
| `fs::write` to a temporary file, then `rename` | `std.sys.Fs.write_durable(path, bytes, .Stable)` |
| `path.canonicalize()` | `std.sys.Fs.resolve(path)`. `std.path` works on text only |
| `path.parent()`, `file_name()`, `extension()` | `std.path.parent_in(std.path.host_flavor(), path)` and its like. The short `std.path.parent(path)` splits at `/` alone, also on Windows. `daw/check.sh` refuses it |
| `criterion`, ignored timing tests | `pub fn bench_x(mut b: std.perf.Bencher) -> u64` and `blood bench`, or `daw/parity.sh speed`, `media-speed` and `analysis-speed` |
| `debug_assert!`, `unreachable!` | `requires` on the function, or `assert`, which traps in release builds too |

### Traits without dyn

Blood has no trait objects. The set of built-in processors is known, so [any_processor.blood](../daw/plugin/builtins/any_processor.blood) has one enum with a boxed variant each. Three functions match on it: `serve` for calls that change the processor, `facts` for what it says about itself, and `fill` for what its editor shows. Everything else goes through those three. A payload cannot be changed in place, so its box is moved out and put back, which copies a pointer and allocates nothing.

Generic code takes the trait as a bound: `EffectProcessor<E: Effect>`. It is compiled for each type, as in Rust.

### Live values without shared atomics

A Rust processor and its controller share atomics: `MeterTap`, `GainTap`, `PitchCell`, `SpectrumTap`. In Blood the processor owns these values and copies them out in `plugin.Processor.report(p, mut live)`. The host lends it a `plugin.Live` that was allocated on the UI thread and cleared. The default reports nothing.

- An effect made with `kit.EffectProcessor.metered(..)` fills `live.meters` by itself. Its own values go through `report` of `kit.Effect`.
- `kit.GainMeters` replaces `GainTap` and fills `live.readout`.
- `dsp.SpectrumTap` fills `live.output` or `live.input` with `live.output.fill(tap)`. `visual.VisualTap` fills the visualizer's part.

### Ownership

There are no lifetimes to write and no reference counts behind your back. `let a = b` moves or copies. A copy of a value that owns memory is only made by `.clone()`, and the compiler asks for it where a view would outlive its owner.

- `xs[i]` and a pattern `.Some(x)` are views. Clone before you store one. To change what is inside an option or enum, build the new value and assign it.
- A struct that holds a slice, such as `plugin.Block`, can be passed down and never kept.
- `match move x` takes the value apart.
- A method that changes its receiver needs a place. `make().render()` is refused: bind the value first.
- A view inside a `Box` cannot leave the function. `Project.processor(key)` therefore returns a copy, and `Project.set_processor(key, move config)` replaces `processor_mut`.
- Return an index and use it twice where Rust returned `&mut T`. `project.channel_index(id)?` and `project.channels[at].volume = 0.5` replace `project.channel_mut(id)?.volume = 0.5`.

### JSON

`daw/serde` writes what `serde_json` writes, byte for byte, floats included. Blood's own `std.Json` differs for enums, so do not use it for projects, presets or the control protocol.

| serde | `@serde.Json(..)` |
|---|---|
| `default` | a default on the field |
| `default, skip_serializing_if` | a default on the field and `omit: true` |
| `rename`, `alias`, `rename_all = "snake_case"` | the same names. Snake case is the only case the app uses |
| `skip_serializing_if` that keeps `-0.0`, as for the swing of a song | `omit_plain_zero: true` |
| `transparent`, or a tuple struct with one field | `transparent: true` on the struct |
| `tag = "type"` | `tag: "type"` |
| `deny_unknown_fields` | `deny_unknown_fields: true` |
| `flatten` on a field | `flatten: true` |
| `tag` with `content` | `tag: "op", content: "value"` |
| `untagged`, `with` | write `impl serde.Json` by hand |

An `Option` field without a default may be missing in the text, as in serde. Text with `omit: true` is left out when it is empty.

The derive also describes the type, and that one description has two readers. `serde.schema_of<T>()` returns the JSON Schema that Rust's `schemars` derives, with the doc comments as descriptions. `serde.decode_exact<T>(bytes)` refuses a text with the message `serde` has for it, where `serde.decode` has shorter messages of its own. Use `decode_exact` where a person or a program outside reads the message, as the control protocol does. A type with a hand-written `impl serde.Json` writes its own `shape`. `default: "<json>"` states a default that the schema shows and the field cannot express, and `rust: "path"` names the Rust type of a text where the message or the schema depends on it.

## Numbers and maths

Blood never joins `a * b + c` into one operation, and neither does rustc. Ported DSP is therefore bit equal as long as it uses `+ - * /` and square roots. The functions below differ from Apple's maths library in the last bit for some inputs, never by more than 1 ULP except for `f64.tan` (3 ULP). Counts are of 200,000 inputs, measured by `daw/parity.sh maths`.

| Function | f32 | f64 |
|---|---:|---:|
| sin | 2,518 | 8,739 |
| cos | 2,653 | 8,814 |
| tan | 8,812 | 76,415 |
| tanh | 613 | 391 |
| exp | 55,576 | 1,089 |
| exp2 | 52,469 | 11,153 |
| ln | 3 | 6,223 |
| log10 | 0 | 518 |
| log2 | 0 | 492 |
| pow(10, x) | 1,180 | 529 |

A filter coefficient or a waveshaper that goes through one of them is a little different, and a feedback path carries the difference on. That is fine below the limit in [Parity](#parity-with-the-rust-code). No difference came from denormals.

Tests that compared with a literal within a tolerance keep the tolerance. Do not widen one: a ported test that only passes with a wider tolerance has found a bug.

## The audio thread

`process`, `reset` and `set_param` allocate nothing, take no lock and do no input or output.

- Allocate in `prepare`, with `Vec.filled(count, 0.0)`. Clear with `reset`.
- `testkit.Rig` compares `std.perf.heap_allocs()` before and after every `process` and `set_param`, so each test that renders sound also proves this. For other code put `@budget(max_heap_allocs: 0)` on a private wrapper in the test: it traps on the line that allocates.
- Hidden allocations are `.clone()` on a `Vec` or `str`, text interpolation, a list literal typed as `Vec`, `push` beyond the capacity, and `Box.new`.
- Data for the audio thread arrives by `try_recv` or `drain` on a channel. What it replaces goes back over another one and is freed on the UI thread.
- An index out of range, an overflow and a failed `requires` stop the program in release builds too. Clamp values from files and from the host before they become an index.

## Fast loops

With default settings every ported processor runs within 14 % of the Rust code or faster than it. These rules got them there.

**A shared helper gets its speed fixes in `dsp`, not in a second copy.** Look there before you write a loop, and when a helper is too slow for you, make that one faster and measure the processors that use it. Two jobs once tuned the decibels, `tanh` and the sine apart from each other, and the copies had to be measured and joined again.

The numbers are nanoseconds per frame on an Apple M6, before and after that change alone.

| Rule | Measured on | Before | After |
|---|---|---:|---:|
| Copy state that moves with every frame to locals before the loop, and back after it | synth | 23.8 | 15.1 |
| Take maths from `dsp`, not from `std` | `kit.voices` | 47.5 | 33.0 |
| Work a chunk of 32 frames at a time, one step for all of them before the next | delay, everything on | 46.7 | 24.7 |
| Ask once for a chunk whether a step can be left out | compressor under its threshold | 6.3 | 3.6 |
| Leave no call in the loop, not even on a path that never runs | compressor | 6.5 | 5.9 |
| Call a closure in one place only, and pass lengths as constants | soft clipper | 22.3 | 16.7 |
| Mark small helpers `@inline(always)`, and keep the chain of them short | allpass | 6.8 | 6.1 |
| Build with `--lto thin` | allpass | 5.4 | 4.0 |
| Do not read a small array as a whole right after writing its elements | band engine | 73.5 | 63.5 |
| Keep a list of the routes in use, and write each new value into its place at once. Hex FM looked at 36 routes per frame and copied two arrays right after writing them | Hex FM | 138.4 | 58.4 |
| Do not make one frame wait for the one before it | oversampler | 71.5 | 39.0 |
| Give loops slices, not a `Vec` inside a `mut` struct | pitch detector | 102.7 | 84.8 |
| Write wide sums with `std.simd` | oversampler | 39.5 | 31.8 |
| Look for a shorter algorithm before you tune the loop. Here `dsp.Cosine`, for signals that are even, with slices and `fma` | formant warp | 352.5 | 156.5 |

The codecs follow the same rules, and their output kept every bit. These numbers are milliseconds for a file of 33 seconds in stereo, so 1 ms is 0.7 ns per frame:

| Rule | Measured on | Before | After |
|---|---|---:|---:|
| Turn a filter around when each output waits for the one before it: add every new sample to the sums of the next outputs | FLAC predictor | 10.5 | 3.7 |
| Copy a bit reader to a local, and hand a function that is not inlined a second copy | FLAC codewords | 12.8 | 9.3 |
| The same, and add each codebook vector as two slices of one length | Vorbis residue | 8.2 | 6.5 |
| Work on each channel alone, and weave the channels together at the end | AAC file | 13.8 | 12.1 |
| Put all that the next lookup waits for into the table entry, here the number of sign bits | AAC file | 12.1 | 10.6 |
| Keep what the lines become in the codebook, not the numbers they are sent as, and make one loop of the window and the overlap | AAC file | 12.1 | 10.5 |

**Chunks.** A smoothed value, an envelope or an all-pass stage waits for the frame before. Sines, decibels and `tanh` do not. Put the steps in loops of their own over 32 frames, with arrays between them. With several pieces of maths in one loop the compiler runs out of registers and builds their 64-bit factors again in every frame, about 40 instructions for one `tanh`. Loops of their own took trisquash from 35 % behind Rust to 3 % and the phaser from 34 to 21 ns. `dsp` has the usual steps for an array or a block:

| Step | Function |
|---|---|
| Levels to decibels, decibels to gains | `dsp.levels_to_db`, `dsp.gains_to_lin` |
| Phases of low-frequency oscillators to sines | `dsp.sines`. Step the phases in one loop before it |
| The peak of a block | `dsp.loudest` |
| A delay line at one delay | `DelayLine.run`. For one frame, `DelayLine.delayed` does a push and a read with one look at the buffer |
| An all-pass stage | `Allpass.run` |

A feedback path can run in chunks too, as long as a chunk is no longer than the shortest delay in it. `Delay.render` does that.

[The kick](../daw/plugin/kick/voice.blood) is a short example of an instrument in chunks: one loop for the envelopes and the noise, one for the pitch, one for the phase, and one for the sine and `tanh`. That took it from 22.0 to 6.0 ns. Four things to know about voices:

- A voice can end within a chunk. Let the envelope loop count the frames that sound and the other loops stop there, or the phase and the noise run on where Rust's stand still.
- Keep the order within a frame. Where Rust lets an envelope fall and then reads it, a loop that stores it before it falls is one frame late. That put the drums at -72 dBFS, and no unit test noticed.
- `kit.fill_wave` writes a band-limited wave for an array of phases. Noise is not in it, because copies that share one generator have to draw from it frame by frame.
- A sequencer that starts notes between frames cuts the chunk: render up to the frame of the move, then make the move.

**Steps that can be off.** Run such a stage over the whole block and ask once whether it is on, as `stereo` does. A level under `dsp.quiet_below(threshold, knee)` needs no decibels at all, which took 48 % off the maximizer at rest. A slow path in a loop over frames makes it give up its registers, even when it never runs. If it cannot leave the loop, make it a call with `@inline(never)`.

**Maths.** `dsp.sin`, `sin_cos`, `tan`, `tanh`, `exp2`, `log2` and `pow` use a table and `std.f64.fma`. They stay within a few units in the last place of an `f64`, so nearly every `f32` made from one is the same as before: no null level in the parity report changed. Each names the range it takes. `dsp.db_to_lin` and `dsp.lin_to_db` work the same way. For `f32` there are `dsp.tanh_near`, `dsp.sine_near` and `dsp.sin_cos_near`, which give the `f32` of `std`. Nanoseconds per call in a loop, where the loop itself takes 0.55:

| | `std.f64` | Apple's library | `dsp` |
|---|---:|---:|---:|
| sin | 2.8 | 1.5 | 1.5 |
| tan | 7.0 | 2.3 | 1.8 |
| tanh | 8.5 | 2.4 | 1.2 |
| exp2 | 3.2 | 1.5 | 1.3 |
| pow | 8.0 | 4.5 | 2.4 |

`std.f64.fma` is one instruction. A multiplication and an addition are two, and the second waits for the first. It rounds once, so use it only where the result is rounded to an `f32` anyway.

**Calls.** `f32.max` and `f32.min` order NaNs and signed zeros, which takes three branches: 2.5 ns against 0.5 for `dsp.larger`. Use `dsp.louder(left, right)` for the level of a frame. `std.num.clamp` checks its bounds and calls a function when they are wrong. A call that never happens still costs, because the compiler keeps the registers free for it and loads every constant again in each frame. Write two compares. `f32.clamp` is fine.

**Inlining.** `@inline` is a hint. `@inline(always)` is a promise only for a function that the loop calls directly. The compiler gives all chains of such functions in one part of the program a common budget, and past it calls them without a word: the band engine made 24 calls of `Biquad.process` per frame although every function on the way was marked. So force the small functions at the bottom, and leave a big one that runs once per frame (`BandSplitter.split`) unmarked. Forcing everything made the soft clipper slower, 16.7 to 21.3 ns, because it used up the budget. Thin link-time optimisation inlines after that step and brought it back to 17.4, so `daw/parity.sh` builds with it and the app should too. Linux needs `ld.lld` for it. It is not free: `kit.voices` lost 6 %. `otool -tV target/parity` shows each call that is left, if the binary is built with `--symbols`.

**Waiting.** The processor hands a load the value of a write that has not reached the cache yet, but not when one load covers several writes, or a write and older memory. It then waits, and for how long depends on where the data happens to lie. `let heard = split` on a `[f32; 5]` that was filled one by one costs 10 ns. In the oversampler the newest sample was written alone and then loaded together with three older ones. The same program took from 32 to 113 ns, depending on the length of its command line. Now the first vector is made from the sample itself, and the time stays between 25 and 31 ns. When a number moves from run to run, look for this first.

A sum that needs the result of the last frame should not share a vector with one that does not: then no two frames can overlap. The compiler may put them in one by itself when two lines have the same shape. In the voice of the synth it packed both states of the filter and moved them in and out of the vector in every frame, 15.7 ns. Written as `fma(2.0, x, -y)`, which gives the same bits as `2.0 * x - y`, one state no longer looks like the other: 12.3 ns.

**Vectors.** The compiler does not reorder additions, and neither may you when the output has to be bit equal. Two sums that use the same factors can still run side by side in one vector, and so can the multiplications of one sum. A meter needs no equal bits, so `Meter.record` sums in four lanes: 0.7 ns less for every effect.

**Loops of their own can lose.** A filter with feedback waits for its own last frame, so a loop with nothing else in it leaves the processor idle. Rust makes a whole frame at a time and gets the oscillators or a second filter done meanwhile. Stack with two ladders was 24 % behind that way, Xenology with a ladder on two partials 19 %. With both ladders in one loop they are level and 5 % ahead: see `climb_two` in [Stack's filter](../daw/plugin/stack/filter.blood) and `run_ladders` in [Xenology's](../daw/plugin/xenology/filter.blood). The left and the right channel of one ladder fit in a `simd<f64, 2>`. The defaults did not show any of this, the `choices` cases did.

**Scratch arrays.** Clearing 1 KB in every control tick of 16 frames cost Xenology 6 of 45 ns. Make such arrays once for a block and hand them down.

**Straight saws.** A saw needs its smoothing only next to the wrap. Where a whole control tick lies clear of it, one test before the loop replaces two in every frame. A hyper saw is seven or nine such ramps: `ramp` in [Stack's voice](../daw/plugin/stack/voice.blood).

**Rows.** A step of a transform that indexes one long slice with `from + 2 * part + q` checks the range of every value, 16 times in a radix 4 step. Cut the slice into rows of the length of the loop first and hand them to a function that is always inlined. That took the noise reduction of `media.edit` from 26.6 to 19.9 ms on one thread, where Rust takes 20.9 on two.

**Lanes.** A transform that must keep its bits can still run in vectors: the same operations in the same order, four at a time. `codec-core/mdct` does so and went from 2.4 to 1.2 µs for 2048 samples. Passes with a stride read their turns from a table that lies in the order of use, and blocks of fixed size run four at once, one in each lane. Compare a hash of the output with the old one for every size.

Measure with `daw/parity.sh speed openstudio.delay kit.voices`. Both programs take turns of one second of audio, 12 each, and the fastest turn counts, so other work on the machine does little harm. Set `ROUNDS` for more turns. Defaults hide slow paths, so measure other settings as well: `openstudio.delay@high` plays a golden case, which is `default`, `low`, `high`, `mixed` or `moving`. Keep the program from before your change (`cp target/parity target/before`) and pass `BEFORE=target/before` to see both side by side. Measure each change alone. Forcing the helpers of the compressor inline looked right in the machine code and changed nothing.

`daw/parity.sh media-speed` measures the codecs. It writes its test files again each time, and the AAC file is not the same twice, so compare hashes on one file only.

| Decoding, 33 s of stereo | Rust, ms | Before | Blood | Blood / Rust |
|---|---:|---:|---:|---:|
| FLAC | 11.9 | 22.8 | 13.1 | 1.10 |
| Vorbis | 13.5 | 23.0 | 15.2 | 1.13 |
| AAC | 10.5 | 12.1 | 10.5 | 1.00 |

The AAC row is from a later and busier day than the others, the fastest of 180 decodes.

The last column is the slowest of the cases `low`, `high` and `mixed`, against Rust in the same case.

| Processor | Rust, ns per frame | Blood | Blood / Rust | Slowest other settings |
|---|---:|---:|---:|---|
| Atlas, four notes | 38.0 | 33.4 | 0.88 | 1.13, low |
| Bass Drum, struck | 9.2 | 6.0 | 0.65 | 0.94, low |
| Bellwood, four struck | 37.2 | 25.4 | 0.68 | 0.90, low |
| Chorus | 12.4 | 11.3 | 0.91 | 1.00, low |
| Compressor | 5.4 | 6.0 | 1.11 | 1.12, low |
| Convolver | 53.0 | 50.8 | 0.96 | 0.99, low |
| Crusher | 3.6 | 1.8 | 0.50 | 1.10, low |
| De-esser | 11.1 | 10.9 | 0.99 | 0.98, low |
| Delay | 5.2 | 2.8 | 0.54 | 1.04, low |
| Descant | 228.5 | 223.3 | 0.98 | 1.01, high |
| Distortion | 28.0 | 24.5 | 0.87 | 1.08, mixed |
| Doubler | 11.3 | 10.5 | 0.94 | 0.93, low |
| Drawbar, four notes | 63.1 | 41.8 | 0.66 | 0.66, mixed |
| Drum Pads, four struck | 13.1 | 10.7 | 0.82 | 0.54, low |
| Drum Synth, four struck | 22.9 | 21.0 | 0.92 | 0.93, low |
| Ducker | 6.5 | 2.9 | 0.45 | 1.06, high |
| Dust Deck | 40.8 | 39.2 | 0.96 | 1.02, mixed |
| Equalizer | 24.1 | 10.0 | 0.42 | 0.91, high |
| Filament | 121.1 | 85.2 | 0.70 | 0.83, low |
| Filter | 8.7 | 5.6 | 0.64 | 0.79, mixed |
| Flanger | 7.2 | 7.3 | 1.02 | 1.13, low |
| Floorline | 37.9 | 35.2 | 0.93 | 0.88, low |
| FM, four notes | 25.0 | 19.9 | 0.80 | 0.79, mixed |
| Formant Shifter | 21.0 | 23.9 | 1.14 | 1.05, high |
| Gate | 3.1 | 2.9 | 0.92 | 0.87, low |
| Grain Cloud, four notes | 85.7 | 45.2 | 0.53 | 1.05, mixed |
| Grain Haze, four notes | 24.9 | 12.8 | 0.52 | 0.91, high |
| Grit | 22.1 | 20.2 | 0.91 | 0.87, mixed |
| Hex FM, four notes | 117.1 | 58.4 | 0.50 | 0.75, high |
| Limiter | 5.8 | 5.7 | 0.98 | 1.02, mixed |
| Loop Slicer, four slices | 13.3 | 11.4 | 0.86 | 1.12, mixed |
| Maximizer | 46.8 | 42.7 | 0.91 | 0.99, high |
| Multiband | 47.0 | 41.8 | 0.89 | 1.08, mixed |
| Phaser | 23.2 | 21.2 | 0.91 | 1.10, low |
| Pitch Corrector | 181.1 | 190.7 | 1.05 | 1.11, mixed |
| Pitch Shifter | 9.9 | 7.2 | 0.72 | 1.05, high |
| Plate | 31.6 | 26.1 | 0.83 | 0.86, high |
| Prism, four notes | 117.8 | 62.9 | 0.53 | 0.92, high |
| Reelcut | 14.9 | 10.4 | 0.70 | 0.74, high |
| Reverb | 25.7 | 20.6 | 0.80 | 1.11, mixed |
| Rotary | 28.6 | 19.6 | 0.68 | 0.79, low |
| Sampler, four struck | 12.1 | 13.2 | 1.09 | 1.00, high |
| Shift | 9.3 | 10.0 | 1.07 | 0.98, mixed |
| Shimmer | 66.8 | 66.4 | 0.99 | 0.92, high |
| Slackline | 18.3 | 4.7 | 0.26 | 0.27, high |
| Soft Clipper | 18.8 | 16.2 | 0.86 | 1.15, mixed |
| Spectrum, Visualizer | 3.1 | 2.0 | 0.63 | 0.63, high |
| Spring | 154.4 | 155.4 | 1.01 | 1.01, low |
| Stack, four notes | 140.9 | 128.4 | 0.91 | 0.79, mixed |
| Step Bass | 27.6 | 24.6 | 0.89 | 0.91, mixed |
| Stereo | 1.7 | 0.9 | 0.51 | 0.75, high |
| Strand, four struck | 36.5 | 23.1 | 0.63 | 0.80, low |
| Synth, four notes | 12.5 | 11.9 | 0.96 | 0.96, low |
| Tape | 35.0 | 23.9 | 0.68 | 0.70, low |
| Thump, struck | 12.7 | 10.2 | 0.80 | 1.14, low |
| Tideline | 10.9 | 2.1 | 0.19 | 0.62, eight bands that all move |
| Tines, four struck | 95.5 | 75.9 | 0.79 | 0.81, high |
| Transient | 10.0 | 9.1 | 0.91 | 0.90, low |
| Tremolo | 7.3 | 5.2 | 0.70 | 0.88, low |
| Tri Osc, four notes | 57.2 | 60.8 | 1.06 | 0.88, low |
| Trisquash | 32.1 | 32.6 | 1.02 | 1.00, low |
| Tuner | 23.4 | 22.0 | 0.94 | 0.94, low |
| Undertow | 36.5 | 33.8 | 0.92 | 1.07, mixed |
| Vocal Rider | 4.9 | 5.6 | 1.13 | 1.13, low |
| Vocoder | 66.2 | 52.4 | 0.79 | 0.81, low |
| Waveshaper | 23.8 | 23.8 | 1.00 | 1.02, low |
| Wavetable, four notes | 38.6 | 40.9 | 1.06 | 0.89, high |
| Weave | 2.7 | 1.3 | 0.47 | 0.62, a chain of several nodes |
| Weave Synth, four notes | 15.9 | 13.8 | 0.87 | 0.84, a chain of several nodes |
| Xenology, four notes | 41.2 | 39.4 | 0.96 | 0.91, high |

The cases `choices-0` to `choices-9` of Atlas, Stack and Xenology, which turn every choice, are between 0.64 and 1.02. Wavetable at its defaults came out between 1.06 and 1.12 in repeated runs.

The convolver was up to 26 % behind with its shortest space, because `dsp.Fft` counts in `f64` and Rust's `realfft` in `f32`. `dsp.RealFft` does the operations of `realfft` in the same order, forward and back, so it is as fast and the output has the same bits. With one call per pass on slices, in place of a method for each vector, it takes 1.6 µs there and back for 1,024 samples instead of 2.1. Take it for `f32` audio. `Fft` stays for sums whose parts nearly cancel, such as Tideline in linear phase, which would lose 3 dB of its null test.

What the compressor is behind has no single cause. Taking out one part at a time saved 1.9 ns for the logarithm, 1.6 ns for the power of ten, 1.5 ns for the curve and 0.9 ns for the envelope.

| Piece of the kit | Rust | Blood | Blood / Rust |
|---|---:|---:|---:|
| `allpass` | 4.2 | 4.3 | 1.01 |
| `band-engine` | 54.5 | 59.1 | 1.09 |
| `band-engine-keyed` | 88.4 | 85.4 | 0.97 |
| `band-splitter` | 42.4 | 42.0 | 0.99 |
| `biquads` | 8.5 | 8.1 | 0.95 |
| `fast-maths` | 4.4 | 2.6 | 0.60 |
| `follower` | 2.6 | 2.9 | 1.10 |
| `formant` | 133.7 | 144.6 | 1.08 |
| `formant-adaptive` | 149.2 | 154.0 | 1.03 |
| `formant-tilted` | 125.7 | 138.1 | 1.10 |
| `libm-maths` | 5.2 | 10.2 | 1.97 |
| `oscillators` | 7.8 | 7.9 | 1.01 |
| `oversampler` | 29.1 | 25.0 | 0.86 |
| `peak-limiter` | 5.2 | 5.7 | 1.08 |
| `pitch-detector` | 85.4 | 85.3 | 1.00 |
| `spectrum` | 0.33 | 0.44 | 1.33 |
| `tap-shifter` | 13.1 | 10.8 | 0.83 |
| `voices` | 30.7 | 31.2 | 1.01 |

`libm-maths` calls the functions of `std` on purpose, for tests. `spectrum` runs on the UI thread, once per picture, and plans its transform each time.

### What only the compiler can fix

Seen with Blood 0.0.26. The compiler already runs `clang -O3` for the same processor as Rust, so flags and the CPU target are not the reason: `--opt 3` and `BLOOD_CPU=native` changed nothing.

1. `@inline(always)` is dropped without a warning once the chains below depth one exceed 768 weighted operations in a part of the program (`DIRECT_SHARD_AI_CHAIN_MAX_WOPS`). A small program never gets there. To see it, build with `--emit ir` and look for a `declare` of a function that is marked:

   ```sh
   blood build parity.main --release --emit ir -o target/ir
   grep -h '^declare.*blood$dsp_dsp' target/ir/*.ll
   ```

2. A closure that an inlined function calls in two places is refused with `block_expand`, and without `@inline` it is called through a pointer:

   ```blood
   @inline
   fn twice(x: f32, shape: f32 -> f32) -> f32 { shape(x) + shape(-x) }
   ```

3. `std.f64.tan`, `tanh`, `exp2`, `pow` and `sin` take between 1.8 and 3.5 times as long as Apple's, see the table above. Minimal case: `for n in 0..1000u64 { sum += (n.to_f64() * 0.0015).tanh() }`.

4. `f32.max` in a loop is five times slower than a compare: `for x in samples { most = most.max(x) }` takes 2.5 ns per sample, `if x > most { most = x }` 0.5.

5. A mutable part of a slice cannot get a name. `let out = left[0..n]` and then `out[i] = 0.0` is refused with `cannot_mutate_immutable_borrow`, so a loop with a known length has to become a function that takes `mut left[0..n]`.

### Whole songs

`daw/parity.sh engine-speed` renders the songs of the `engine` part in callbacks of 64 frames, which last 1,333 µs. Each callback counts at its fastest of three runs. The table has the lower of two such measurements, taken in turns on an Apple Silicon Mac that other work kept busy. The callback columns are Rust / Blood in µs.

| Song | Rust, ms | Blood, ms | Change | Median | 99th percentile | Longest |
|---|---:|---:|---:|---:|---:|---:|
| plain | 17.9 | 19.1 | +7% | 3.0 / 3.2 | 3.6 / 3.8 | 11.5 / 10.1 |
| tempo | 18.1 | 19.4 | +7% | 3.0 / 3.3 | 3.8 / 4.0 | 11.2 / 10.0 |
| automation | 25.8 | 26.4 | +2% | 4.3 / 4.4 | 7.9 / 9.2 | 12.0 / 11.9 |
| clips | 18.9 | 20.0 | +6% | 3.2 / 3.3 | 3.9 / 4.3 | 11.2 / 10.2 |
| glides | 19.5 | 21.0 | +8% | 3.3 / 3.6 | 3.8 / 4.2 | 11.5 / 9.8 |
| voices | 21.3 | 22.8 | +7% | 3.7 / 3.9 | 4.4 / 4.7 | 11.7 / 9.8 |
| routing | 35.1 | 34.9 | -1% | 5.8 / 5.8 | 6.7 / 6.5 | 17.0 / 14.5 |
| latency | 45.3 | 50.3 | +11% | 7.5 / 8.4 | 8.5 / 9.1 | 18.5 / 17.5 |
| transport | 17.8 | 19.1 | +7% | 3.0 / 3.2 | 3.6 / 3.9 | 31.5 / 9.8 |
| controllers | 20.4 | 21.8 | +7% | 3.4 / 3.6 | 4.1 / 4.3 | 12.1 / 10.6 |
| launch | 22.1 | 23.7 | +7% | 3.8 / 4.0 | 4.8 / 5.0 | 12.6 / 10.8 |
| live | 13.8 | 14.7 | +7% | 2.1 / 2.3 | 3.7 / 4.0 | 32.3 / 9.8 |
| night-drive | 1556.8 | 1543.6 | -1% | 24.3 / 23.7 | 30.9 / 33.4 | 43.7 / 47.5 |
| black-ice | 6654.5 | 4517.6 | -32% | 67.6 / 45.7 | 72.8 / 50.9 | 104.1 / 72.0 |

The two demos were measured later than the rest, with the instruments and effects of B2, B3, B10 and B13 in them. `automation` is more than 15% behind in its 99th percentile, because those callbacks are cut where a curve is read again, and each part costs a little more than in Rust.

The longest callback of `black-ice` was its second, at 242 µs where the ones after it took 75. By then the interface thread has sent the bigger pool of delay lines that the latency of the soft clippers needs, and the callback moved the history of every line into it frame by frame, with two divisions for each. The empty pages of the new pool were also touched for the first time there. The history now moves in slices and the interface thread touches the pages, which left 97 µs.

What brought the engine from 20% behind to this:

- Remember the result of the pan law beside the pan. A sine and a cosine for each strip and voice were worked out again at each step of a volume curve.
- When one gain moves, set the target of that gain, not of every strip.
- Keep the end of the used part of a pool. Every loop over the voices went through all 128 slots, mostly empty ones.
- Write a log into the snapshot of the state only when it has changed.

### Opening and compiling a project

`daw/parity.sh compile-speed`, the fastest of many runs, taken in turns on a busy Apple Silicon Mac. Compiling is what the UI thread does after every edit.

| Project | Load, Rust ms | Blood ms | Compile, Rust µs | Blood µs |
|---|---:|---:|---:|---:|
| 5,000 notes in 50 patterns | 1.05 | 0.94 | 48 | 33 |
| 4,000 audio clips, half of them stretched | 1.23 | 1.24 | 291 | 317 |
| Eight envelopes of 1,000 points, 100 clips each | 0.94 | 1.06 | 22 | 18 |
| `night-drive` | 0.20 | 0.15 | 4.6 | 5.4 |

The same command times an edit on its way to the engine in the project with 5,000 notes: a new channel volume with its undo step, the processors, the new song, the queue, and a callback of 64 frames that takes the song. Rust needs 55 µs and Blood 48 µs, the fastest of three runs each. The Rust side leaves out what gpui adds in the app. The Blood side is all the app does, `Studio.change` and `Rig.serve`.

The same command times presets and MIDI files, in ms:

| Work | Rust | Blood |
|---|---:|---:|
| Read all 543 factory presets | 8.4 | 9.4 |
| List the presets of the Wavetable again, with the files known | 1.76 | 1.38 |
| Write `night-drive` as a MIDI file, 50 times | 1.52 | 1.35 |
| Read that file, 50 times | 1.78 | 1.74 |

The JSON reader took 40 % more than Rust until it skipped the white space before a token once instead of up to three times. Compiling audio clips includes `SoundBank.load`. A lane keeps the points of each envelope once, and its clips name them by their place. Before that every clip had a copy, 19 MB in the project with envelopes, and compiling it took 221 µs.

`daw/parity.sh flp-speed` imports an FL Studio project of 400,000 notes, measured the same way: Rust takes 36.9 ms, Blood 29.1 ms, 21 % less.

## Tests

Port every test one for one, with the same name as a sentence: `fn keeps_the_order()` becomes `test "keeps the order"`. A test that cannot be ported yet is named in the comment at the top of the test file, with the reason. Never write a test that passes without checking anything.

Rust helpers map to `testkit`: `noise`, `sine`, `sweep`, `hits`, `rms`, `peak`, `level_at`, and `Rig` for a prepared processor:

```blood
test "output never passes the threshold" {
    let rig = testkit.Rig.new(new(), params())
    rig.set(THRESHOLD, -6.0)
    let output = rig.mono(testkit.noise(1.0, 48_000, 5))
    assert testkit.peak(output) <= std.f32.pow(10.0, -6.0 / 20.0)
}
```

## Parity with the Rust code

`daw/parity.sh` builds a Rust example (`crates/project/examples/goldens`), lets it write golden data to `target/goldens`, and has `daw/parity` reproduce the data. These goldens are never committed. The script fails when anything ported differs too much.

`daw/parity.sh frozen` needs no Rust. It holds the port against a small set of the same answers, which is committed, and wants everything bit equal. A change of sound or behaviour that is meant also needs `daw/parity.sh record PART`. See [without-rust.md](without-rust.md#frozen-answers).

| Part | What it compares | Accepted |
|---|---|---|
| `audio` | 71 processors with five settings each: defaults, everything low, everything high, a mix, and parameters that move while notes play. A processor with a sidechain input is also played with a key, and the settings of old projects from Rust's `legacy_tests.rs` are cases too. `keyed-wired` plays a chain with several nodes on the two Weave processors. 24,000 frames | null test at or below -120 dBFS |
| `kit` | 18 pieces that families share, such as the oscillators, the crossover or the pitch detector, called without a processor around them | the same |
| `maths` | the functions in the table above | reports only |
| `engine` | 15 whole songs with everything the engine reports: 12 made up for one feature each, and the demos of `assets/demo`, one of them with swing. Callbacks of 700 frames | null test at or below -120 dBFS, and no heap allocation while it plays |
| `compile` | 24 projects as the song the engine plays: the demos, all format versions, twelve after hundreds of random edits and six with every kind of clip, controller and launch slot. Rust compiles the same files | every field the same, stretched sounds within -138 dBFS, and the first ten seconds, or all of `night-drive`, within -117 dBFS, one song within -105 |
| `project` | five `.osp` files of versions 1 to 4, loaded and saved again, and 3,092 damaged copies of them: cut short, one byte changed, one number replaced. Those that load are compiled too | the same bytes, and the same files refused |
| `edits` | 4,500 random edits of three projects: the inverse, the project after the edit, the project after the undo, and the message when an edit is refused | no difference |
| `files` | 400 settings files, six templates, 543 factory presets and 600 damaged copies, the preset lists of 71 processors with favourites, 59 exported MIDI files, 600 random and 1,500 damaged ones read, 200 score logs, 2,000 turns of a linked knob, and two packages. Each side unpacks the packages of the other | the same bytes and messages. Only the compressed size of the project in a package may differ |
| `media` | decoding ten files at 44.1 and 48 kHz, four stretches, 17 edits, loudness, the pitch of a voice with its notes, edits and rendering, a search in 10,000 files, a peak file and the library lists | see below |
| `flp` | 26 FL Studio projects that the goldens build after the Rust tests, and 7,384 damaged copies of them: cut short, bytes changed, pieces taken from elsewhere, extreme numbers. Each is imported and saved | the same `.osp` bytes, warnings and missing samples, and the same files refused |
| `presets` | 543 factory presets with name, folder, tags, every parameter and the state blob, the browser list of 71 processors, 200 searches, 1,350 rankings of sounds, 255 effect chains, and 568 randomized states | the same bits. Randomized values may differ by 1e-15 |
| `preset-sound` | every factory preset played for half a second | finite, not silent, no clipping that Rust does not have, peak and loudness within 0.1 dB |
| `compose` | 31,770 calls: every generator with 60 seeds, 16 genres and none, and random requests, some of them refused | the same notes, reports and messages |
| `analysis` | 156 samples and five odd files through every function, six songs, 8,000 paths and names for the class, 27 pictures, and a cache folder that Rust filled | see below |
| `control` | the JSON Schemas of commands, requests and responses, 16,570 request lines and 8,000 response lines, half of them damaged, and 270 samples of errors. Then 6,000 random scripts with about 23,700 commands on four projects: a new one, one with something of every kind, `night-drive` and `black-ice`. A twelfth of them run as one batch. | the same schemas as JSON, the same bytes written back, the same answers and messages, and the same bytes of the project after each command and after its undo. Randomized values may differ in the last bit, and for a file that is no sound each side has the words of its own decoder |
| `session` | 14 sessions without a window with 1,971 requests, of which 583 are refused: the demos, every kind of processor, renders in all formats, stems, bounces, isolation, resampling, templates, presets, packages, MIDI and FL Studio files, and four stories of random chops, transcriptions, audio edits and pitch edits. Also the project after each request and the 513 files they leave. | the same answers, messages and projects byte for byte. Measured numbers may differ by 1e-5, a 16-bit file by one step, other sounds by -120 dBFS, and MP3 and Ogg files by a power of -40 dBFS, because the encoders are other programs |
| `live` | 563 requests through the socket of the app without a window: every kind of command, the panels and the focus, transport, undo, renders, bounces, presets, files, and broken lines. The Rust answers come from a test of the app, `control_server::parity`. | the same answers byte for byte. Measured levels may differ by 1e-5. The theme "System" is left out, because the Rust test runs on a light system |

Results so far:

| Processor | Null test, worst case |
|---|---|
| Atlas | bit equal in 14 of 16 cases, else at most -152.3 dBFS, from the `f32` functions in its effects |
| Chorus | -98.4 dBFS, from `sinf` in the low-frequency oscillator |
| Bellwood | -216.7 dBFS, from `sin`, `cos` and `pow` in 64 bits |
| Compressor | -144.5 dBFS, from `pow(10, x)` |
| Convolver | bit equal |
| Crusher | bit equal |
| De-esser | -144.5 dBFS, from `pow(10, x)` |
| Delay | bit equal, except one old project at -93.7 dBFS |
| Descant | -77.4 dBFS at a peak of 22, from the `f32` transform of `realfft` in the formant warp |
| Distortion | -121.6 dBFS, from `tanh` |
| Doubler | -96.4 dBFS, from `sinf` in the low-frequency oscillators |
| Drawbar | bit equal, except one frame at -180.6 dBFS |
| Ducker | -162.6 dBFS, from `powf` in the curve |
| Dust Deck | -98.2 dBFS at a peak of 3.6, from `sinf` in the wow, which moves the read position, and `tanhf` |
| Equalizer | bit equal |
| Filament | -138.5 dBFS, from the `f32` transform of `realfft`; `dsp.Fft` counts in `f64` |
| Filter | -138.2 dBFS, from `sinf`, `exp2f`, `powf` and `tanhf` |
| Flanger | -86.5 dBFS, from `sinf`, repeated by the feedback |
| Floorline | -120.4 dBFS, from `tanhf` |
| Formant Shifter | -52.7 dBFS, from the same transform |
| Gate | bit equal |
| Grit | -115.6 dBFS, from `tanh` |
| Limiter | bit equal |
| Maximizer | -135.0 dBFS, from `pow(10, x)` |
| Multiband | -138.5 dBFS, from `pow(10, x)` |
| Phaser | -102.5 dBFS, from `sinf`, repeated by the feedback |
| Drum Pads | bit equal |
| Drum Synth | bit equal |
| Bass Drum | bit equal |
| FM | -150.5 dBFS, from `dsp.sin` |
| Grain Cloud | bit equal |
| Grain Haze | bit equal |
| Hex FM | bit equal or at -174.6 dBFS, except with everything moving: -18.4 dBFS, see below |
| Loop Slicer | bit equal, except where a slice goes through the formant warp: -102.0 dBFS |
| Pitch Corrector | -75.9 dBFS, from the same transform |
| Pitch Shifter | bit equal, except where it keeps the formants: -88.6 dBFS, from the same transform |
| Plate | bit equal |
| Prism | -156.5 dBFS, -135.9 with mixed settings, from `dsp.sin` and `dsp.exp2`; with everything moving -108.1 dBFS, from `sinf` in the chorus, flanger and phaser of its rack |
| Reelcut | bit equal |
| Reverb | -134.3 dBFS, from `sin_cos` and `tanh` |
| Rotary | -126.4 dBFS, from `tanhf` and `powf` |
| Sampler | bit equal |
| Shift | bit equal at rest, -77.4 dBFS with everything moving, 23 samples, from `powf`, `exp2f` and `cosf` |
| Shimmer | -124.8 dBFS, from `tanh` |
| Slackline | bit equal |
| Soft Clipper | -126.4 dBFS, from `tanh` |
| Spectrum, Visualizer | bit equal |
| Spring | bit equal |
| Stereo | -114.4 dBFS at a peak of 24.3, one step of an `f32` there, from `sinf` and `pow(10, x)` |
| Stack | bit equal, or at most -154.6 dBFS, without its effects. With them -104.9 dBFS, from `sinf` and `tanhf` in the chorus, flanger and phaser |
| Step Bass | bit equal |
| Strand | bit equal, except the quiet notes at the highest settings: -119.8 dBFS |
| Synth | bit equal |
| Tape | -102.4 dBFS at a peak of 25.2, from `tanh` and `sinf` |
| Thump | bit equal |
| Tideline | bit equal in natural phase, -162.6 dBFS while it moves, from `sin_cos` and `pow(10, x)`; in linear phase -79.5 dBFS at a peak of 48.8, from the `f32` transform of `realfft` |
| Tines | -162.6 dBFS, from `kit.Fast.tanh`, a polynomial in Rust and a table in Blood |
| Transient | -126.4 dBFS, from `pow(10, x)` |
| Tremolo | bit equal |
| Tri Osc | bit equal |
| Trisquash | -72.2 dBFS at a peak of 3266, one step of an `f32` there, from `log10` and `pow(10, x)` |
| Tuner | bit equal |
| Undertow | bit equal at rest, -105.3 dBFS with everything moving, from `sin` and `tanh` |
| Vocal Rider | -126.4 dBFS, from `log10f` and `powf` |
| Vocoder | bit equal, except four samples at -126.4 dBFS, from `powf` |
| Waveshaper | bit equal |
| Wavetable | bit equal in 11 of 14 cases, else at most -177.1 dBFS, from 64-bit functions: with the formula of `dsp.exp2` in Rust the level moves |
| Weave, Weave Synth | bit equal, a chain of several nodes -144.5 dBFS, from `log10f` and `pow(10, x)` in the compressor node |
| Xenology | -141.2 dBFS without its effects. With them -116.9 dBFS, from the same functions as Stack |

All 24 compiled songs have the same fields, and the same time in seconds at 17 places of each. Their processors are the ones both sides have. `night-drive` is opened, decoded, compiled and played by the Blood code alone, all 83 seconds of it, and stays at -121.0 dBFS. With the maths library of the demos below the stretched sounds are bit equal and the worst song goes from -105.7 to -128.9 dBFS. The other songs take the samples as Rust decoded them: the two resamplers differ by -120 dBFS, and in one sample that moves the splice of a time stretch. The tempos of these projects are whole numbers, because of the numbers of 17 digits below.

All five project files come out byte for byte equal, and all 4,500 edits agree. Of the damaged copies 20 differ on purpose: a number too large for an `f32` field, such as a panel 1e300 wide. Rust reads it as infinity and saves `null`. The Blood code refuses the file. The report counts them apart.

Five kinds of edit are not in the random list: the three of take groups, the panel layout and pitch edits. Only the ported unit tests cover them. Edits travel as JSON, so a new one needs no code on the Blood side: add it to `crates/project/examples/goldens/edits.rs`.

Aim for bit equality. When a case is not equal, find the first frame that differs and the function behind it before you accept it. Accepted reasons are the maths functions above. A wrong order of operations, a missed `f32` rounding or an event one frame late are not.

With `realfft` planned in `f64` in the Rust code Filament is bit equal, and so is the filter with its four functions rounded from 64 bits. The seven families of B13 are bit equal in every case with `sinf`, `cosf`, `tanhf`, `powf`, `exp2f` and `log10f` rounded that way.

Bellwood, Drawbar and Tines call their functions in 64 bits, so a difference only shows where an `f32` rounds the other way. With Blood's answers for `sin`, `cos` and `pow` fed into the Rust program, Bellwood is bit equal in all but one frame of `mixed`, at -307.1 dBFS. With the library's `tanh` in Rust's `Fast`, Tines falls to -270.9 dBFS. Drawbar keeps its one frame in both tests. With its output magnified by 2^24, everything else agrees but for that sample and the one after it, and a drift of 1e-14 with faint settings: a sample rounds the other way on its way into a delay line of `f32`.

The kit is bit equal in 11 of its 18 pieces. The follower, the spectrum and the band engine stay below -130 dBFS.

57 cases miss the limit and are listed as exceptions with a limit of their own, in `EXCEPTIONS` of `audio_report.blood` and `KIT_EXCEPTIONS` of `kit_report.blood`. An exception needs proof that the Rust code is as sensitive as the difference: move an input of the Rust function by one ULP and measure how far its output moves, or give the Rust code Blood's function and show that the difference is gone.

- The delay with every parameter set reads its line at an `f32` position. Apple's `sinf` is 0.51 ULP off at one frame, which moves the position by one step for one sample.
- Ten cases of the chorus, the flanger and the phaser follow the sine of `dsp.Lfo`. Apple's `sinf` does not return the nearest `f32` for one input in 75, and is up to 0.56 ULP off. Blood's stays within 0.51. The sine moves the read position or the notches by a step, and feedback repeats it. With Blood's sine written into Rust's `Lfo::sine`, all 15 cases of the three are bit equal.
- Nine cases of the doubler, grit, stereo, tape and trisquash miss it through `sinf`, `cosf`, `tanhf`, `powf` and `log10f`. With each of them worked out in 64 bits and rounded to `f32` in the Rust code, every case of the nine effects of B12 is bit equal. Several of these cases are loud besides: the limit is absolute, and one step of an `f32` at 3266 is already -72 dBFS.
- Prism with everything moving reaches -108.1 dBFS, because its rack runs those three effects. With `sin`, `tanh`, `powf` and `log10` of the Rust effects rounded from 64 bits it is at -134.1 dBFS.
- The Dust Deck with everything high (-98.2 dBFS) and moving (-119.4 dBFS) reads its tape at an `f32` position that `sinf` moves, and `tanhf` follows. With both rounded from 64 bits in the Rust code the two cases are bit equal.
- The undertow with everything high (-116.0 dBFS) and moving (-105.3 dBFS) reads its line at an `f32` position too, and its drive and gain lift the difference. In a scratch copy, a table with Apple's `sinf` and `tanhf` answers replaced the 2 % of calls that differ. The first case is then bit equal and the second at -144.5 dBFS. Such a table is proof as well. Use Apple's joined `__sincosf_stret` for `sin_cos`: optimised Rust calls it, and it does not always agree with `sinf` and `cosf`.
- Tideline in linear phase reaches -108.1 dBFS with everything high and -79.5 dBFS with mixed settings, where the output peaks at 12.8 and 48.8. Rust's transform counts in `f32`. With `RealFftPlanner<f64>` in the Rust code, Rust's own output moves by -108.4 and -79.3 dBFS. The Blood output is nearer to that one: -114.4 and -100.0 dBFS.
- The three formant pieces reach -68.6, -49.7 and -64.5 dBFS. One ULP on their input moves Rust's own output by -67.9, -37.6 and -69.9 dBFS. Expect the same from the processors built on `dsp.FormantWarp`.
- Twelve cases of the formant shifter, the pitch corrector, the pitch shifter and Descant go through that warp and reach between -52.7 and -116.0 dBFS. The proof is a Rust build whose warp plans `realfft` in `f64` and rounds where the Blood code does, run with the library described under the songs below. Of the 20 cases of the four, 12 are then bit equal, 7 are below -270 dBFS, and the formant shifter with everything high is at -144.5. Against the unchanged Rust code a listener has nothing to hear either: the pitch, read every 50 ms, moves by at most 0.04 cents, no octave band by more than 0.015 dB and the loudness by at most 0.014 dB.
- Three cases of Shift reach -82.4, -98.6 and -77.4 dBFS. `powf`, `exp2f` and `cosf` draw its shapes, and a shape is a read position. With that library loaded all six cases are bit equal.
- Three slicer cases go through that warp and reach -115.4, -102.0 and -118.2 dBFS. One step on every sample of the loop moves Rust's own output by -109.2, -100.0 and -114.9 dBFS.
- Four `choices` cases of Stack (-104.9 to -118.3 dBFS) and three of Xenology (-116.9 to -118.1 dBFS) turn on the chorus, flanger, phaser and delay that both contain. With the library described below, which rounds Apple's `f32` functions from 64 bits, every case of the two is bit equal, and every case of Atlas.
- Hex FM with everything moving reaches -18.4 dBFS. Six operators modulate each other and themselves, which is chaotic: a step in the last bit grows until the two renderings only share their character. With the functions of `std.f64`, 27,025 of 595,372 calls of `exp2`, `sin` and `tan` differ from Apple's. With Apple's answers fed in from a table the case is bit equal, so the code is the same and only the maths library differs.
- Strand with faint notes at the highest settings reaches -119.8 dBFS through its feedback. The same table, for 17 calls of `exp2` and 63 of `hypot`, makes it bit equal.

The songs of the `engine` part:

| Song | Null test | Cause |
|---|---|---|
| plain, tempo, automation, glides, voices, controllers, launch, live | bit equal | |
| clips, latency, routing | -150.5 dBFS | `sinf` and `cosf` in the fades, `tanhf` and `powf` in the effects |
| transport | -144.5 dBFS | the 64-bit sine of the metronome |
| night-drive, with and without swing | -122.9 dBFS | the instruments and effects |
| black-ice | -121.0 dBFS | the instruments and effects |

No song needs an exception. The proof that the maths functions are the cause is a small library that was loaded into the Rust program and answers `sinf`, `cosf`, `tanhf`, `expf`, `powf` and the `f32` logarithms with the 64-bit result, rounded. With it black-ice is at -127.6 dBFS and night-drive at -127.8. Latency and routing become bit equal. macOS loads such a library through `DYLD_INSERT_LIBRARIES` and an `__interpose` section, and the Rust code needs no change for it.

The `export` part writes two of the songs in 12 ways each: every format and bit depth, a range, a wrapped tail, both kinds of normalising. `tempo` gives the same bytes in every WAV, and FLAC and Ogg decode to the same samples. `latency` differs where the song itself does: -150.5 dBFS in float, -138.5 in 24 bits, -141.0 normalised, nothing in 16 bits. MP3 differs by -25.2 dBFS because Rust uses another encoder, and Ogg by up to -57.9 dBFS, where a small step in the input changes what the encoder decides. FLAC files never have the same bytes, because the two encoders pack the samples in other ways.

In the demos, an instrument that is not ported plays as the synth and an effect that is not ported is left out. When you port a processor, add its id to `PORTED` in `crates/project/examples/goldens/engine.rs`. Compiled songs have no freezing: a frozen channel is an audio clip, which `clips` covers.

The media report asks for equal bits and names a limit where the maths does not allow that:

| Part | Limit | Worst case |
|---|---|---|
| WAV, AIFF, CAF, FLAC and Apple Lossless at their own rate, peaks, most edits | bit equal | bit equal |
| Stretching, fades, gains in dB, the tuned voice | -140 dBFS, one step of an `f32` from `sin`, `cos` and `pow` | -144.5 dBFS |
| Noise reduction, splitting tones from hits | -130 dBFS, a Fourier transform with another order of sums | -135.0 dBFS |
| Decoding at another rate | -120 dBFS, a filter and transform of its own in place of rubato | -123.7 dBFS |
| MP3, Vorbis and AAC | -115 dBFS, transforms of their own | -120.4 dBFS |

The pitch track, the notes, the loudness and the search results are equal. A peak file and the library lists have the same bytes.

The analysis report asks for the same tempo, key, notes, slice points and class everywhere, and gets them. Numbers with a fraction may differ by the limit, taken against the larger of the number and 1:

| Part | Limit | Worst case |
|---|---|---|
| Loop tempo, slices, beat grids, melodies, classes, note names | none | bit equal |
| Files, root pitch, segments, chord notes, drum hits | 1e-4 | 2.6e-7 |
| Loudness map | 1e-4 | 9.1e-6 |
| Songs | 1e-4, and the tempo reads the same with two decimals | 3.1e-5 |
| Bends of a melody | 0.03 semitones | 0.023 semitones, 7 of 23,761 numbers differ |
| Pictures | 0.1 % of the color parts | 138 of 50,054,112, each by 1 of 255 |
| Cache entries | the same bytes, readable by both | the same bytes |

The Fourier transform, `dsp.RealFft`, is bit equal to `realfft`. The fractions differ because Apple's `cosf` rounds about 1 % of the values of the Hann window the other way. The bends come from `media.pitch`, which correlates in `f32` where Rust uses `f64`. In three drum sounds, which hold no voice, two lags fit equally well and the other one wins. With the correlation summed in `f64` all bends are bit equal, but the report then takes seven times as long.

Rust picks any of several chord loops that cover a song equally well, so its answer changes from run to run. The goldens mark those songs (4 of 24), and the report does not compare their loop.

`daw/parity.sh analysis-speed` compares release builds. Milliseconds for the fastest of at least five passes, the lower of two runs:

| Work | Rust | Blood | Change |
|---|---:|---:|---:|
| Decode a song of 36 bars | 17.3 | 17.8 | +3 % |
| Analyze it, from the file | 407 | 402 | -1 % |
| Analyze it as a sample | 288 | 210 | -27 % |
| Notes / chords / drum hits | 81 / 44.3 / 35.1 | 51 / 41.8 / 24.9 | -37 / -6 / -29 % |
| Loudness map | 201 | 122 | -39 % |
| Draw a picture | 73.3 | 76.3 | +4 % |
| Encode it as PNG | 12.4 | 1.9 | -84 % |
| Scan a folder | 246 | 144 | -42 % |
| Scan it again, from the cache | 1.8 | 1.4 | -20 % |

The row for decoding was measured again later, the fastest of four runs of each program in turns. An earlier table had it 34 % behind, from runs that did not take turns. Most of the time goes to memory that is touched for the first time.

`presets` finds no difference in 55,367 parameter values, 71 browser lists, 8,393 search hits, 1,350 rankings and 255 chains. Of the 568 randomized states, 16 differ from Rust by at most 4.74e-16, from `ln` and `pow` in logarithmic knobs. In `preset-sound`, 346 of 543 sounds are bit equal, and the levels of the others are within 0.094 dB. There are no exceptions.

`session` finds no difference in the answers, messages and projects. Nine answers hold a loudness, a peak or a note level that is at most 2.4e-6 apart. Of 513 files, 32 are sounds within the limits: 32-bit files at most at -124.5 dBFS, 16-bit and FLAC files one step at -90.3 dBFS. In one project a transcribed drum hit has a velocity that differs in its last digit, 0.8362265 next to 0.83622646, from the Fourier transform before it. `files` compares the contents of packages, so this part only checks that they are written.

`daw/parity.sh session-speed`, milliseconds, the fastest of three rounds of at least 1.5 s for each part, on a Mac with other work running. All parts but the first include writing the answer as a line. The render depends most on that other work: single rounds were between 13 % faster and 76 % slower than Rust.

| Work | Rust | Blood | Change |
|---|---:|---:|---:|
| Snapshot of `black-ice` | 0.0087 | 0.0073 | -16 % |
| The same, written as a line of 67 KB | 0.0506 | 0.0555 | +10 % |
| List of processors | 0.0061 | 0.0037 | -39 % |
| Parameters of 69 processors | 2.52 | 0.59 | -77 % |
| Analysis of a voice | 26.1 | 8.9 | -66 % |
| Open and render `night-drive` | 2,327 | 2,263 | -3 % |

`daw/parity.sh stems-speed`, seconds, the fastest of six rounds in turns, eight workers on 12 cores of a busy Mac:

| Work | Rust | Blood | Change |
|---|---:|---:|---:|
| 18 solo renders of `black-ice`, one by one | 10.07 | 6.84 | -32 % |
| The same together | 2.25 | 1.82 | -19 % |
| 8 files of `night-drive`, one by one | 9.16 | 6.80 | -26 % |
| The same together | 2.64 | 2.44 | -8 % |

The next section says how to add a processor.

`daw/parity.sh mcp` does without goldens: it starts the Rust server and the Blood server, sends both the calls of `daw/parity/mcp/calls.txt` and compares the answers. `daw/parity.sh mcp-speed` times them on `assets/demo/night-drive.osp`, or on the project in `SONG`. Milliseconds on a Mac with other work running; the start is the fastest of many, from the launch to the answer of `tools/list`:

| | Rust | Blood |
|---|---|---|
| start | 26.0 | 14.3 |
| `mix_analyze` | 20,086 | 11,919 |
| `reference_analyze` | 421 | 443 |

One answer is an accepted exception. `mix_analyze` stages the gain so that the master input peaks 0.25 dB under its target, which for trap is exactly -3.25 dBFS, and its summary prints one decimal. With a loud 808 Rust measures -3.25000024 and says -3.3, Blood measures -3.24999952 and says -3.2. Neither is wrong: both are within three steps of an `f32` of the level that was asked for, and both round the way Rust does. The step comes from decoding. The tool measures at 32 kHz, the samples have 48 kHz, and the two resamplers differ by -150.7 dBFS there, where the limit for decoding at another rate is -120. With the same samples marked as 32 kHz, so that nothing is resampled, every number and the summary are equal to the last bit.

To compare something else, add a module to the Rust example that writes plain files (little-endian `f32` for audio, JSON for the rest) and a `<name>_report.blood` in `daw/parity` that reads them. Then add the name to the default list in `daw/parity.sh`.

## Port a processor family, step by step

The compressor is the model. Its Rust folder has five files, its Blood folder six:

| Rust, `crates/plugin/src/builtin/compressor` | Blood, `daw/plugin/compressor` |
|---|---|
| `mod.rs` | `package.blood`: the first comment and the packages it uses |
| `config.rs` | `config.blood`: name, parameter ids, names, choices, ranges, defaults |
| `compressor.rs` | `compressor.blood`: `info()`, `params()`, `new()` and the sound |
| `layout.rs` | `layout.blood`: `editor()` and its pictures |
| `tests.rs` | `compressor_tests.blood` |

The id is not in `config.blood`. All ids stand in [ids.blood](../daw/plugin/ids.blood) already.

1. Copy the constants. Ids, ranges, defaults, names and the order of choices are saved in projects and automation, so they may not change. Keep them `priv const`.
2. Write `params()` with the shorthands of `kit`: `db_param`, `ms_param`, `hz_param`, `percent_param`, `number_param`, `.choice(..)`, `.toggle(..)`. They have the names of the Rust ones.
3. Write the sound. An effect implements `kit.Effect` and `new()` wraps it: `kit.EffectProcessor.metered(X.new())` when the Rust folder has a `metered_factory` or passes a `MeterTap`, else `kit.EffectProcessor.new(X.new())`. An instrument implements `plugin.Processor` and `kit.Segmented`, as [the synth](../daw/plugin/synth/synth.blood) does, and takes voices, envelopes, filters and oscillators from `kit`. Override `latency`, `sidechain_input`, `take_reduction_db`, `accepts_notes` and `report` where Rust does.
4. Write `editor()` in `layout.blood`. The builders have the names of the Rust ones. `layout.page(.Medium, [..])` is a layout with one page, `layout.section(title, [rows])` a section. One with a prefix or a switch in its heading is written `layout.SectionSpec { title, prefix: .Some("Mod "), rows }`. A picture is a function of `layout.Values`, and `values.of(THRESHOLD)` reads one.
5. Port the tests with `testkit.Rig`. The rig fails when `process` or `set_param` allocates.
6. Register the family in `daw/plugin/builtins`:
   - `package.blood`: the dependency.
   - `any_processor.blood`: one variant and one arm in each of `serve`, `facts` and `fill`.
   - `catalog.blood`: one `Entry` with `info`, `params`, `editor` and `build`, at the place it has in `factories()` of `builtin/mod.rs`.
7. Join the shared tests. Most of them walk through the catalog and need nothing. These have lists, and each says which of Rust's rows still wait: `instrument_tests.blood` (`EXPRESSIVE`, `BENDING`, `TONAL`, `WHEEL`), `layout_tests.blood` (`level_metered`) and `legacy_tests.blood`. Run a new legacy case once to learn its hash, and only after the parity of its processor passes.
8. Compare with Rust. The goldens cover all 71 processors, so nothing changes on the Rust side.

```sh
blood check --all-errors
blood test plugin.compressor plugin.builtins
daw/parity.sh audio                          # the first run builds Rust and writes the goldens
daw/parity.sh speed openstudio.compressor
blood lint
```

When a difference comes from the maths functions, prove it for the whole family at once: change `x.tanh()` to `(x as f64).tanh() as f32` in the Rust code, and the other functions likewise, write the goldens to a second folder and compare with that. What is left is a mistake in the port. Then undo the change to the Rust code.

While you work, `blood build parity.main --release -o target/parity` and `target/parity audio target/goldens` skip the Rust half. A line that is not equal names the first frame that differs.

9. Add a line to the two tables above and change the state in [port-plan.md](port-plan.md).

Several families are ported at once, and all of them touch the three files of step 6 and the lists of step 7. Keep both sides when you merge. The enum is in alphabetical order, the catalog in menu order.

### Factory presets

The factory presets are tables in [packs](../daw/plugin/preset/factory/packs), one file or more for each family. A preset names only the parameters it changes:

```blood
atlas("Frost Music Box", ["Music Box"], [("Level", 0.6), ("Layer 1 Transpose", 12.0), ("Reverb Mix", 0.3)])
```

`plugin.preset.factory` turns a row into a `Preset`. A misspelled parameter or a value out of range is an error with the name in it. An unknown Atlas patch is refused too, where Rust falls back to its default patch.

To add or change a preset:

1. Edit the row in `packs`. A new preset of an instrument also needs a row in `palette/tags.blood`.
2. Run `blood run plugin.preset.files.main -- assets/presets`. The app and the packages use those 543 `.ospreset` files, so commit them too.
3. Run `blood test plugin.preset.factory plugin.preset.files`. One test compares the files with the tables byte for byte, others play the presets of a family.
4. Change the Rust table too while the Rust code exists. `daw/parity.sh presets preset-sound` compares both.

Tables in the source won over text files in `assets`. Measured with a small program, `blood` 0.0.26 on an Apple M6 that other builds were using too:

| | Without presets | Tables in the source | Text files |
|---|---:|---:|---:|
| Release build, cold, wall time | 0.50 s | 1.03 s | 1.07 s |
| Release build, cold, processor time | 0.57 s | 3.18 s | 1.17 s |
| Program | 203 KB | 484 KB | 319 KB, and 177 KB of files |
| Make or read all 543 | | 0.11 to 0.25 ms | 0.9 to 1.7 ms |
| Build again after one value changed | | 1.5 to 1.8 s | none |

Tables cost 2 s more processor time in a cold build. In return the compiler checks their shape, no caller needs a folder or handles a read error, and nothing new has to be packaged.

### Processors that play files

A processor never opens a file. It says which files its state names, and whoever may read files hands them over decoded. [The sampler](../daw/plugin/sampler/sampler.blood) is the short example, [the pads](../daw/plugin/pads/pads.blood) the one with many files.

1. `new(..)` takes `kit.Sample` values, one or two channels at the rate of the file. `sample.view_of()` gives both sides as a `plugin.Stereo`, `sample.overview(columns)` the peaks for the editor. `kit.Playhead` plays one through once.
2. `file_of(blob)`, or `files_of(blob)`, returns the references in the state: `pack:/` or an absolute path.
3. `restored(blob, mut files)` takes each with `kit.take_file(mut files, reference)`. A file that could not be read arrives with its reason. Rust decides what happens then: the sampler cannot be made, a pad stays silent. A file that the host never looked for is always an error.
4. In `daw/plugin/builtins/catalog.blood` the family gets an arm in `files_of` and one in `built`, besides its `Entry`.
5. Tests with made-up samples stay in the family. Those with real files go to `daw/plugin/files`, which may read them.
6. If the defaults play nothing, give the golden cases a state in `crates/project/examples/goldens/players.rs`. A case takes a `blob` as text. Settings at their lowest and highest are often silent too, so look at the last column of the report, the golden peak. `FAINT` in the same file adds `heard` cases, which bring such settings back to where they sound.

A host makes every processor through `plugin.files`, which does the whole job:

```blood
let packs = library.packs.root(std.sys.Process.self_path()?)
let instance = plugin.files.instantiate(config, packs, setup)?
```

It asks `plugin.builtins.files_of(config)` for the references, decodes each with `plugin.files.load`, and calls `plugin.builtins.instantiate_with_files`. The convolver's impulse goes the same way. So does Filament's file, except that `plugin.files.load_resynthesis` first makes it into a map, which takes seconds for a long file: the app runs that on a worker, keeps the maps in a `plugin.filament.MapCache` and hands them over in `Files.resynthesis`. A host that decodes on several threads, or keeps files between two calls, does those three steps itself. No host calls it yet: the engine (C1, C2) and the app will, on the UI thread or a worker. To save a file that the user picked, turn its path into `plugin.files.reference(path, packs)`. `Instance.blob` is the state to save and `Instance.overview` what the sample display draws.

Atlas names patches instead of sounds: SFZ files that name samples of their own, or presets of an SF2 file. `plugin.files.load_patches` reads them into `Files.patches`, and `plugin.atlas` parses the text and the font without touching a file. The samples of an SFZ file are decoded one after the other, where Rust uses every core: `instantiate` asks for no `std.tasks.Tasks`, which only `main` and tests can provide. Load a large patch on a worker. All Atlas processors of a host share a loaded patch, as in Rust.

Wavetable and Prism get their files from `plugin.files.load_wavetable`. It reads them with `media.decode_interleaved`, which keeps every channel, because Rust averages all channels of a wavetable file and `media.decode_file` folds those after the second into the first two. The parity cases `imported` play a file with four channels.

Grain Cloud starts with the sound of the sampler and takes it with `plugin.sampler.loaded`.

Two things differ from Rust. The sampler's default sound is compiled into the Rust program. Blood has no way to embed a file, so an empty state names `pack:/Instruments/Synth/Lead - Soft [A3].wav`, and the sampler cannot be made without the packs. And pads that play the same file share one copy, where Rust decodes it for every layer. Two processors with the same file also share one copy, see [what instances share](#what-instances-share). In Rust each decodes its own.

### A curve drawn while the song plays

Rust's Slackline shares its curves with the editor through a sequence lock for each slot. In Blood the processor owns them, and a change travels as a value:

1. The editor keeps the `plugin.slackline.SlacklineBank` it draws in. After an edit, `old.changes_to(new)` returns one `CurveChange` for each slot that differs. This allocates, so it belongs on the UI thread.
2. The host sends each `CurveChange` to the audio thread, which calls `Slackline.redraw(change)`. That does not touch the heap, keeps what was recorded and fades to the new curve.
3. `SlacklineBank.blob()` is the state to save.

`ProcessorHost.sync` does steps 1 and 2. It compares the blobs of the running and the wanted state, returns a `HostCommand.Edit`, and `deliver` hands it to `EngineHandle.edit_processor`. The app only calls `sync` after an edit, as for everything else.

### What changes while it plays

Two processors take a new blob without being made again: Slackline its curves (`plugin.builtins.live_edit`), and Weave its chain. No other built-in has data that can move under a playing note, in Rust or here. All others are made again when their blob changes. Parameters are always live.

For a chain `sync` calls `ChainController.update`. Nodes that stay keep their sound, new ones fade in and old ones come back through a mailbox. What the app has to do:

- Call `ProcessorHost.sync` after each edit and undo.
- While a control is dragged, call `set_node_param` or `set_cable_gain`. The project gets the final value with an ordinary edit.
- Call `ProcessorHost.idle` on every frame of the interface. It frees the nodes that chains let go of and the files nobody plays.
- Close every processor with `EngineProcessor.close`. A Weave that is only dropped leaks its mailbox, and a shared table that is not closed stays in memory.

### What instances share

Rust keeps large tables in a `static` and hands every instance an `Arc`. `std.sync.Shared` is linear, and would make every type around a processor linear too. [`kit.Lent`](../daw/plugin/kit/lent.blood) is the way around it: a value that is the instance's own, or the handle of a `std.hot` box that holds this instance's `Shared`.

- `lent.with({ table => .. })` reads in place. It takes no heap and no lock that another instance could hold. Each instance has a box of its own, so two threads never meet at one.
- A closure cannot change `p` while it reads a field of `p`. Take the field out first: `let held = std.mem.replace(mut p.tables, kit.Lent.away())`, and put it back after.
- A `kit.Shelf` keeps the values of one kind by key and lends them. `plugin.builtins.Shelves` has one for each kind. `ProcessorHost` owns them, and `plugin.files.instantiate_sharing` takes them. `plugin.files.instantiate` and tests go without, and then every instance has its own.
- The generated tables stay until the host closes. Kernels of the convolver and files go when `sweep` finds that no instance reads them. A file is known by path, time and length, so a changed one is read again.
- Read once for each block or voice, not for each sample: a read costs about 25 ns.

`daw/parity.sh instances` measures it. Milliseconds for the first and the second instance in one host, the fastest of ten runs on a busy Mac, and the growth of the resident memory by ten instances, the median. Before means before they shared, and for the first instance of the processors slower than Rust, before their tables and files got faster loops:

| Processor | First, Rust ms | Before | Now | Second, Rust ms | Before | Now | Ten, Rust MB | Before | Now |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Prism | 21 | 7.58 | 7.19 | 0.34 | 7.13 | 0.30 | 49 | 110 | 39 |
| Convolver | 16 | 24 | 13 | 0.18 | 23 | 0.17 | 45 | 126 | 47 |
| Filament | 6.79 | 6.63 | 6.21 | 0.03 | 6.50 | 0.05 | 10 | 38 | 11 |
| Wavetable | 20 | 24 | 22 | 0.01 | 25 | 0.02 | 18 | 157 | 18 |
| Xenology | 8.90 | 1.15 | 1.11 | 0.22 | 1.02 | 0.21 | 46 | 55 | 46 |
| Atlas | 3.36 | 4.24 | 2.10 | 0.13 | 4.49 | 0.15 | 29 | 39 | 30 |
| Atlas, SFZ file | 1.35 | 2.04 | 1.46 | 0.14 | 1.74 | 0.12 | 32 | 75 | 34 |
| Sampler | 1.30 | 3.42 | 1.45 | 1.09 | 3.08 | 0.21 | 40 | 50 | 9 |
| Drum Pads, one file on every pad | 18 | 1.91 | 1.34 | 18 | 1.65 | 0.03 | 594 | 50 | 9 |
| Grain Cloud | 1.23 | 3.46 | 1.44 | 1.12 | 3.14 | 0.21 | 40 | 47 | 9 |

What made the first ones slow was the same each time: a loop over a `Vec` with a check for each value, `f32.max` for a peak, and work done twice. The two channels of a generated space differ in their noise alone, so one loop makes both. The one-shot patches of Atlas use `dsp.sin` and `dsp.exp2`, and a hash of all ten patches shows that no bit changed.

The memory that is left belongs to the instances: voices, delay lines and reverbs. Rust decodes the file of a sampler, the pads or Grain Cloud for each instance, and the pads for each layer.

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

## Build time

Measured on an Apple M6 with 12 cores that other builds were using too, `blood` 0.0.26, 50,642 lines of Blood and 505 tests (before the rest of the plugin kit was merged), with a new store (`--db`) for the cold runs.

| Command | Wall time | Processor time |
|---|---:|---:|
| `blood check`, cold | 1.7 s | 8.1 s |
| `blood check` after a change of one line | 0.05 s | 0.03 s |
| `blood test`, cold | 58 s | 128 s |
| `blood test` after a change of one line in `core` | 9.3 s | 14 s |
| `blood test`, no change | 4.8 s | 4.2 s |

The tests that touch files or devices run every time, which is most of the last row.

`crates/core` is 18,056 lines of Rust and `daw/core` 13,300 of Blood, 0.74 per line. The whole app would come to about 270,000 lines. Blood's own repository gives a second point: 4,680,705 lines take 549 s of processor time and 90 s on the clock, 0.12 ms per line against our 0.16 ms. A cold check of the finished port should then take 32 to 43 s of processor time, 5 to 9 s on the clock. A cold test run grows with the number of tests: 2,890 of them at today's rate are about 5 to 6 minutes. That last figure is the least certain, because a render test costs far more than a model test.

## Traps

- `std.hot.try_box_claim` takes the box away from every other thread until `box_put`. The UI thread must not claim a box that the audio thread plays, not even to read a flag: that block is lost. Keep the flag beside the box in a `std.sync.Shared<Atomic<..>>`.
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
- `std.path.relative` folds `..` before it compares, which is wrong when a folder on the way is a link. `daw/project/paths.blood` does it as Rust does.
- A name that shadows a parameter is reported. `let t = t.clamp(..)` becomes `let share = t.clamp(..)`.
- A closure in the condition of an `if` needs parentheses around the call: `if (xs.any { x => x.on }) { .. }`.
- `for` binds one pattern and has no index form.
- `X {}` works outside the package only when every field has a default and none is `priv`. Offer an `X.new()` otherwise.
- A default on a field is a literal, a constant, a struct of constants or a plain function call. Name anything that has to be computed.
- `.default()` and other functions that come from a trait need the type in front: `dsp.Lfo.default()`. Functions written for the type can be shortened to `.new()`.
- Inside `impl Processor`, call another method of the trait as `plugin.Processor.reset(mut p)`. The short form finds an inherent method of the same name first.
- A default on a field cannot be a tuple literal or a list of tuples either. Name it as a constant.
- A stored function captures nothing, so a picture for each of three oscillators is three small functions that call a shared one. Rust uses const generics there.
- A struct that holds a function cannot move to the audio thread. Hold an enum of what the function would do, as `kit.Map` does for the knobs of the effects inside a synth.
- `argument aliasing`: a method with `mut p` takes no `p.field` beside it. Copy the field to a local first.
- `$` in text is written `$$`.
- `f.to_u32()` of a negative float is 0. Rust code that goes through `as i32 as u32` needs `.to_i32().to_u32()`.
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
- The first input of a program on macOS waits until the user has answered about the microphone, and nobody can cancel that call. Open it with `AudioHost.start_input`. A `fork` is no way out, because its `scope` waits for it when the app quits.
- `NSApplication.sharedApplication` connects to the window server and starts threads. Ask for it only in a process that shows windows.
- `std.sys.config_dir()` answers `~/.config` on macOS. Rust's `dirs` answers `~/Library/Application Support`. Use `utils.paths`.
- Rust reads a JSON number of 17 digits up to 1 ULP off, because `serde_json` is built without `float_roundtrip`. Blood reads it exactly.
- `xs.view_of_mut()[a..b]` is read only. Take `xs.slice_mut(a, b)`.
- A function stored in a field cannot fail or take an argument with `move`, and what it returns counts as a view of its arguments.
- `let kernel = if fresh { x.a } else { x.b }` copies the one it picks when it owns memory, on the heap and without a message. Call the function in each branch, or `match` with one call per arm.
- A `static` list has no counterpart. What Rust shares that way belongs to whoever makes the instances, see [what instances share](#what-instances-share).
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
- `Fs.exists` and `Fs.stat` do not follow links. Go through `Fs.resolve` where Rust used `metadata`.
- `std.f32.exp2` is often not the nearest `f32`. In sound code write `dsp.exp2(x.to_f64()).to_f32()`, which is, and is faster.
- `if !(x is .Some(y)) { return }` does not bind `y` for the lines after it. Write `let y = x ?? return`.
- `std.simd` cannot turn floats into bits, so a power of two has no `f32x8` form. A plain loop over a `[f32; 32]` that holds one kind of maths becomes vector code by itself.
- `match move x` passed straight to `push` counts as a view. Push in each arm.
- A type called `Eq` breaks every `@derive(Eq)` of its package.
- `type` names a refined type only. A tuple type cannot get a short name: write a small struct.
- A function whose error holds text borrows its text argument, so `parse(text[..n])?` on a local view is refused. Let an inner function return an option and build the error outside of it.
- `(try f(x)) is .Err(.Missing(_))` tests a failure in one expression.
- A release build of Rust wraps where `+ - *` overflow, and Blood traps. When a golden traps, find out what Rust computed there and write `wrapping_sub` with the reason. `compose.bassline` has one: a hit that starts after a short chord.
- `Fs.resolve` also answers for a file that is not there, unlike `canonicalize`. Ask `Fs.stat` whether it exists.
- A function may fail with several types, `fails { A, B }`, and `fail .Variant` picks the right one. `try f()` into a `Result` takes exactly one type. To turn several into one, write an arm for every variant of all but the last, then `other =>` for the last, as `daw/control/apply/joined.blood` does.
- There is no function that panics. A test writes `else { assert false; return }`.
- `"$error"` of a `std.sys.IoError` starts with the path and has no number. `utils.os_error_text(error.kind)` gives Rust's `No such file or directory (os error 2)`.
- `"$value"` prints `60.0` and `1e38`. Rust's `{}` prints `60` and all 39 digits: use `utils.plain` or `utils.plain_f32`, and `utils.debug_f32` for `{:?}`. An enum prints with the name of its type.
- `while at < end { at += step }` traps when the step comes from outside and the sum passes the largest number. Rust's `step_by` ends there. Use `saturating_add`.
- A closure for a function without `needs` cannot touch files. `project.map_file_refs` therefore runs twice in `project.package`: first to list the files, then to put in the new names.
- `catch` takes a borrowed view of what the error holds. Clone a text before you keep it or fail with it.
- A struct with an `Fd` is linear. Close it on every path with `defer x.close()`, and use `errdefer` in the function that opens it.
- `std.compress` reads gzip but no bare deflate stream. `daw/utils/zip` puts a gzip header before it and a trailer after it.
- An `assert` cannot run in a callback that is passed to a function with `needs { std.tasks.Tasks }`. Take notes in the callback and assert afterwards.
- In `f(g()?) catch { .. }` a failure of `g` lands in the `catch` too. Bind the result of `g` first.
- `utils.parallel.map` gives each worker one run of items when it has fewer workers than cores, since the scheduler starts a worker for each run. A few long jobs of unequal length finish sooner with `std.tasks.for_n_bounded(n, workers, f)`, which hands them out one by one.
- Text takes values as `$name` and `${expression}`. `{name}` stays as it is, without a warning.
- `"${value}"` of an enum prints the type too: `DrumPart.Kick`.
- A Rust `HashMap` that is walked to find a maximum breaks ties at random. Write the golden twice before you look for the fault in the port.
- A closure that captures something cannot be kept in a `let`. Pass it straight to the function that calls it.
- `try f()` gives `.Ok` or `.Err`. There is no `std.panic`: `assert` works outside tests too.
- A service with a default layer still has to be in `needs`, and `main` or the test still has to provide it.
- Names of test helpers, their methods and the tests themselves are unique in the whole package.
- A test that counts heap allocations also counts its own mock. A mock that logs events needs a fixed capacity.
- A pattern borrows, so `match try f()` cannot move the value out. Write `let made = f() catch { .. }` and take `move made` apart.
- `Renderer.settle_offline` stops when the queue of garbage is full, after 256 commands. To empty a full command queue, call it in turns with `collect_garbage`.
- A parameter called `project` hides the package `project.compile`. Call it `model`.
- `sample` and `blood profile --sample` may time out on a busy Mac. Time the steps with `std.perf.now_ns()`.
- Blood's `rem_euclid(1.0)` gives 0.0 just under a whole turn where Rust's gives 1.0. `x - x.floor()` agrees with Rust and is faster. `dsp.part_of_turn` does it.
- Text of a whole float differs: Blood prints `1.0` where Rust's `Display` prints `1`. Compare messages that hold numbers.
- `blood test` prints `refused .. superseded before execution` when a source changes while it runs. Those tests did not run: start it again.
- An index into a `Vec` in a loop checks the length and the sharing at every frame. Copy small state structs into locals before the loop, and write a ring in runs with `slice_mut`: the visualizer went from 7.4 to 2.7 ns, Reelcut from 18 to 14.
- Biquads in series that run one after the other over a block wait for their own last sample. Run two of them in one loop: the equaliser with everything high went from 65.7 to 47.5 ns.
- When one oscillator hears another, only a true loop has to run frame by frame. Sort the rest so that each hears a finished block, and inside the loop read all unison voices of a frame at once: Prism with three coupled oscillators went from 129 to 64 ns.
- A line that starts with `.new(..)` goes on with the `let` above it. Write the type: `Voice.new(..)`.
- Filters side by side, such as the bands of a vocoder, have the same trouble when each band runs alone over a chunk. Put two bands into the lanes of a `simd<f64, 2>`: 16 bands went from 79.1 to 52.4 ns, and every bit stayed. Convert the lanes one by one, since `std.simd` has no step from `f32` to `f64`.
- `priv fn` belongs to its file, and so does `priv fn Type.method`, while a `priv const` is seen by the whole package. A helper that two files share is a plain `fn`.
- A parameter that takes a closure with captures is written `f: T -> bool`. `f: fn(T) -> bool` takes only one that captures nothing.
- The library for `DYLD_INSERT_LIBRARIES` also changes the input that the Rust program writes. Compare Blood with the goldens in that same folder, never with those of the plain run.
- A processor with a transform is slow in a debug build. When a test over the whole catalog or a whole song nears the limit of 30 s, split its cases over more tests, which run side by side.
- Work out a resting point with the function the loop uses. The Drawbar took `tanh(bias)` from the library and the curve from `kit.fast_tanh`, and silence came out as 2.8e-18 in place of 0.
- Read which signal a loop over filter states takes. `for state in split { state += (x - state) * c }` in Rust runs two filters beside each other on the same `x`. Two poles in a row write `x = state` as well. The rotary speaker of the Drawbar was off by -24 dBFS over this.
- A default case can hide a processor. Slackline's first slots change nothing, so its goldens `drawn` and `keys` in `players.rs` give it curves and keys of their own.
- LLVM works out a function of a constant while it compiles, so a library that answers for `tanh` never sees `BIAS.tanh()`.
- A callback cannot be called in code that a `fork` runs. The compiler says `cannot_mutate_immutable_borrow`. Give out the queue, and let each owner write its own loop, as `daw/state/rig/crew.blood` does.
- A `fork` shares `std.sync.Channel` and `std.sync.Atomic`, and no `linear` type of ours that holds them. Bind them to locals first: `let (jobs, done) = (crew.jobs(), crew.done())`.
- `?` with a linear value at hand is refused as `linear_not_consumed`, because nobody lets the value go on the way out. Write `defer b.close()` right after you make it. The value stays usable.
- A list of linear values starts with `Vec.new_linear<T>()` and ends with `Vec.drain_with(move xs, { move x => x.close() })`.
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
- `std::path::absolute` keeps a `/` at the end of a path, and joining an empty path adds one. A sample without a name showed it.
- Type arguments stand in `<..>` in code and in `::<..>` inside `quote { .. }`.
- `text + text` does not exist, and neither does `trim_end_matches`. Write `"$a$b"`.
- A `match` arm `.Err(error)` binds what `catch { error => .. }` binds. An enum error takes no `Type(error)` pattern.
- `std.path.is_under_in(flavor, path, folder)` is false for the folder itself, where Rust's `starts_with` is true.
- A package without capabilities cannot name the errors of one that has some. `control` keeps such an error as its code and message, and `control.outside` makes it from the typed error.
- `std.sys.Fs.resolve` also answers for a path that is not there, where Rust's `canonicalize` fails. Call `Fs.stat` first when the error matters.
- `"$x"` allocates a string for each number. `serde` writes whole numbers straight into its buffer, which made the snapshot of a large project 16 % faster.
- A generic type that a `quote` builds is a borrowed view until it has a name: `let made = quote { .. }` first.
- The machine is shared. Never raise `BLOOD_JOBS`, and run cargo through `scripts/cargo-slot.sh`.
- Blood keeps atomics at an address for its own library, and Windows has no function to link to for them. `native.add` and `native.swap` are two steps there. Count owners with `native.count_up` and `count_down`, and lock with `native.try_lock`.
- A feedback loop with a resonant filter in it gains at the cutoff. The Delay at full resonance reached infinity in Rust and Blood alike. Its loop now bends what is above twice full scale, so there Blood differs from Rust.
- Entries of a file that point at others may overlap. Check the sum of the work, not just each entry: 2,000 zones that each play the same 2,000 zones fit in a SoundFont of 50 KB.

## Finish gate

All of these pass before a pull request:

```sh
blood check
blood lint
blood test
daw/parity.sh
```

Then check by hand:

- Every Rust test has a counterpart, or a line in the test file that says why not.
- Every Rust `pub` item that other crates use exists.
- No stub, no `trap("todo")`, no constant that stands in for a result.
- `caps` is as small as before, or the pull request says why it grew.
- The state table in [port-plan.md](port-plan.md) is up to date, and so is the table of null tests above.
- A trap that cost you time is in the list above.
- A list of numbers in a `for` needs a type as well: `for x in [0.0f64, 0.5]`.
- `mut` slices cannot be bound with `let`. Take them as parameters.
- `Vec.filled(count, 0.5)` passed straight to a `[f32]` parameter has no element type. Bind it to a typed `let` first.
