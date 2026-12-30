# Audio devices

Sound in and out for Blood programs, with no C. One API covers CoreAudio on macOS, ALSA on Linux and WASAPI on Windows. Provide `audio_io.SystemAudio` in `main`, with the C services it lists.

| File or folder | Holds |
|---|---|
| `stream.blood` | `AudioHost`, the service that lists devices and opens streams. `Stream`, `StallCheck`, and `open_output_or_default`. |
| `device.blood` | `Device`, `StreamConfig`, `StreamInfo`, `BlockInfo` and `AudioError`. |
| `opening.blood` | `OpeningInput`: an input that opens on a thread nobody waits for. |
| `capture.blood` | `CaptureQueue` and `Take`: a recording that starts exactly where playback did. |
| `fake.blood` | `FakeHost` and the layer `FakeAudio`: made-up devices for the tests of other packages. |
| `macos/`, `linux/`, `windows/` | One host each. |
| `examples/player/` | 64 synth voices and a reverb, with the measuring tools. |
| `examples/launcher/` | An executable that only loads a library and calls it. |

## The callback

The app's callback is safe Blood. Shortened from `examples/player/callback.blood`:

```blood
@c_fn("rtaudio_render")
pub fn render_callback(state: u64, mut out: [f32], info: audio_io.BlockInfo) -> u32 {
    match std.hot.try_box_lease<Engine>(state, ENGINE_KEY) {
        .Claimed(pair) => {
            let (lease, engine) = move pair
            engine.process(mut out)
            std.hot.box_restore(move lease, move engine)
            1
        }
        .Busy | .Invalid => 0
    }
}
```

- The audio thread owns the engine. It lives in a shared `std.hot` box and C holds only a `u64` handle. A handle that is stale, or in use on another thread, is refused.
- Commands go in through one `Spsc`, used boxes come back through a second one, and meters come out through `Latest`.
- The audio thread never frees. To replace a table, the main thread sends a box, and the callback swaps the contents and sends it back.
- The host writes silence into the buffer before it calls the app, so every failure is silent.
- The first callback on each new thread plays silence and does not call the app. Blood allocates its thread-local storage there.

`BlockInfo.time_ns` is when the block plays or was captured, on the clock of `std.perf.now_ns`. MIDI events use the same clock.

## What differs between systems

| | macOS | Linux | Windows |
|---|---|---|---|
| Who runs the callback | CoreAudio's thread | Our thread, `SCHED_FIFO` | Our thread, MMCSS "Pro Audio" |
| Priority refused | Does not happen | Runs on, `realtime_denied` | Runs on, `realtime_denied` |
| Another sample rate, output | CoreAudio converts | The `plug` device converts | WASAPI converts |
| Another sample rate, input | Runs at the device's rate | The `plug` device converts | WASAPI converts |
| Small buffers | Set on the device | Set on the device | `IAudioClient3`, or else the normal shared period |
| After an underrun | Goes on, `overloads()` | Recovers, `overloads()` and `gap` | Goes on, `overloads()` and `gap` |
| Format change | Goes on | Not reported | Silent until reopened |
| Device list | Notices | inotify on `/dev/snd` | `IMMNotificationClient` |

On Linux an ordinary user gets real-time priority only when the system's limits allow it. RealtimeKit over D-Bus is not used. PipeWire is reached through its ALSA plugin.

## Numbers on macOS

Apple M6, 12 cores, built-in speakers, 48 kHz, 64 frames, so the budget is 1333.3 us per callback. Eight busy threads burn CPU and allocate. `examples/player/scripts/measure.sh` prints every number in about a minute, at -100 dB. Percentiles come from a histogram with 1 us steps, so they are upper bounds.

| Metric | 30 December 2026 |
|---|---|
| Seconds, busy threads | 30, 8 |
| Callbacks | 22,501 |
| p50, p99, p99.9 | 24, 37, 104 us |
| Max | 119 us |
| Callbacks over budget | 0 |
| Gaps in the sample clock | 0 |
| Overload notices from CoreAudio | 0 |
| Heap allocations counted by Blood | 0 |
| Commands applied, refused | 25,521, 0 |
| Snapshots read, torn | 12,341, 0 |
| C control callback: callbacks, gaps | 22,501, 0 |

These are runs of the spike, before the code moved here. Its first callback was not silent yet.

| Metric | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 |
|---|---|---|---|---|---|
| Built as | executable | executable | dynamic library | executable | executable |
| Seconds, busy threads | 30, 8 | 30, 8 | 30, 8 | 15, 32 | 30, 8 |
| Callbacks | **13,781** | 22,500 | 22,502 | 11,252 | 22,510 |
| p50 | 24 us | 23 us | 20 us | 24 us | 24 us |
| p99 | 37 us | 28 us | 31 us | 34 us | 37 us |
| p99.9 | 115 us | 38 us | 43 us | 52 us | 108 us |
| Max | **2307 us** | 116 us | 127 us | 112 us | 142 us |
| Callbacks over budget | **1** | 0 | 0 | 0 | 0 |
| Gaps in the sample clock | **13** | 0 | 0 | 0 | 0 |
| Overload notices from CoreAudio | **30** | 0 | 0 | 0 | 0 |
| Heap allocations counted by Blood | 0 | 0 | 0 | 0 | 0 |
| Commands applied | 19,261 | 23,869 | 25,783 | 13,408 | 26,556 |
| Commands refused, queue full | **1,250** | 0 | 0 | 0 | 0 |
| Snapshots read, torn | 7,355, 0 | 11,540, 0 | 12,468, 0 | 6,468, 0 | 12,843, 0 |
| C control callback: gaps | not run | 0 | 0 | 0 | 0 |

Device latency is 108 frames plus the 64-frame buffer, 3.6 ms in total.

`watch-callback.c` wraps the callback and counts calls to the allocator, to locks and to anything that blocks. In 3,001 callbacks it saw one `malloc`, in callback 1. The first sound came in callback 2.

### Stalls

Three earlier runs on the same day lost audio, with 32, 40 and 51 gaps. `control.c` ran beside them: a C callback that only writes silence, on the same device at the same time. It had 33, 33 and 51 gaps in those runs, and one of its callbacks came 3.1 s late. So those stalls came from the machine, where a virtual machine was running four CI jobs. With the virtual machine stopped, the run in the table had none. Run 1 of the spike had no control, so its cause is unknown. It did not come back: the engine played the two demos through this package in 12 runs of 60 s, see [the engine](../engine/README.md#on-a-device). `control.c` ran beside them and had no gap either.

### Reaching the state from the callback

| Way | Time per callback |
|---|---|
| `std.hot.try_box_lease` with a constant key | 3.6 ns |
| `std.hot.try_with_box_mut` | 176 ns |
| The whole 64-voice engine block, for scale | 22.4 us |

## Traps

| Program | A trap in the callback |
|---|---|
| Executable | Prints `blood trap: bounds_check in rtaudio:rtaudio.trap_on_purpose at daw/audio-io/examples/player/engine.blood:75: index 0 out of bounds for len 0` and exits with code 101. |
| Dynamic library | The callback returns 0 and the process lives. The driver plays silence, never calls the app again and sets `callback_failed`. |

The second row was tested with an index out of bounds and with an integer overflow. After each one a new stream opened and ran. The engine that trapped is lost, because its box stays claimed: the app has to build a new one from the project.

So the app ships as a dynamic library with a small launcher, [daw/app/launcher](../app/launcher/main.blood). The behaviour is documented in Blood's `docs/guide/ffi.md`: "Native `staticlib`/`cdylib` (except `signal_safe`) return 0 on trap". The same line names `blood_last_trap_code()`, which would give the reason. This code does not use it yet.

## Tested how

| System | What ran |
|---|---|
| macOS | The speakers at -100 dB, for the numbers above. Device loss, with a private aggregate device that the test makes and destroys. Input, inside the process through CoreAudio's generic output unit: every sample arrived unchanged. |
| Linux | ALSA's `file` and `null` plugins, in CI and on arm64 in a virtual machine: every output sample reaches a file in order, and every input sample comes back from one. The machine had no sound card. |
| Windows | The CI runner: finding devices, notices, the thread and the refusal of a missing device. The runner has no sound device, so no stream has played. The arithmetic and the sizes of C structures are tested alone. |

Never run on hardware:

- A microphone or line input on any system. macOS asks a person for permission first, and `AudioOutputUnitStart` waits for the answer. So a window calls `start_input`, never `open_input`. That the rest of CoreAudio stays usable during the question is not tested. A bundled app needs `NSMicrophoneUsageDescription`.
- A USB interface, and pulling one out during playback.
- A Linux sound card. So hot plug, and recovery from an underrun, have not run either.
- Any Windows sound device: output, input, small periods, and losing a device.
- Buffers below 64 frames on macOS, and runs longer than 30 s.

## Left to the app

WAV files, the folder for takes, and the ring that carries monitored input into the engine stay with the app. The Rust app has them in `input.rs` and `monitor.rs`.

## Limits met in Blood 0.0.26

No miscompile and no compiler bug turned up. These are refusals and gaps that shaped the code. Messages are quoted from `blood check` and shortened.

| Minimal case | What happens | Do this |
|---|---|---|
| `type Words = [u64; 4]` | "needs a rule after `where`". There are no plain type aliases. | Write the type out, or wrap it in a struct. |
| `if s.with { x => x == 3 } { .. }` | "trailing brace closure cannot be written unparenthesized in a condition" | `if (s.with { x => x == 3 }) { .. }` |
| `priv fn peek(at: u64) -> u32 { provide { std.Unsafe } { .. } }` | "cannot provide `std.Unsafe` outside `std`". Only `main`, tests, and `@export` or `@c_fn` functions without `needs` can. | Give helpers `needs { std.Unsafe }`. |
| `let .Ok(x) = make() else { return 1 }`, when `.Err` holds a linear value | "a `linear` value must be consumed exactly once" | `match`, and consume the value in the `.Err` arm. |
| `fn fill(mut t: Table)` in an `extern service`, when `Table` has a `CFn` field | "does not cross to C: C could overwrite a handle such as `std.ffi.CFn`" | Drop `mut`, or make the field a `u64`. |
| `@derive(Clone)` | "non-linear types implement Clone automatically" | Remove it. |

These have no error message:

- `std.hot.try_with_box_mut` hashes the type's name on every call, about 170 ns here. Use a constant `BoxKey` in a callback.
- The first Blood callback on a new thread allocates once, when the thread's copy of Blood's thread-local storage is made.
- In `pkg/audio`, the oscillator step (`PolyBlepOsc.step`) and the reverb assume 48 kHz (`SR_F32` in `core/buffer.blood`). A DAW needs them to take a rate.

CoreAudio may call a listener after it was removed. The checked handle makes that harmless.
