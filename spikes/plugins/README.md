# Plugin hosting in Blood

- CLAP: works. Hosts three clack example plugins made in Rust, and one plugin made in Blood.
- VST3: works. Hosts three plugins from Steinberg's C++ SDK 3.8.1, with five audio classes in them.
- Audio Units: works. Hosts two of Apple's effects (AUDelay, AULowpass) and the instrument DLSMusicDevice.
- Plugin windows: work for CLAP and VST3. The window of an Audio Unit was not tried.
- Scan in a child process and sandbox with shared memory: work.
- Hosting needs no C file. Making a CLAP plugin needs one of 17 lines.

Everything ran with Blood 0.0.26 on an Apple M6 with macOS 27, offline, without sound output. Linux and Windows were not tried.

## Run it

```sh
./run.sh            # builds, checks, lints, tests, then hosts every plugin: about 10 seconds
./run.sh compare    # process calls, saved state and sandbox against the Rust hosts: about 70 seconds
```

No plugin is installed on this Mac in the standard folders. The proof reads test plugins from `/Volumes/predator/openstudio/tmp/plugin-hosts/test-plugins`, where an earlier project built them. Set `PLUGHOST_PLUGINS` to use another folder. Without one, `run.sh` still covers CLAP with the plugin in `fixtures/` and Audio Units with Apple's own, but no VST3.

`blood test` covers the same without the third-party plugins. All 16 tests also pass with `blood test --asan`.

## What each plugin goes through

`prove` in [proof.blood](src/proof.blood) runs these steps on every plugin and stops at the first wrong one:

1. Load the file, list its plugins, create one, read its parameters and the text of a value.
2. Activate at 48 kHz with 128 frames. Render 400 blocks with a note held, or with a sine for an effect. An instrument must be silent before the note.
3. Save the state, move a parameter with an event, check that the state differs, load the old state, check that the value and the whole state are back.
4. Deactivate, activate at 44.1 kHz with 256 frames, render again, close.

The note goes in at frame 17. The Rust polysynth sounds at frame 17 exactly and the SDK synth at frame 18, so event offsets arrive.

## Numbers

Blocks of 128 frames at 48 kHz, which last 2,667 µs. Both hosts load the same plugin files. `compare.py` runs them in turns, each run in a new process. Calls in process are the lowest mean of 15 rounds of 3,000 calls. The clock ticks every 42 ns, so a few nanoseconds of difference mean little. Earlier runs gave the same picture within 10 points, and AGain was 15% to 17% slower in every one, which is about 25 ns.

| Plugin, in process | Rust ns | Blood ns | Change | Allocations, Rust and Blood | Same saved state |
|---|---|---|---|---|---|
| ClapTone.clap | 338 | 298 | -12% | 0, 0 | yes |
| clack-plugin-gain-gui.clap | 69 | 72 | +4% | 0, 0 | yes |
| clack-plugin-gain.clap | 65 | 59 | -9% | 0, 0 | yes |
| clack-plugin-polysynth.clap | 127 | 119 | -6% | 0, 0 | yes |
| adelay.vst3 | 181 | 209 | +15% | 0, 0 | yes |
| again.vst3 | 147 | 170 | +16% | 0, 0 | yes |
| note-expression-synth.vst3 | 1446 | 1540 | +7% | 0, 0 | yes |
| aufx:dely:appl | 752 | 795 | +6% | 0, 0 | yes |
| aufx:lpas:appl | 393 | 402 | +2% | 0, 0 | yes |
| aumu:0x646c7320:appl | 7792 | 8701 | +12% | 0, 0 | yes |

"Same saved state" compares the bytes `save` gives for a new plugin, so projects from the Rust app can open in the Blood one. Allocations are those of the host on the audio thread, over all 45,000 calls. What a plugin allocates by itself is not in there, on either side.

The sandbox renders AULowpass in a helper process. Both threads have realtime scheduling. "Back to back" sends the next block at once, so nobody sleeps. "Paced" waits for each block period as an audio device does, so the helper sleeps and has to wake. The table has three runs of `compare.py`, each the median of three rounds of 3,000 blocks. Other builds ran on the machine during the third.

| Sandbox, µs | Rust, three runs | Blood, three runs |
|---|---|---|
| Back to back, median | 0.75, 1.00, 0.96 | 0.83, 0.92, 1.17 |
| Back to back, p99 | 0.83, 1.08, 1.08 | 0.92, 0.96, 1.25 |
| Paced, median | 8.2, 8.0, 17.4 | 6.9, 7.7, 18.2 |
| Paced, p99 | 19, 26, 31 | 21, 31, 79 |
| Paced, longest | 31, 60, 93 | 39, 60, 88 |

A paced round trip takes 0.3% of a block in the quiet runs, and its p99 in the worst run took 3%. The p99 of Blood was higher than that of Rust in all three runs. I did not look for the cause. The Rust sandbox does more per block: it has a ring of eight blocks, a sidechain and a control channel.

| Child process | Result |
|---|---|
| Scan of one file, with process start | 2 to 5 ms for these plugins |
| Plugin that aborts while it loads | "the plugin crashed with signal 6", the scan goes on |
| Plugin that hangs while it loads | ended after the timeout |
| Plugin that aborts inside a block | the block fails, the app goes on and starts a new helper |

## Design for the real package

One package, `plugin_host`, over the packages here. `native` (memory, atomics, loader, COM, shared memory) and `plugabi` (C layouts) can move over as they are.

Traits cannot need services, and every call into C needs one. So the engine cannot have a `Processor` trait that a hosted plugin implements. It holds an enum:

```blood
pub linear enum Plugin {
    Clap { module: clap.Module, instance: clap.Instance }
    Vst3 { module: vst3.Module, instance: vst3.Instance }
    AudioUnit { instance: au.Instance }
    Sandboxed { helper: Sandbox }
}

pub layer Native = { clap.Native, vst3.Native, au.Native, cocoa.AppKit }

pub fn list(path: str) -> Vec<Descriptor> needs { Native, std.Unsafe } fails { HostError }
pub fn scan(helper: str, path: str, timeout_ns: u64, env: Option<Vec<str>>) -> Scanned needs { std.sys.Process } fails { std.sys.IoError }

pub fn Plugin.open(path: str, id: str) -> Plugin needs { Native, std.Unsafe } fails { HostError }
pub fn Plugin.activate(mut p: Plugin, setup: Setup) needs { Native, std.Unsafe } fails { HostError }
pub fn Plugin.process(mut p: Plugin, input: ([f32], [f32]), mut left: [f32], mut right: [f32], events: [Event]) -> bool needs { Native, std.Unsafe }
pub fn Plugin.save(p: Plugin) -> Option<Vec<u8>> needs { Native, std.Unsafe }
pub fn Plugin.load(p: Plugin, state: [u8]) -> bool needs { Native, std.Unsafe }
pub fn Plugin.next_change(p: Plugin) -> Option<Change> needs { Native, std.Unsafe }
pub fn Plugin.open_view(p: Plugin, parent: cocoa.Object) -> View needs { Native, std.Unsafe } fails { HostError }
pub fn Plugin.deactivate(mut p: Plugin) needs { Native, std.Unsafe }
pub fn Plugin.close(move p: Plugin) needs { Native, std.Unsafe }
```

All of these exist in [plugin.blood](src/plugin.blood) and [scan.blood](src/scan.blood), except the `Sandboxed` case, which is a type of its own here ([sandbox.blood](src/sandbox.blood)).

What to add or change:

- Split `Plugin` into a main thread half and an audio thread half, as the Rust hosts do. Here one value has both. The halves would share a `native.Pool` by address, and `close` would take both. This split is a plan and was not tried.
- Keep callbacks as they are: each one adds to a counter or pushes to a ring in C memory, and returns. None of them locks or allocates, so a plugin may call them on any thread. The main thread reads the counters from its timer.
- In a window made with `pkg/ui`, declare `View.surface(key, slot_id, w, h)`, read its rectangle from `Scene.surface(slot_id)`, and add the plugin's parent view to the shell's content view there. The slot exists in `pkg/ui`. Putting a plugin in it was not tried.
- Give the sandbox what [crates/hosting](../../crates/hosting) has: the ring of blocks, a control channel for state and windows, and a restart with the last state.

## Where C is needed

Hosting needs none. A `.clap` file must export `clap_entry`, which is data, and a Blood library exports functions only. The test plugin therefore has [entry.c](fixtures/clap-tone/entry.c), linked with a Blood static library by `clang -bundle`. This matters only for making CLAP plugins. The entry points of a VST3 plugin are functions, so C should not be needed there. No VST3 plugin was made to check that.

## Limits hit

No compiler crash and no wrong code came up. These are refusals and gaps in 0.0.26, each with the smallest case.

**A library cannot export data.** Even a C file inside the package does not help: `nm` on the result shows `_data_fn` and no `_data_entry`.

```blood
// package.blood: ffi: Ffi { symbols: ["data_*"], common: Link { c_sources: ["entry.c"] } }
// entry.c:       __attribute__((visibility("default"), used)) const int data_entry = 7;
@export("data_fn") pub fn answer() -> i32 { 42 }
```

**Traits cannot need services.** `old_syntax: trait method render cannot declare needs`.

```blood
trait Render { fn render(mut r: Self) -> bool needs { S } }
```

**`match` cannot change a payload in place.** A linear enum has to be taken apart with `match move` and put back in every arm. The timings above include this, so it is a matter of code length and not of speed.

```blood
fn bump(mut p: P) { match p { .A { mut n } => { n += 1 } } }
```

**Atomics at an address are closed to packages.** `std.rt.atomic_load_at` answers `unbound_name`, and `std.sync.Atomic` cannot be placed in memory C chose. The `__atomic_load_4` family in libSystem does the job through `extern service`. Each access is then a function call.

**No `offset_of`.** Fields that change per block are written by a byte offset kept in a constant, such as `PROCESS_FRAMES`. The layout tests in `abi/` guard the struct sizes.

**No `CStr` from an address.** A `const char *` inside a C struct is read with `strnlen` and `memcpy` (`native.text_at`).

**The handles of `pkg/objc` are sealed.** A plugin gives and takes an `NSView *` as a number, and a number can become a receiver only inside the closure of `objc.with_receiver`, never a handle to keep. The `cocoa` package here has its own `@repr(transparent)` handle.

**`@objc_class("NSView")` needs the framework at link time**, and a package with `frameworks` cannot become a static library. So `cocoa` lists none, and whoever links it adds AppKit.

**A block that changes the caller's locals cannot go to a parameter with a `from` limit** when it takes a `mut` slice: `block_expand`. Leaving `from` out works.

```blood
@inline fn each(run: (mut [u8]) -> bool from { run }) -> bool { let b: [u8; 4] = [0; 4]; run(mut b) }
fn use_it() -> u64 { let n: u64 = 0; let _ = each({ mut b => { n += b.len(); true } }); n }
```

**A process timeout is an `IoError` with kind `TimedOut`.** `Output.timed_out` stays false in `run_status`.

**A failure that reaches the end of `main` prints its type only**, as in `blood failure: lim.Reason`. `main` has to catch it to show the reason.

**A trap inside a callback ends the process**, as a panic in an `extern "C"` function does in Rust. Callbacks must check what a plugin gives them and never index or overflow on it.

## What worked well

- `@indirect fn process(fp: u64, plugin: u64, process: u64) -> i32` calls any function in a C table or a vtable. With `mut info: ParamInfo` C fills a Blood struct directly.
- `@c_symbol("x") fn x() -> std.ffi.CFn<fn(..)>` gives the address of a `@c_fn("x")` to put in a table. The compiler compares the two signatures and refuses a mismatch with `extern_signature`.
- A COM object is a `@repr(C)` struct that starts with a vtable address. [com.blood](native/com.blood) has one `queryInterface` for all of them, in 95 lines.
- Calling an own `@c_fn fn render(mut s: Synth, mut left: [f32])` through `@indirect` with plain addresses turns C memory into typed references without a copy. The test plugin renders this way.
- `linear struct` made it an error to forget `close` on a plugin, module, view or mapping, also on failure paths. It found one leak in this code.
- The borrow checker refused a block that used one buffer as input and output.
- Callbacks work on threads that Blood did not start, with allocation ([thread_tests.blood](src/thread_tests.blood)).
- A C variadic function is declared with `...mode: u32`, as `shm_open` is here.

## Size of the port

| Part | Rust, source | Rust, tests | Blood in this spike |
|---|---|---|---|
| host-common | 590 | 0 | 79 |
| host-clap | 1,850 | 83 | 701 |
| host-vst3 | 2,647 | 180 | 943 |
| host-au | 2,035 | 130 | 362 |
| hosting, with sandbox | 2,524 | 1,040 | 608 |
| C layouts | in clap-sys, clack and vst3 | | 627 |
| Memory, loader, COM and AppKit | in std, libc and objc2 | | 391 |

The five crates are 11,079 lines. My estimate for all of it in Blood is 12,000 to 13,500 lines: about the same for the hosts and their tests, plus 1,500 to 2,000 for layouts and helpers that Rust takes from crates.

The Rust hosts do these things and the spike does not:

- Sidechain inputs, note expressions with glides, and pitch bend.
- VST3: `IMessage` and `IAttributeList` from `IHostApplication::createInstance`, and `IMidiMapping`. A plugin that asks for a message here gets "no interface". The SDK's AGain still ran.
- Audio Units: tempo and position for the plugin, parameter texts and units, and the Cocoa view.
- Resizable plugin windows, and timers for them. `resizeView` stores the size and nothing uses it.
- The catalog of scanned plugins, and everything in the sandbox beyond one block at a time.
- Linux and Windows.
