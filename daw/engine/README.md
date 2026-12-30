# Audio engine

Plays a compiled song (`core.RenderSong`) on the audio thread. The package opens no device and no file, so it has no authority. Packages of their own do that:

| Package | Does |
|---|---|
| `engine.driver` | Plays through a device, records inputs and the mixer, takes MIDI input |
| `engine.export` | Writes songs and stems to WAV, FLAC, MP3 and Ogg files |
| `engine.hosted` | Plays plugins of `daw/hosting` in the engine |

| Folder | Holds |
|---|---|
| `renderer` | Transport, scheduler, clips, launching, automation, controllers, recording, monitoring |
| `voice` | Sampler voices, note rules, arpeggiators, preview |
| `mixer` | Strips, sends, sidechains, delay compensation, meters, metronome |
| `processors` | The rack of built-in processors and the seam for hosted plugins |
| `link` | Queues, snapshots and boxes between the two threads |
| `handle` | What the interface thread calls |

## Use it

```blood
provide { engine.NoGuests } {
    let (renderer, handle) = engine.Renderer.new(48_000, 1_024)
    let _ = handle.install_processor(0, move processor)
    let _ = handle.swap_song(move song)
    let _ = handle.send(.Play)
    renderer.render(mut out)            // audio thread
    let position = handle.latest_state().playhead
    let _ = handle.collect_garbage()    // interface thread, often
    renderer.close()
    handle.close()
}
```

- `Renderer` belongs to the audio thread. `render` and `render_at` take no memory, no lock, and never wait.
- `EngineHandle` belongs to the interface thread. Its functions return `false` when a queue is full; try again after the next callback.
- `collect_garbage` frees what the audio thread is done with and allocates longer delay lines when a latent effect needs them. Without it, a song with much latency stays out of line.
- `lend_live` gives a processor's `plugin.Live` to the audio thread for one callback, and `next_live` returns it filled in.

## Two threads

Rust shares songs and samples through `Arc` and swaps them. Here a song, a processor or a sample travels in a shared box from `std.hot`. A command carries only the number of the box, in a message of four words. The audio thread trades the content with what it had and sends the box back through the garbage queue, where the interface thread frees it. When that queue is full, a command that would free something waits. Nothing is freed on the audio thread.

State comes back as one snapshot of words through `realtime.LatestBlock`.

## Hosted plugins

Calling a hosted plugin needs a service, and a trait cannot ask for one. So `EngineProcessor` has two cases, `.Builtin` for the enum of built-ins and `.Guest` for a handle. The service `Guests` has the calls for a guest. The package `engine.hosted` has a layer for it, `HostedGuests`, which needs its service `Calls`. `NoGuests` is the default and stays silent.

```blood
let guests = engine.hosted.GuestList.new()
if guests.add(move plugin, false) is .Some(guest) {
    let _ = handle.install_processor(0, .Guest(guest))
}
let _ = guests.collect()        // interface thread, often
```

The engine copies a block into the box of the plugin, and a call renders it there. A sandboxed plugin that misses its deadline gives silence for that block, and the engine counts a dropout. When the engine drops a plugin it only marks it. `collect` closes it on the interface thread, where plugins want to be closed. On a device, pass `HostedCallbacks.render()` to the driver.

## On a device

```blood
let config = engine.driver.EngineConfig {}
let (playing, handle) = engine.driver.start(config, engine.driver.Callbacks.render())?
let news = playing.poll(mut handle, std.perf.now_ns())      // interface thread, often
playing.close()
handle.close()
```

- To change the device, the rate or the buffer size, take a `resume_point`, close the engine, start another, load the song into it and call `resume`. Do the same when `news.fault` names a fault. `Restarts` tells when a stream failed too often to try again.
- A stream stays on its device when the system's default changes. `news.default_moved` says so.
- Rust catches a panic in the callback. A trap ends a Blood executable, see [Traps](../audio-io/README.md#traps). `RendererFailed` reports a callback that gave up, which is how a trap in a dynamic library looks.
- `start_monitor` asks for an input to play and `start_capture` for one to record. Both return at once: on a Mac the first input waits until the user has answered about the microphone. Ask `ready` in each turn, then call `finish`, or `give_up` when nobody wants it any more.
- `capture_track` records a mixer track. A `TakeWriter` writes the file from a thread of its own.
- Played notes, controller links and recording into the project belong to the app: `daw/app/live`.

`daw/parity.sh device black-ice` plays a demo through the default output for a minute. The callback renders the song and then clears the buffer, so nothing is heard. Six rounds on a Mac mini, both demos at once, in buffers of 64 frames (1,333 µs):

| Song | Runs | Median | 99th percentile | Longest | Highest load | Dropouts, gaps | Heap allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| black-ice | 6 | 48.9 to 70.5 µs | 81.1 to 104.0 µs | 204.0 µs | 7.4% | 0, 0 | 0 |
| night-drive | 6 | 35.8 to 42.4 µs | 59.2 to 67.7 µs | 153.3 µs | 5.0% | 0, 0 | 0 |

No callback started more than 0.11 ms late. The first five rounds ran before the history of delay lines moved in slices and before the effects of B2 and B13 were in the demos.

## Export

`engine.export.export_song` renders a compiled song to one file, and `render_files` renders several at once, such as the stems. Bit depth, dither, the tail, a range and normalising are options. Two faults of the Rust export are not in it: 24-bit FLAC frames of about 470 MB, and the wrong channel order in 5.1 Ogg files.

## Check it

```sh
blood test engine
daw/parity.sh engine          # 15 songs against the Rust engine
daw/parity.sh engine-speed    # the time of each callback, about a minute
blood test engine.driver
blood test engine.export
blood test engine.hosted
daw/parity.sh export          # two songs in every format against the Rust export
daw/parity.sh device          # a muted song on the default output, a minute
```

Rendering uses one thread, as in Rust.
