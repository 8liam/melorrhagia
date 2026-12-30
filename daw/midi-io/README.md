# MIDI devices

MIDI in and out for Blood programs, with no C. One API covers CoreMIDI on macOS, the ALSA sequencer on Linux and winmm on Windows. Provide `midi_io.SystemMidi` in `main`, with the C services it lists.

| File | Holds |
|---|---|
| `ports.blood` | `MidiHost`, the service that lists, opens and sends. `MidiInput` and `MidiOutput`. |
| `devices.blood` | `MidiInputs` and `MidiOutputs`, which keep the chosen devices connected while they come and go. |
| `message.blood` | The byte parser and `MidiEvent`. |
| `voice.blood` | `MidiEvent.voice()`: notes, pedal, wheel, pressure and controllers. |
| `mpe.blood` | `Mpe`, for controllers that give each note its own channel. |

```blood
let ins = midi_io.MidiInputs.open(8192, .None)?
defer ins.close()
let _ = ins.refresh()?
while ins.input.next() is .Some(event) {
    if event.voice() is .Some(v) { .. }
}
if ins.changed() { for source in ins.refresh()? { release_notes_of(source) } }
```

All ports share one queue. `event.source` says which connection an event came from, and `event.time_ns` when, on the clock of `std.perf.now_ns`. Audio blocks from `audio_io` use the same clock. The audio thread can read the queue itself through `MidiInput.events()`.

The system's MIDI thread only parses bytes and pushes to the queue. When the queue is full the event is lost and `MidiInput.dropped()` counts it. Release every held note then.

`MidiHost.send` can wait for a long system-exclusive message, so do not call it on the audio thread.

## What differs between systems

| | macOS | Linux | Windows |
|---|---|---|---|
| Event time | From CoreMIDI | From the sequencer queue | When the callback ran, because winmm counts milliseconds |
| Port id | CoreMIDI's unique id | The client's and port's names | The device's interface path, or its name |
| `ports_changed` | A notice, on the run loop of the thread that opened the input | A notice | Compares the port lists, at most once a second |

Two CoreMIDI facts shaped the code. It joins messages with one timestamp into one packet, so 32 notes came as a single 96-byte packet and need the parser. `MIDIPacketList` is packed to 4 bytes, so its 64-bit time is read as two `u32`s.

winmm fills four buffers of 1,024 bytes with long messages. A device that sends faster than the callback hands them back can lose bytes.

## Tested how

| System | What ran |
|---|---|
| macOS | CoreMIDI with virtual ports that the tests make: input, output, long messages, and a device that leaves and returns under a new id. |
| Linux | The kernel's own sequencer in an arm64 virtual machine: a port that appears, plays and disappears, and output through "Midi Through". The CI runner has no sequencer, so those tests end early there. |
| Windows | The CI runner lists its ports and has one, the built-in synthesizer. The callback's parsing is tested alone. |

Never run: a hardware controller on any system. On Windows, no message has gone in or out through winmm, because the runner's synthesizer refuses to open without a sound device.

## Left to the app

The Rust app sorts messages into the engine, and that stays with the app. Pressure on single keys and program changes are not decoded, as in Rust. Their bytes are in the event.
