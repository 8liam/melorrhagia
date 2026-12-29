# Real-time audio in Blood

Verdict: works with limits. CoreAudio output, 64 synth voices, reverb, lock-free queues and CoreMIDI input all run in Blood 0.0.26 with no C in the program.

The limits that matter:

1. One of five long runs had a stall that is not explained. See "The run that went wrong".
2. A trap in the callback ends an executable. Shipped as a dynamic library, the same trap costs only the stream.
3. Real microphone capture is built and has not been run, because macOS would ask a person for permission.
4. Linux and Windows are designed on paper only.

## Run it

```sh
blood build --release     # builds the player
blood test                # 21 tests
scripts/measure.sh        # every number below, about a minute; sound is at -100 dB
blood bench               # cost of reaching the state from a callback
```

`scripts/measure.sh SECONDS BUSY_THREADS` changes the length and the load. The scripts folder holds two small C files, `watch-callback.c` and `control.c`. They are measuring tools, and the program does not use them.

## Numbers

Apple M6, 12 cores, built-in speakers, 48 kHz, 64 frames, so the budget is 1333.3 µs per callback. Eight busy threads burn CPU and allocate. The machine was also doing other work: its load average was between 16 and 42. Percentiles come from a histogram with 1 µs steps, so they are upper bounds.

| Metric | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 |
|---|---|---|---|---|---|
| Built as | executable | executable | dynamic library | executable | executable |
| Seconds, busy threads | 30, 8 | 30, 8 | 30, 8 | 15, 32 | 30, 8 |
| Callbacks | **13,781** | 22,500 | 22,502 | 11,252 | 22,510 |
| p50 | 24 µs | 23 µs | 20 µs | 24 µs | 24 µs |
| p99 | 37 µs | 28 µs | 31 µs | 34 µs | 37 µs |
| p99.9 | 115 µs | 38 µs | 43 µs | 52 µs | 108 µs |
| Max | **2307 µs** | 116 µs | 127 µs | 112 µs | 142 µs |
| Callbacks over budget | **1** | 0 | 0 | 0 | 0 |
| Gaps in the sample clock | **13** | 0 | 0 | 0 | 0 |
| Overload notices from CoreAudio | **30** | 0 | 0 | 0 | 0 |
| Heap allocations counted by Blood | 0 | 0 | 0 | 0 | 0 |
| Commands applied | 19,261 | 23,869 | 25,783 | 13,408 | 26,556 |
| Commands refused, queue full | **1,250** | 0 | 0 | 0 | 0 |
| Snapshots read, torn | 7,355, 0 | 11,540, 0 | 12,468, 0 | 6,468, 0 | 12,843, 0 |
| C control callback: gaps | not run | 0 | 0 | 0 | 0 |

Device latency is 108 frames plus the 64-frame buffer, 3.6 ms in total.

A separate 4 s run wraps the callback with `watch-callback.c`, which counts calls to the allocator, to locks and to anything that blocks. In 3,001 callbacks it saw no locks, no blocking calls and one `malloc`. That one is on the first callback of each new audio thread: `dyld` creates the thread's copy of Blood's thread-local storage. Blood's own `std.perf.heap_allocs` cannot see it. A driver can take this hit while the stream is still silent.

### The run that went wrong

Run 1 delivered 13,781 of about 22,500 callbacks, and CoreAudio reported 30 overloads. The load average reached 42 at the end of it. A file search over the Blood sources was running at the same time, and the system's crash reporter and Neural Engine compiler were busy just after it.

I could not tell whether Blood or the machine was at fault, so I wrote `control.c`: a C callback that only writes silence, on the same device at the same time. The four later runs had no gap in either callback, including one with 32 busy threads on 12 cores. CPU load alone therefore does not bring the stall back. The cause is unknown. `measure.sh` now always runs the control, so the next stall will say which side it came from.

### Reaching the state from the callback

| Way | Time per callback |
|---|---|
| `std.hot.try_box_lease` with a constant key | 3.6 ns |
| `std.hot.try_with_box_mut` | 176 ns |
| The whole 64-voice engine block, for scale | 22.4 µs |

The state in the first two rows is 1 KiB. The second form hashes the type's name on each call.

## What is here

| Folder | Holds |
|---|---|
| `realtime/` | `Spsc` queue, `Latest` triple buffer, `SampleRing`. No `std.Unsafe`. |
| `audio_io/` | The shared audio API. `macos/` has the CoreAudio host. |
| `midi_io/` | The shared MIDI API and byte parser. `macos/` has the CoreMIDI host. |
| `src/` | The demo: engine, player, measurements, trap demonstration. |
| `launcher/` | An executable that only loads a library and calls it. |

`audio_io`, `midi_io` and `realtime` are meant to be kept. `src/` and `launcher/` show how to use them.

## Recommended design

The app calls a service, and each operating system supplies a layer for it. This is the code in `audio_io/stream.blood`:

```blood
pub service AudioHost {
    fn devices() -> Vec<Device> fails { AudioError }
    fn open_output(config: StreamConfig, callback: std.ffi.CFn<fn(u64, mut [f32], BlockInfo) -> u32>, state: u64) -> Stream fails { AudioError }
    fn open_input(config: StreamConfig, callback: std.ffi.CFn<fn(u64, [f32], BlockInfo) -> u32>, state: u64) -> Stream fails { AudioError }
    fn close(move stream: Stream)
    fn watch() -> DeviceWatch fails { AudioError }
    fn unwatch(move watch: DeviceWatch)
}

pub fn Stream.events(s: Stream) -> StreamEvents   // device_lost, format_changed, default_changed, callback_failed
pub fn Stream.overloads(s: Stream) -> u64
pub fn DeviceWatch.changed(w: DeviceWatch) -> bool
```

`StreamConfig` has `device`, `rate`, `channels` and `buffer_frames`. `StreamInfo` has what the device agreed to, with its latency. `BlockInfo` goes to every callback and has the rate, the sample clock, the channel count, a flag for lost frames, and `time_ns`: when the block plays or was captured, on the clock that MIDI events use.

MIDI has the same shape, from `midi_io/input.blood`:

```blood
pub service MidiHost {
    fn ports() -> Vec<MidiPort> fails { MidiError }
    fn open(capacity: u64) -> MidiInput fails { MidiError }
    fn connect(mut input: MidiInput, id: str) -> u64 fails { MidiError }
    fn disconnect(mut input: MidiInput, source: u64)
    fn close(move input: MidiInput)
}

pub fn MidiInput.next(m: MidiInput) -> Option<MidiEvent>
pub fn MidiInput.events(m: MidiInput) -> std.sync.Shared<realtime.Spsc>   // for the audio thread
pub fn MidiInput.ports_changed(m: MidiInput) -> bool
pub fn MidiInput.dropped(m: MidiInput) -> u64
```

The app's callback is safe Blood. Shortened from `src/callback.blood`:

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

Rules the design depends on:

- The audio thread owns the engine. It lives in a shared `std.hot` box and C holds only a `u64` handle. A handle that is stale, or in use on another thread, is refused.
- Commands go in through one `Spsc`, used boxes come back through a second one, and meters come out through `Latest`.
- The audio thread never frees. To replace a table, the main thread puts the new one in a box and sends the handle. The callback claims the box, swaps the contents, and sends the handle back for the main thread to drop. 803 swaps in run 5 came back and were freed.
- The driver writes silence into the buffer before it calls the app, so any failure is silent.

## Traps

| Program | A trap in the callback |
|---|---|
| Executable | Prints `blood trap: bounds_check in rtaudio:rtaudio.trap_on_purpose at src/engine.blood:75: index 0 out of bounds for len 0` and exits with code 101. |
| Dynamic library | The callback returns 0 and the process lives. The driver plays silence, never calls the app again and sets `callback_failed`. |

The second row was tested with an index out of bounds and with an integer overflow. After each one a new stream opened and ran. The engine that trapped is lost, because its box stays claimed: the app has to build a new one from the project.

So the app should ship as a dynamic library with a launcher of about 30 lines, like `launcher/`. The behaviour is documented in Blood's `docs/guide/ffi.md`: "Native `staticlib`/`cdylib` (except `signal_safe`) return 0 on trap". The same line names `blood_last_trap_code()`, which would give the reason. This code does not use it yet.

## Input

**MIDI** is tested against a virtual CoreMIDI source made by the test: the port appears, sends 32 notes and a system-exclusive message in order with their times, and disappears. No hardware controller was tried. There is no MIDI output yet.

**Audio input** is unverified on hardware. `AVCaptureDevice.authorizationStatus(for: .audio)` was 0 here (not decided), so opening a microphone would show a permission prompt. The input callback and its `AudioUnitRender` call were tested inside the process with CoreAudio's generic output unit, and every sample arrived unchanged. A person needs to open an input once and grant access. A bundled app also needs `NSMicrophoneUsageDescription` in its `Info.plist`.

**Device loss** is tested with a private aggregate device that the test creates and destroys. Pulling a real USB interface was not tried.

## Linux and Windows on paper

None of this has run. "Blood" paths are in the Blood repository at commit `047ca00`. The two small programs marked "emitted" were compiled to LLVM IR for the target with `blood build --emit-ir --target`, and were not linked or run there.

### Linux

Start with ALSA. It is plain C functions and it reaches both kinds of system, because PipeWire has an ALSA plugin ([client configuration](https://docs.pipewire.org/page_man_pipewire-client_conf_5.html)).

| Piece | Evidence |
|---|---|
| Open, set format, write, recover | `snd_pcm_set_params`, `snd_pcm_wait`, `snd_pcm_writei` and `snd_pcm_recover` in the [ALSA PCM reference](https://www.alsa-project.org/alsa-doc/alsa-lib/group___p_c_m.html). All are ordinary `extern service` functions. |
| Link the library | `linux: Link { libs: [...] }` in Blood `docs/guide/ffi.md`, used with `optional=` in `pkg/ui/package.blood`. |
| Own thread for the loop | ALSA has no callback, so the host starts a thread with `pthread_create` and a `@c_fn` body, as Blood `std/rt/sync.blood` does. A minimal case ran on macOS and was emitted for `x86_64-linux-gnu`. |
| Thread priority | `pthread_setschedparam` through `extern service`. Ordinary users often lack permission, and the fallback is RealtimeKit over D-Bus. Nothing in Blood does this yet. |
| MIDI | The [ALSA sequencer](https://www.alsa-project.org/alsa-doc/alsa-lib/seq.html) stamps input events with a time. |

PipeWire directly is the second step. Its callbacks arrive through `struct pw_stream_events`, a C table of function pointers ([tutorial 4](https://docs.pipewire.org/page_tutorial4.html)), which a `@repr(C)` struct of `std.ffi.CFn` fields can express. `PW_STREAM_FLAG_RT_PROCESS` calls `process` on the real-time thread ([stream reference](https://docs.pipewire.org/group__pw__stream.html)). Two parts need work: `pw_properties_new` takes variable arguments, and the tutorial builds the format with `spa_format_audio_raw_build`, which comes from headers. Blood would have to write those format bytes itself, or use a small C file.

### Windows

Use WASAPI shared mode, driven by an event.

| Piece | Evidence |
|---|---|
| Call a COM method | A COM object points to a table of functions. `Ptr.from_raw` in Blood `std/ffi/ptr.blood` names "a COM vtable slot" as a use, and `@indirect` calls the address. The case below was emitted for `x86_64-pc-windows-msvc`. |
| `@indirect` with the Windows calling convention | Blood `std/sys/pal/win/tls_roots.blood` calls `crypt32.dll` this way. |
| Tables that Windows calls | `IMMNotificationClient` is [implemented by the app](https://learn.microsoft.com/en-us/windows/win32/api/mmdeviceapi/nn-mmdeviceapi-immnotificationclient), and its methods must not block. Blood `tools/verify/windows-abi/dll/src/abi.blood` passes a table of `CFn` callbacks on Win64. |
| Small buffers | [`IAudioClient3::InitializeSharedAudioStream`](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient3-initializesharedaudiostream) takes the period in frames. |
| Wake-up | [`SetEventHandle`](https://learn.microsoft.com/en-us/windows/win32/api/audioclient/nf-audioclient-iaudioclient-seteventhandle) signals an event for each buffer. Blood `std/sys/pal/win/kernel.blood` declares `CreateEventW` and `WaitForSingleObject`, and `std/rt/win32.blood` declares `CreateThread`. |
| Thread priority | [`AvSetMmThreadCharacteristicsW`](https://learn.microsoft.com/en-us/windows/win32/api/avrt/nf-avrt-avsetmmthreadcharacteristicsw) from `avrt`. |
| Linking `ole32` | `pkg/ui/package.blood` already does. |
| A trap in a library | `win_m1_trigger_trap` in the same `windows-abi` folder returns zero and then recovers. |
| MIDI | [`midiInOpen`](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-midiinopen) takes a callback function. |

```blood
extern service AudioClient {
    @indirect fn set_event_handle(slot: u64, this: u64, event: u64) -> i32
}

/// Slot `index` of a COM object's method table.
priv fn method(object: u64, index: u64) -> u64 needs { std.Unsafe } {
    let table = std.ffi.Ptr.from_raw<u64>(object).read()
    std.ffi.Ptr.from_raw<u64>(table).read_at(index)
}

// SetEventHandle is slot 13: IUnknown has slots 0 to 2, and this is the eleventh method after them.
AudioClient.set_event_handle(method(client, 13), client, event)
```

Blood calls its own Windows support experimental (`docs/windows-bootstrap.md`). The same page says the C ABI proofs passed on an earlier compiler and have not been run again since.

### Adding a platform

Put the files in `audio_io/linux/` or `audio_io/windows/`, write a layer for `AudioHost`, and mark its `extern service`s with `@target(os: "linux")` or `@target(os: "windows")`. The mac services should get the same mark then. Pick the layer in `main`.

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

Three more have no error message:

- `std.hot.try_with_box_mut` hashes the type's name on every call, about 170 ns here. Use a constant `BoxKey` in a callback.
- The first Blood callback on a new thread allocates once, as described under "Numbers".
- In `pkg/audio`, the oscillator step (`PolyBlepOsc.step`) and the reverb assume 48 kHz (`SR_F32` in `core/buffer.blood`). A DAW needs them to take a rate.

CoreAudio and CoreMIDI had surprises of their own. CoreMIDI joins messages that share a timestamp into one packet: 32 notes came as a single 96-byte packet, so a parser is required. `MIDIPacketList` is packed to 4 bytes, so its 64-bit time is read as two `u32`s. MIDI port notices need the run loop of the thread that made the client. CoreAudio may call a listener after it was removed, which the checked handle makes harmless.

## Idioms that worked

- `extern service S { fn f(..) -> R = "c_symbol" }` for each C function, with one service per thread role. `AudioThread` holds the two calls that the audio thread may make.
- `@c_fn("name")` for a callback, and `@c_symbol("name") fn f() -> std.ffi.CFn<..>` for its address.
- `@indirect fn call(at: u64, ..)` for a function pointer that arrives as a number.
- `mut out: [f32]` as a callback parameter. C passes a pointer and a length, and the app gets a checked slice.
- `Shared<T>` around `Atomic` fields for anything two threads touch. `Vec<Atomic<u64>>` slots make a queue with no `std.Unsafe`.
- `@overflow(wrap)` on the queue functions, since their indexes are meant to wrap.
- `linear struct` for a stream, so forgetting `close` does not compile.
- A box handle as the only thing that crosses to C, never a pointer to Blood memory.

## Not done

The Rust workspace was not built or tested, since nothing in it changed. Other rates, buffer sizes below 64 frames, USB interfaces, hardware MIDI and runs longer than 30 s were not tried.
