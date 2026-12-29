# Audio engine

Plays a compiled song (`core.RenderSong`) on the audio thread. The package opens no device and no file, so it has no authority. A driver and the offline export run it from packages of their own.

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

Calling a hosted plugin needs a service, and a trait cannot ask for one. So `EngineProcessor` has two cases, `.Builtin` for the enum of built-ins and `.Guest` for a handle. The service `Guests` has the calls for a guest. The package that hosts plugins provides a layer for it. `NoGuests` is the default and stays silent.

## Check it

```sh
blood test engine
daw/parity.sh engine          # 15 songs against the Rust engine
daw/parity.sh engine-speed    # the time of each callback, about a minute
```

Rendering uses one thread, as in Rust.
