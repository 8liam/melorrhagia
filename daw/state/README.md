# The state of the app

Two packages that every panel, editor, the control server and the app share.

| Package | What it is |
| --- | --- |
| `state` | One value, `Studio`: the project with its history, the workspace, the browser, waveforms, and what the engine said last. Plain data, no services |
| `state.rig` | `Rig`: the engine and its device, instances of processors, decoded audio, files, workers |

[docs/porting-ui.md](../../docs/porting-ui.md#how-the-app-fits-together) says how a panel uses them and why they are cut this way.

## Reading and changing

```blood
let name = s.project().channels[at].name            // reading is free
s.apply(.SetTempo { tempo: core.Bpm { raw: 90.0 } })?  // one undo step, or an error
let made = s.change(edit)                           // the same, a refusal goes to the log
s.change_setting(.Theme(.Vein))                     // a setting of the app, kept in its file
s.ask(.PlayStop)                                    // what a key or a menu would do
s.send(.SetMetronome(true))                         // a live command, no undo step
let ticket = s.load_sample("/kit/kick.wav")         // slow, the answer is in the news
```

`Studio` never does the slow thing. It writes an `Order`, and `Rig.serve` carries it out. The answer comes back through another function of `Studio` in a later turn.

| Folder of `state` | Holds |
| --- | --- |
| `project` | edits, undo, automation, audio clips, saving and opening |
| `workspace` | selection, modes, panels, the step grid |
| `engine` | what the engine reports, commands, launches, analysis of files |
| `samples` | waveforms, previews |
| `library` | folders and entries of the browser |
| `controllers` | links to knobs of MIDI controllers, feedback to them, notes played lately |
| `menu` | `Command`, everything a user can ask for by name, and the main menu as data |
| `settings` | the settings of the app and the recent projects |

## A turn of the window

Shortened from [daw/app/main.blood](../app/main.blood) and [loop.blood](../app/loop.blood):

```blood
let lanes = state.rig.Lanes.new()
let rig = state.rig.Rig.new(state.rig.Places.find(program), engine.driver.Callbacks.render())
rig.read_settings(mut s)
let _ = rig.start(mut s)
rig.open_library(mut s, lanes)
let (files, pool) = (lanes.files.jobs(), lanes.pool.jobs())
let (files_done, pool_done, scan) = (lanes.files.done(), lanes.pool.done(), lanes.scan())
scope {
    fork { state.rig.work(files, files_done, scan) }
    for _ in 0..state.rig.pool_workers() { fork { state.rig.work(pool, pool_done, scan) } }
    while open { let wait_ms = rig.serve(mut s, lanes, std.perf.now_ns()) .. }
    lanes.stop()
}
rig.close()
lanes.release()
```

One worker writes and reads project files, in order. The others decode, stretch, scan and analyze. The workers hold views of the queues, so `lanes` lives outside the rig.

When a stream fails, the news says `.Device(event)`. `rig.recover(mut s, event, now)` opens another one, up to three times in 30 seconds.

## Tests

The tests of `state` make up the answers of the rig, so they need no engine and no files. The tests of `state.rig` render real blocks and use a disk in memory. `Bench` in `rig/bench_tests.blood` is the setup to copy: `turn` is a turn of the window, `hear` renders, `settle` does both until nothing is left to do.

```sh
blood test state
blood test state.rig
```

## Limits

- A device is opened on the thread of the window, because `audio_io.AudioHost` cannot be shared with a worker. A device that fails can hold the window up.
- Knobs of a plugin inside a chain are heard after the edit and not during the drag: the processor host does not keep the controller of a chain yet.
- The app has no MIDI input yet, so `Studio.control_input` and the score log are only reached by tests. Autosave and recovery are in `crates/app` and come with that task.
- `crates/state/tests/scan_bench.rs`, a timing of scans with 20,000 and 80,000 files, is not ported.
