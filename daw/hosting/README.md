# Plugin hosting

Hosts CLAP, VST3 and Audio Unit plugins from Blood, without C. Project files, plugin ids, state and the scan cache are those that the Rust version of the app wrote. Rust stands for the code that Melorrhagia took over from FeatherDAW. The last commit with it is `43238920`.

| Folder | Package | Holds |
|---|---|---|
| `daw/host-abi` | `plugabi` | C layouts of the CLAP and VST3 headers |
| `daw/host-native` | `native` | Memory at fixed addresses, atomics on it, COM, loading, shared memory, wake-ups, threads |
| `daw/host-cocoa` | `cocoa` | The few AppKit calls a plugin window needs |
| `daw/host-window` | `window` | A window for a plugin's interface on macOS, X11 and Windows |
| `daw/host-common` | `host` | Descriptors, folders, loaded files, parameter changes |
| `daw/host-clap`, `host-vst3`, `host-au` | `host.clap`, `host.vst3`, `host.au` | One format each |
| `daw/hosting` | `hosting` | Scanner, catalog and its cache, both halves of a plugin, sandbox |
| `daw/hosting/helper` | `hosting.helper` | `melorrhagia-plugin-host`, the program that scans and hosts for the app |
| `daw/hosting/proof` | `hosting.proof` | The command that hosts real plugins |
| `daw/hosting/fixtures` | `tone`, `clap_tone`, `vst3_tone` | A small synth, as a CLAP and as a VST3 plugin |

## Use it

```blood
let catalog = hosting.scan(.Child { program: native.executable_path(), force: false })
let plugins = hosting.plugins_of(catalog, .Some(hosting.Sandbox { helper, by_default: false }))
let modules = host.Modules.new()
let (processor, controller) = plugins.create(mut modules, config, setup)?
```

`main` provides `hosting.Native` once, and hands its arguments to `run_scan_child` and `run_sandbox_helper` before anything else: the program is its own scanner and helper. The app is a library and cannot be that, so it uses `melorrhagia-plugin-host`, which every package has: `hosting.helper_of(program)` finds it. Give the path to `.Child { program }` and to `Helper { program }`.

- `Processor` belongs to the audio thread: `process`, `reset`, `set_param`. It takes no lock and allocates nothing, and neither do the callbacks a plugin may make there. They write to a queue in C memory.
- `Controller` belongs to the main thread: parameters, texts, state, window. Call `idle` often.
- Close both on the main thread, and `modules` last.

A trait in Blood cannot ask for services, and every call into a plugin needs one. So `hosting.Processor` does not implement `plugin.Processor`. The engine gets it as a case of its own in the enum of processors. `Processor.process` takes the same `plugin.Block` and outputs, so that case only passes them on.

## Check it

```sh
blood test native host host.clap host.vst3 host.au hosting
daw/hosting/run.sh            # hosts real plugins, about 20 seconds, windows open for a moment
```

The tests need no installed plugin and no display: the fixtures are built into them. Tests of Apple's units and of windows run on macOS only. `run.sh` also hosts what is in the folder `HOSTING_PLUGINS`. It installs nothing, plays no sound and leaves the plugins as they are.

Before the Rust hosts were removed, a comparison checked that both languages give the same descriptors, parameters, value texts, saved states and sound, and write the same catalog file. The sound was that of 240 blocks with a note, pitch bend, the three note expressions, a parameter change and both ways to end a note.

Measured on 30 December 2026 on an Apple M6 with macOS 27, blocks of 128 frames at 48 kHz. Each number is the lowest mean of 22 rounds of 3,000 calls, all programs in turns. The clock ticks every 42 ns, and 128 frames last 2,667 µs. The last column is a build with `--lto thin`, which the packages do not use yet.

| Plugin, in process | Rust ns | Blood ns | Change | With `--lto thin` | Same results |
|---|---:|---:|---:|---:|---|
| ClapTone.clap | 315 | 324 | +3% | 315 | 15 of 15 |
| clack-plugin-gain-gui.clap | 63 | 60 | -5% | 49 | 9 of 9 |
| clack-plugin-gain.clap | 61 | 56 | -8% | 48 | 9 of 9 |
| clack-plugin-polysynth.clap | 119 | 121 | +2% | 112 | 9 of 9 |
| adelay.vst3 | 170 | 175 | +3% | 168 | 12 of 12 |
| again.vst3 | 136 | 143 | +5% | 138 | 24 of 24 |
| note-expression-synth.vst3 | 1254 | 1272 | +1% | 1255 | 111 of 111 |
| aufx:dely:appl | 707 | 710 | +0% | 700 | 18 of 18 |
| aufx:lpas:appl | 369 | 371 | +1% | 359 | 12 of 12 |
| aumu:0x646c7320:appl | 5552 | 5554 | +0% | 5555 | 15 of 15 |

Neither side allocates in a block. The plugins write to the output of the block themselves, where Rust copied it for CLAP and VST3. They still get a copy of the input, because a plugin may write to it. What is left of the VST3 numbers are calls: `std.ffi.Ptr` and `MutPtr` check for `NULL` with a function that the compiler inlines only with link-time optimisation, about a dozen times in a block. An atomic access is a call too, but costs only 0.7 ns.

The catalog file of these 35 plugins, 13,506 bytes, is equal byte for byte, and each side reads that of the other.

## The sandbox

A plugin runs in a helper process on macOS and Linux. Each block goes through a ring in shared memory, and a futex or `__ulock` wakes the other side. State, texts, parameter changes and the window go over a pipe.

One block through AULowpass in a helper. "Back to back" asks for the next block at once, so nobody sleeps. "Paced" waits for each block period as a device does, so the helper has to wake. Lowest of 40 rounds of 3,000 blocks back to back, and of 6 paced, since a round on slow cores takes up to twice as long. The longest block is a single one and says little:

| aufx:lpas:appl, sandbox | Rust ns | Blood ns | Change |
|---|---:|---:|---:|
| back to back, mean | 688 | 577 | -16% |
| back to back, median | 708 | 583 | -18% |
| back to back, p99 | 709 | 625 | -12% |
| back to back, longest | 792 | 666 | -16% |
| paced, mean | 17537 | 18610 | +6% |
| paced, median | 19209 | 19417 | +1% |
| paced, p99 | 24875 | 24083 | -3% |
| paced, longest | 31750 | 34041 | +7% |

A paced block is mostly macOS waking the helper, 5 to 20 µs from one hour to the next. Three runs put the paced mean of Blood at 8% under Rust, 14% over and 6% over, so these numbers show no difference between the two.

The first try of these hosts had a worse p99 than Rust: 79 against 31 µs in its worst run. The time was split into steps in both languages, in two runs each. This was before the plugin rendered in the shared memory:

| Step of a paced block, µs | Rust median | Blood median | Rust p99 | Blood p99 |
|---|---:|---:|---:|---:|
| Write the block | 0.04 to 0.08 | 0.17 | 0.5 to 1.0 | 1.2 to 1.6 |
| From the wake-up call until the helper runs | 4.5 to 10.9 | 4.3 to 8.1 | 13.1 to 13.3 | 12.0 to 14.3 |
| Copy the input | 0.00 to 0.04 | 0.08 to 0.13 | 0.1 to 0.2 | 0.5 |
| The plugin | 0.7 to 1.6 | 1.1 to 1.8 | 2.2 to 6.0 | 5.6 to 6.4 |
| Take the output back | 0.1 to 0.3 | 0.3 to 0.4 | 0.2 to 0.4 | 0.7 to 0.8 |

- Most of a slow block is macOS waking the helper. That part is equal in both languages. It changes from run to run with the load of the machine: over 5 rounds in random order the p99 of Rust was between 16.6 and 25.2 µs, and that of Blood between 16.9 and 26.7 µs.
- The plugin renders in the shared memory: the hosts hand it addresses there, which needs no slice in Blood. That took a block back to back from 798 to 717 ns. `Blocks.render` never uses a length or an index from the memory that it did not limit, and the app copies out as many samples as it asked for, whatever the helper wrote.
- Most of the rest was the app waiting for the cache lines it writes the next block to, since the helper read them last: 207 of 720 ns, in Rust too. The app now takes them back while the helper renders, see `Blocks.fetch`. That made it 577 ns.
- After a raise each side only reads whether the other sleeps. It used to add 0 to that word, which took the line away from the core that spins on it: the mean back to back was 871 ns then, against 794 after, lowest of 8 rounds in turns.
- The app no longer clears the output before each block, only when a block is late. A helper without a window no longer starts AppKit. Neither changed the p99 by more than the noise.

## Windows

`daw/host-window` makes the window around the view of a plugin. `Controller.attend_editor(stage, letters, mut out)` runs in each turn of the app. `out` gets what the window heard: keys that go down and up, and when it takes or loses the keyboard. In a helper it travels over the pipe.

- macOS: the window is a subclass of `NSWindow` made at run time, because its `sendEvent:` has to see a key before the plugin does. It takes the keys in `letters`, and leaves them to the plugin when Cmd, Ctrl or Option is held or the first responder edits text. That is an editable `NSText`, or a view whose `selectedRange` has a place. A key that repeats plays once. Held notes end when the key comes up, Cmd goes down, the window loses the keyboard or `letters` is empty.
- macOS: `Stage` says whether the app is in front, whether its window shows, and the number of that window. A window is ordered above that number, which also works for the window of another process.
- Windows: the main window owns the window. Linux: nothing ties them together. On both the keys stay with the plugin.

`daw/host-window/plugin_window_tests.blood` tests this on macOS with windows that never show, and `proof window` with real plugins.

## Different from the Rust hosts

- CLAP and VST3 plugins with a second input get the sidechain. The Rust hosts gave them silence.
- VST3 windows open on Windows and Linux too, and CLAP plugins can be embedded there. Not tried with a real plugin.
- `Processor.tail` answers how long a plugin sounds after its input ends. The sandbox asks once, when the plugin loads.
- The channel to a helper is its standard input and output instead of a socket, with JSON instead of postcard. Both ends are always the same program.
- Closing a plugin in a helper waits for the helper, two seconds at most.
- A helper that hangs is ended at once.
- `accepts_notes` is missing, because no format reports it.

## Limits

- On Linux a crashed helper or scanner leaves no memory dump. The app waits for the process to end, and its channels stay open until a dump is written.
- Linux and Windows are compiled and tested in CI with the fixtures only. No plugin file was loaded there, no window opened, and nothing was timed. CI has no display and no installed plugins.
- The sandbox is off on Windows. Its parts are there: named memory, events, handles.
- The atomics of `native` are plain accesses with a fence on Windows, see `atomics.blood`.
- No commercial plugin was tried.
- Audio Units get no sidechain. Loop points are not reported to plugins.

## What Blood 0.0.26 cannot do here

- A library cannot export data, only functions. A `.clap` file must export `clap_entry`, so the test plugin has 17 lines of C, linked by `clang -bundle`. Hosts and VST3 plugins do not need that.
- `match` cannot change a payload in place. `Processor` and `Controller` therefore hold one list per format.
- `std.sync.Atomic` cannot live in memory that C chose, and a record with one does not cross to a `@c_fn`. `native` calls the `__atomic` functions of the system.
- A package with `frameworks` cannot become a static library, so `cocoa` lists none and the program that links it does.
- A Blood thread may move between threads of the system. Threads that render or block come from `pthread_create`.
