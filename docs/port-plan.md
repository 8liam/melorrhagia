# Port plan

Which parts of the Rust code move to Blood, in what order, and what can run at the same time. How to port one is in [porting.md](porting.md).

Lines are lines of Rust, tests and comments included, counted on 0641b40d. The whole of `crates/` is 361,000 lines with 2,890 tests. A task is meant to be 5,000 to 12,000 lines. Smaller ones are listed where the code does not divide further.

## State

| Rust | Blood | State |
|---|---|---|
| `crates/utils` | `daw/utils`, `daw/utils/paths`, `daw/utils/parallel` | Done |
| serde, serde_json | `daw/serde` | Done for the shapes in use so far. Flattened, untagged and content-tagged types are written by hand |
| `crates/plugin/src/{param,state,registry,processor,chain}` | `daw/plugin` | Done |
| `builtin/dsp` | `daw/plugin/dsp` | Done. `gain_tap` and `pitch_cell` are values a processor reports, see `daw/plugin/live.blood` |
| `builtin/{effect,segments,factory,metered}.rs`, `instrument`, `sample_kit` | `daw/plugin/kit`, `daw/plugin/builtins` | Done. What reads sample files is `daw/plugin/files` |
| `builtin/dynamics_kit` | `daw/plugin/dynamics`, the oversampler in `daw/plugin/dsp` | Done |
| `builtin/display` | `daw/plugin/display` | Done |
| `crates/plugin/src/{layout,visual}` | `daw/plugin/{layout,visual}` | Done |
| `builtin/{probe,test_support}.rs`, shared tests in `builtin/*.rs` | `daw/testkit`, tests of `daw/plugin/builtins` | Done for what is in the catalog. Families add their rows. The test of file players is in `daw/plugin/files` |
| `builtin/{synth,soft_clipper,delay,compressor}` | `daw/plugin/{synth,soft_clipper,delay,compressor}` | Done |
| `builtin/{reverb,plate,spring,shimmer,convolver,undertow}` | `daw/plugin/{reverb,plate,spring,shimmer,convolver,undertow}` | Done. The host decodes the convolver's impulse file |
| `builtin/{sampler,pads,slicer,drums,kick}` | `daw/plugin/{sampler,pads,slicer,drums,kick}`, `daw/plugin/files` | Done. `plugin.files` reads and decodes the files a saved processor names |
| `builtin/{thump,stepbass,strand,hexfm,fm,triosc,grain,grainhaze}` | `daw/plugin/{thump,stepbass,strand,hexfm,fm,triosc,grain,grainhaze}` | Done |
| `builtin/{stutter,dustdeck,floorline,rotary,ducker,rider,visualizer}`, `builtin/shift/shape.rs` | `daw/plugin/{stutter,dustdeck,floorline,rotary,ducker,rider,visualizer}`, `daw/plugin/dsp/shape.blood` | Done. Shift uses the shape too |
| `builtin/{vocoder,formant,pitch_corrector,pitch_shifter,shift,descant,tuner}` | `daw/plugin/{vocoder,formant,pitch_corrector,pitch_shifter,shift,descant,tuner}` | Done |
| `builtin/{slackline,drawbar,bellwood,tines}` | `daw/plugin/{slackline,drawbar,bellwood,tines}` | Done. How a curve drawn while it plays reaches Slackline is in [porting.md](porting.md#a-curve-drawn-while-the-song-plays) |
| `builtin/{eq,filter,filament}` | `daw/plugin/{eq,filter,filament}`, PNG pictures in `daw/codec-png` | Done. The host decodes Filament's file and caches its map |
| `builtin/weave` | `daw/plugin/weave`, and `chain.blood` in `daw/plugin/builtins` | Done, with hosted plugins as nodes |
| `builtin/tideline` | `daw/plugin/tideline` | Done. It shares a partitioned convolution with the convolver, `daw/plugin/dsp/convolution.blood` |
| `builtin/prism`, `builtin/wavetable_file.rs` | `daw/plugin/prism`, `daw/plugin/wavetable_file` | Done. `plugin.files` reads the imported files, for Wavetable too |
| `crates/plugin/src/preset`, `examples/gen_presets.rs` | `daw/plugin/preset`, `daw/plugin/preset/factory`, `daw/plugin/preset/files` | Done |
| `crates/core` | `daw/core` | Done, except the types that belong to the engine, see below |
| `.osp` part of `crates/project`, `library/src/packs.rs` | `daw/project`, `daw/library/packs` | Done |
| `compile`, `history` and `processors` of `crates/project`, `tests/fuzz.rs` | `daw/project/{compile,history,processors}`, the layer that hosts plugins in `daw/project/hosted` | Done |
| `controller`, `midi`, `package`, `presets`, `settings` and `templates` of `crates/project` | `daw/project/{controller,midi,package,presets,settings,templates}`, the preset format in `daw/plugin/preset`, zip archives in `daw/utils/zip` | Done. The tags of factory presets come from `daw/plugin/preset/factory` |
| `io/flp` of `crates/project` | `daw/project/flp` | Done. No project saved by a real FL Studio was at hand, so parity runs on made-up ones |
| `crates/media` | `daw/media`, with `daw/media/{signal,edit,pitch}` below it, and `daw/codec-*` | Done. No Matroska or WebM |
| The rest of `crates/library` | `daw/library`, `daw/library/presets` | Done |
| `builtin/{wavetable,xenology,atlas,stack}` | `daw/plugin/{wavetable,xenology,atlas,stack}`, the files of Atlas in `daw/plugin/files` | Done. What instances share is in [porting.md](porting.md#what-instances-share) |
| `crates/host-common`, `host-clap`, `host-vst3`, `host-au` | `daw/host-{abi,native,cocoa,window,common,clap,vst3,au}` | Done. Only macOS hosted real plugins |
| `crates/compose` | `daw/compose` | Done |
| `command`, `view`, `model`, `query` and `session` types, `protocol`, `error`, `hints`, `schema` and `library` of `crates/control` | `daw/control`, `daw/control/outside`, `daw/control/library` | Done. `control` has no capabilities, so the conversions to types of `engine.export` and `analysis` are in `control.render` and `control.chop` |
| `apply` of `crates/control`, with the cutting of slices that `chop` shares | `daw/control/apply` | Done. The tests compare whole projects where Rust compared snapshots |
| `session`, `render`, `chop`, `query` and `catalog` of `crates/control` | `daw/control/{session,render,chop,query,catalog}` | Done. The ignored timing tests of `tests/stems.rs` are left out: `daw/parity.sh session-speed` times a render |
| `crates/analysis` | `daw/analysis`, with `daw/analysis/{features,slices,notes,scan,picture,song}` below it | Done. The two ignored timing tests are `daw/parity.sh analysis-speed` |
| `crates/mixassist`, `crates/reference` | `daw/mixassist`, `daw/reference` | Done |
| `crates/mcp` | `daw/mcp`, the program in `daw/mcp/server` | Done. A bug in a tool ends the server, where Rust catches the panic: [mcp.md](mcp.md#the-server-in-blood) |
| `crates/mcp/tests` | `daw/mcp/bench`, `daw/mcp/client` | All files are done, except that `live.rs` is done in part |
| `crates/ui`, and the patched `ui` package under it | `daw/blood-kit`, `daw/ui-fork` | Done. Nobody has looked at a frame on Windows or Linux. [porting-ui.md](porting-ui.md) tells how to port a panel |
| `crates/panels/src/{channel_rack,mixer}` | `daw/panels/{channel_rack,mixer}`, shared parts in `daw/panels/parts` | Done. Dropping samples on them waits for the browser |
| `crates/editors/src` | `daw/editors` | Done, except what other editors or `state` have to do first: [limits](../daw/editors/README.md#limits) |
| `crates/hosting` | `daw/hosting` | Done. `daw/engine/hosted` plays its processors in the engine. `tests/export_render.rs` is `daw/project/hosted/real_plugin_tests.blood` |
| `crates/engine`: renderer, voice, mixer, processors, handle, monitor, preview, metronome, and `renderer/tests` | `daw/engine` | Done. |
| `crates/engine/src/driver` | `daw/engine/driver`, the layer for hosted plugins in `daw/engine/hosted` | Done. Only the output of a Mac played for real. Inputs, MIDI and lost devices ran on made-up devices |
| `crates/engine/src/export` | `daw/engine/export` | Done for a compiled song. Compiling a project for it belongs to C3 |

`daw/parity.sh` compares every ported processor with the Rust code and prints how many are still missing.

### What changed in control

| Rust | Blood |
|---|---|
| `apply` and `apply_batch`, each with a second form that takes `AudioProbes` | one form with a `Files` argument, which holds the packs folder and what was read ahead |
| Filament's analyses in a cache inside `studio_plugin` | the app keeps the analyses, and `Files.analyzed` names the files that are known to work |
| `render_solos` calls a closure with each finished song | `SongRenderer.render_each` takes a value of the trait `SongListener`, because a callback cannot be called from a worker of the thread pool |
| `Session::new` takes the registry of processors | `Session.new` takes the packs folder and the plugins that a scan found. Which plugins it can open depends on the `project.processors.Plugins` in scope |
| `chop`'s cutting of slices | `cut_file` and `cut_buffer` in `daw/control/apply`, because `chop` depends on `apply` |

### What changed in core

`crates/core` holds some types only because the engine and the app share them. They own channels or sound buffers, which a package without capabilities should not, and go to the engine: `EngineCommand`, `Garbage`, `ProcessorBox`, `PreviewRequest`, `ChannelParam`, `MixerParam`, `EngineControl`, `EngineSendError`, `MonitorSource`, `MonitorInput`, `PrintSink` and `PrintCapture`. In `daw/engine` some look different: `Garbage`, `ProcessorBox`, `PreviewRequest` and `PrintSink` became boxes and words in a queue, `EngineControl` is the methods of `EngineHandle`, `EngineSendError` is a `false`, and the trait `MonitorSource` is the ring in `MonitorInput`.

| Rust | Blood |
|---|---|
| `project.processor_mut(key)` | `project.set_processor(key, move config)`. `processor(key)` returns a copy |
| `project.processors()` | a list of keys |
| `curves.points_mut(kind)`, `kind.lfo_mut()` | `set_points`, `set_lfo` |
| `fill_steps`, `fill_steps_on`, `FillEvery` | `fill_steps(project, pattern, channel, StepFill { every, offset, velocity, key })` |
| `SlicerLoop::new(path, ..)`, `PadKit::set_sample(.., path)`, `load_pad_sample` | the file as it is saved: a `pack:/` reference or an absolute path |
| `RenderSong` with `Arc<SampleBuffer>` | `SampleSlot`, an index into the list of buffers the engine holds |
| `Arc<NoteCurves>` | `Box<NoteCurves>` |
| `load_project(path)`, `save_project(project, path)` | both take the folder of the packs as their last argument |

### What changed in the song compiler and the processor host

| Rust | Blood |
|---|---|
| `compile_song(&project, &pool, slots)` | `project.compile.compile_song(model, sounds, host.slots())`. `sounds` comes from `SoundBank.load`, which gives the engine the buffers it lacks |
| the global cache of stretched buffers | a `StretchCache` that the app owns. `run_stretches` fills it off the UI thread, `trim` drops what no song plays |
| `host.sync(&project)` returns `EngineCommand`s | it returns `HostCommand`s. `deliver` sends them, then comes `confirm_delivered` or, when the queue was full, `reinstall_all` |
| `compile_offline`, `compile_offline_hosted` | `load_offline(model, pool, packs, setup, mut renderer, mut handle)` |
| `host.defer_analysis`, `take_pending`, `analyze_resynthesis(path, ..)` | the same, and `keep_analysis` takes what `analyze_resynthesis` returns: the host owns the list of analyzed files |
| `Registry` with hosted plugins | the service `project.processors.Plugins`. `NoPlugins` refuses them all |

### What changed in the other files of users

The files, their names and their folders are the same. What Rust kept in a global is a value that the app owns.

| Rust | Blood |
|---|---|
| `update_settings(change)` with a global lock | `project.settings.update_settings(gate, change)`. The app owns one `SettingsGate` |
| `list_presets(id)`, `list_user_presets()` with a global cache | `PresetLibrary.new(factory)`, then `presets.list(id, factory_tags)` and `presets.list_user()`. The app keeps one `PresetLibrary` |
| `builtin::factory_tags(id)` | `plugin.preset.factory.factory_tags(id)`, the function that `list` takes |
| `save_user_preset` returns a path and a preset | a `SavedPreset` |
| `preset_key(path)` | `preset_key(path, factory)`, with the folder of the factory presets |
| `ProjectError` for everything | `ProjectError` for the file, and `PresetFileError`, `TemplateError`, `MidiFileError` or `PackageError` for the rest, with the same messages |
| `ScoreLog` with `Instant` | the same, with `std.time.Instant` |
| `save_user_template(project, dir, name)`, `load_user_template(dir, name)` | both take the folder of the packs last |

### What changed in the FL Studio import

| Rust | Blood |
|---|---|
| `import_flp(path)`, which finds the packs by itself | `import_flp(path, packs)`: the caller names the folder of the packs |
| `import_flp_with_library(path, library)` | the same, with `packs` before the library folders |
| `FlpError` | `FlpError` for what is wrong inside the file. `FlpFileError` adds the path |
| | `import_flp_bytes(bytes, folder, name, packs)` for a file that is in memory |
| warnings as long as the file makes them | names above 1,000 characters are cut in warnings about parameters and in the names of envelopes, 32 refused settings are listed and the rest counted, and warnings end at 4 MiB. A damaged file could otherwise ask for far more text than it holds |

### What changed in media and library

| Rust | Blood |
|---|---|
| `studio_media::{compute_peaks, time_stretch, ..}` | `media.signal`, a package without capabilities |
| `edit::{AudioDoc, EditSession, apply_op}`, `pitch::PitchDoc` | `media.edit` and `media.pitch`, without capabilities too. Reading and saving files is in `media`: `load_audio`, `save_session`, `open_voice`, `save_render` |
| one `AudioEditError` | `media.edit.AudioEditError` and `media.pitch.PitchError` for the audio, `media.AudioFileError` for the files |
| `Arc<PitchTrack>` in a `PitchDoc` | a field. For undo keep the `sheet()` and `restore` it |
| a thread per channel for noise reduction | one thread, with the same processor time |
| `walkdir` and its order | the order of a scan is the one of the file system |

### What changed in analysis

| Rust | Blood |
|---|---|
| everything in one crate | `analysis` reads files, keeps the cache and scans folders. The rest works on buffers, in packages without capabilities |
| `AnalysisCache::get_or_analyze` returns `(Arc<Analysis>, bool)` | `CachedAnalysis { analysis, hit }` |
| `analyze_folder` reports each file as soon as those before it are done | it reports after every group of 32 files, in the same order |
| of several chord loops that cover a song equally well, any one, from run to run | the one heard first |

## Taken

A task is taken when its branch is on `origin` or it is listed here. Add a line when you start one.

| Task | Branch |
|---|---|
| The device driver for C2 | `port/audio-io` |
| A3, A4, the compressor of B1 | `port/plugin-kit` |
| The rest of B1, and B12 | `port/effects-a` |
| B4 | `port/reverbs` |
| B3, B10 | `port/instruments-a` |
| B2, B13 | `port/effects-b` |
| B6, B7 | `port/synths-a` |
| B16, C4 | `port/analysis` |
| C1 | `port/engine` |
| C2 | `port/engine-driver` |
| C3 | `port/project` |
| B8, B5 | `port/synths-b` |
| D1 | `port/state` |
| B18 | `port/flp` |
| B14 | `port/presets` |

## Order

```mermaid
graph TD
    utils --> plugin
    serde --> plugin
    plugin --> core
    plugin --> dsp["dsp, kit"]
    dsp --> families["processor families"]
    families --> builtins["builtins catalog"]
    core --> osp["project: .osp"]
    core --> media
    core --> compose
    core --> ui
    media --> analysis
    compose --> analysis
    core --> engine
    builtins --> engine
    engine --> project["project: the rest"]
    media --> project
    project --> state
    project --> hosting
    analysis --> control
    project --> control
    control --> mixassist
    mixassist --> reference
    reference --> mcp
    hosting --> mcp
    ui --> editors
    state --> editors
    ui --> panels
    state --> panels
    editors --> app
    panels --> app
    control --> app
    hosting --> app
```

## Tasks

Tasks of one wave touch no common folder, so they can run at the same time. Two files are shared by design and only ever grow by a line or two: `daw/plugin/builtins/{any_processor,catalog}.blood` (one entry per processor) and `daw/parity.sh`. Merge conflicts there are solved by keeping both sides.

### Wave A: the ground

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| A1 | `core`: model, edits, inverses, queries, controllers, kits, racks | 18,056 | 174 | plugin |
| A2 | `project` `.osp`: `io/{load,save,refs,resolve,migrate}`, plus `library/src/packs.rs` | 2,086 | 32 | A1 |
| A5 | The rest of `library`: scan, search, favourites | 1,618 | 27 | A2 |
| A3 | Rest of `builtin/dsp`, `instrument`, `dynamics_kit`, `sample_kit`, `display`, `metered`, `probe`, the shared tests in `builtin/*.rs` | 6,500 | 60 | done parts |
| A4 | `layout` and `visual`, layouts of the three ported processors | 2,900 | 34 | plugin |

A3 comes before wave B: nearly every family uses something from it. A4 has to fix the shape of layouts before the families write theirs.

### Wave B: processors

Each family is a package of its own under `daw/plugin/<family>`, sound, parameters, layout and tests together.

| Task | Families | Lines | Tests |
|---|---|---:|---:|
| B1, done | multiband, limiter, maximizer, compressor, deesser, gate, chorus, flanger, phaser, tremolo | 4,868 | 80 |
| B2, done | filter, eq, filament | 5,874 | 45 |
| B3 | sampler, pads, slicer, drums, kick (done) | 3,623 | 36 |
| B4 | reverb, plate, spring, shimmer, convolver, undertow (done) | 5,560 | 69 |
| B5, done | prism | 6,532 | 49 |
| B6, done | wavetable with its file reader, xenology | 7,348 | 45 |
| B7, done | atlas, stack | 7,147 | 41 |
| B8, done | weave, tideline | 4,933 | 45 |
| B9, done | slackline, drawbar, bellwood, tines | 6,373 | 73 |
| B10 | thump, stepbass, strand, hexfm, fm, triosc, grain, grainhaze (done) | 4,991 | 42 |
| B11, done | vocoder, formant, pitch_corrector, pitch_shifter, shift, descant, tuner | 8,132 | 101 |
| B12, done | distortion, waveshaper, grit, crusher, tape, transient, doubler, stereo, trisquash | 5,180 | 89 |
| B13, done | stutter, dustdeck, floorline, rotary, ducker, rider, visualizer | 5,579 | 80 |
| B14, done | `preset`: the preset format, the browser index and the factory presets | 15,747 | 38 |

How the factory presets are stored and changed is in [porting.md](porting.md#factory-presets).

### Wave B, beside the processors

These need only `core`.

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| B15 | `media`: decode, encode, stretch, peaks, pitch, edit | 6,329 | 81 | A1 |
| B16 | `compose` | 6,674 | 59 | A1 |
| B17 | `ui`: blood kit, theme, controls, icons | 12,575 | 53 | A1 |
| B18, done | `project/io/flp`: FL Studio import | 5,543 | 29 | A2 |
| B19 | `host-common`, `host-clap`, `host-vst3`, `host-au` | 7,515 | 27 | plugin |

How a gpui view becomes a Blood view is in [porting-ui.md](porting-ui.md).

Hosting needs no C, see [daw/hosting](../daw/hosting/README.md). A trait in Blood cannot ask for services, and a hosted plugin needs some, so `hosting.Processor` enters the engine as its own case of the enum of processors. `daw/hosting/run.sh compare` compares it with the Rust hosts.

### Wave C: engine and project

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| C1 | `engine/renderer`, `voice`, `mixer` without their tests' long tail, and the engine types of `core` | 7,900 | 110 | A1, builtins |
| C2 | `engine` driver and export with their tests, and the hosted plugins as `Guests`. The rest came with C1 | 7,700 | 114 | C1 |
| C3 | `project`: compile, midi, history, processors, package, presets, templates, controller, settings | 9,500 | 100 | A2, C1, B15 |
| C4 | `analysis` | 9,005 | 72 | B15, B16 |
| C5, done | `hosting` | 3,564 | 18 | B19, C3 |

### Wave D: the shared model of the app

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| D1, done, with the first panels in `daw/app` | `state` | 7,977 | 55 | C3 |
| D2, done | `control`: command, view, model, protocol, error, library, hints | 6,900 | 20 | C3, C4 |
| D3, done | `control`: apply | 8,445 | 53 | D2 |
| D4, done | `control`: session, render, chop, query, catalog | 8,500 | 73 | D2 |

### Wave E: views and tools

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| E1, done | `editors/shared` | 11,542 | 70 | B17, D1 |
| E2, done | `editors`: playlist, pitch_editor, piano_roll, audio_editor, automation | 11,200 | 81 | E1 |
| E3, done | `panels/param_editor` | 12,255 | 42 | B17, D1, A4 |
| E4, done | `panels/channel_rack`, `mixer` | 10,528 | 60 | B17, D1 |
| E5 | `panels`: browser, toolbar, controllers, performance, presets, dialogs | 9,600 | 36 | B17, D1 |
| E6, done | `mixassist`, `reference` | 7,791 | 33 | D3, D4 |
| E7, done | `mcp`: backend, config, server, paths and `tools` | 10,439 | 32 | D3, D4, E6 |
| E8, done but for a part of `live.rs` | `mcp/tests` | 14,446 | 233 | E7 |

### Wave F: the app

| Task | Content | Lines | Tests | Needs |
|---|---|---:|---:|---|
| F1 | `app/components/workspace` without tests | 8,000 | 0 | E1 to E5 |
| F2 | `app/control_server`, commands, keymap, menus, audio, autosave, startup | 11,800 | 100 | F1, D3 |
| F3 | workspace tests, packaging, removal of `crates/` | 5,100 | 78 | F2 |

Test counts of tasks that split a crate are estimates; the counts per crate are exact:

| Crate | Tests | Crate | Tests | Crate | Tests |
|---|---:|---|---:|---|---:|
| plugin | 990 | core | 174 | state | 55 |
| mcp | 265 | project | 164 | ui | 53 |
| engine | 224 | editors | 151 | library | 29 |
| app | 182 | control | 146 | mixassist | 25 |
| panels | 138 | analysis | 72 | hosting | 18 |
| media | 81 | compose | 59 | utils | 18 |
| host-clap | 9 | host-vst3 | 9 | reference | 8 |
| host-au | 5 | host-common | 4 | | |

## Open questions

- Audio devices: no package that comes with Blood 0.0.26 mentions CoreAudio. `port/audio-io` writes the driver that Rust gets from cpal.
- Saved projects must stay readable by the released Rust app for as long as both exist, so a change of the format waits until the end of the port.
