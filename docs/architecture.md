# Architecture

Melorrhagia is one dynamic library written in Blood and a small program that opens it. This page says which package does what, which threads exist and what may cross between them. Four other guides go deeper: [interface.md](interface.md) for the window, [writing-blood.md](writing-blood.md) for packages and code, [performance.md](performance.md) for speed, and [parity.md](parity.md) for the frozen answers that guard the sound and the file formats.

Where this page and the code disagree, the code is right.

## The parts of the program

| Program | Source | What it does |
| --- | --- | --- |
| `melorrhagia` | `daw/app/launcher` | Opens the library, which lies beside it or in the package. It holds no logic |
| `libmelorrhagia.dylib`, `.so` or `melorrhagia.dll` | `daw/app` | The app |
| `melorrhagia-plugin-host` | `daw/hosting/helper` | Runs one third-party plugin, or scans one, in a process of its own |
| `melorrhagia-mcp` | `daw/mcp/server` | The [MCP server](mcp.md). It works on project files, or on the open project through a socket |

The app is a library because of traps. Blood ends the process when a trap happens in an executable. In a library it ends the call, so a fault in the audio callback silences the sound and the window can offer to save. [interface.md](interface.md#8-a-trap-in-the-audio-callback) has the details.

## Packages

A folder of `daw/` holds one package or a family of them. The arrow reads "uses".

```text
app        -> panels, editors, control, state, everything below
panels     -> state, blood-kit, control
editors    -> state, blood-kit
mcp        -> control, analysis, compose, project, hosting
control    -> project, library, analysis, engine
state      -> project, library, analysis, engine, control
project    -> core, plugin, media, library, hosting, engine
engine     -> core, plugin, media, hosting, audio-io, realtime
analysis   -> core, media
media      -> core, codec-*
compose    -> core
core       -> plugin
hosting    -> plugin, host-*
audio-io, midi-io -> realtime
blood-kit  -> ui-fork
```

Two rules keep this in order:

- Only `app`, `panels`, `editors` and `blood-kit` know the window. All other packages build and test without one.
- `engine` itself opens no device and no file. The packages `engine.driver`, `engine.export` and `engine.hosted` below it do. `project.compile` is a package of its own for the same reason.

[writing-blood.md](writing-blood.md#packages-and-files) lists every folder. Most folders have a README with the commands to test them.

## The project

`core.Project` is plain data: channels, patterns, playlist, mixer, automation, sample references and panel positions. Ids come from a counter inside it, so they survive saving. Time is counted in ticks, 96 to a quarter note, which is also the default of FL Studio. A step is 24 ticks. The step sequencer and the piano roll share one representation: a step is a note one step long at the root key of its channel.

Every change goes through one enum, `core.Edit`. `core.apply` carries it out and returns the inverse, and the history keeps the inverses, 500 at most. An edit that cannot be carried out returns an error and changes nothing. A drag sends many edits and ends as one undo step.

Projects are JSON in `.osp` files with a version number. Older versions are migrated on load. A file is written beside the old one and then renamed over it. Autosave writes into the `autosave` folder of the settings, every five minutes unless the settings say otherwise, keeps the last ten, and offers one after a crash.

Names that start with `openstudio.` in project files are the ids of built-in processors. They come from the first name of the app and never change.

## From a click to the sound

1. A panel turns the click into a message, and the message into an `Edit` or a live command.
2. `Studio.change` applies the edit and records which part of the project moved.
3. `Rig.serve` runs once per turn of the window. If an edit made the song stale, `project.compile` makes a `core.RenderSong` from the project. That is a flat, sorted copy with everything the audio thread needs.
4. The song travels to the audio thread in a box. The audio thread swaps it in at the start of the next callback and sends the old one back to be freed.
5. The audio thread publishes a snapshot with the playhead, meters and load. `Rig.serve` copies the newest one into the `Studio`, and the window draws what moved.

Several edits in one turn compile the song once. A change that is only a number, such as a volume during a drag, goes to the audio thread as a command without a new song.

The MCP server in live mode takes the same way. Its requests arrive at the control socket, become the same edits, and are undone with the same key.

## Threads

| Thread | Does | May not |
| --- | --- | --- |
| Window | Input, edits, layout, painting, device open and close | wait for files or decoding |
| Audio callback | `Renderer.render`, nothing else | allocate, free, lock, wait, read files, log |
| Workers | Files, decoding, stretching, analysis, folder scans, export, takes | touch the `Studio` |
| Control server | Reads requests from the socket and queues them | change the project by itself |

Between the window and the audio thread:

- Commands go through a queue of 1,024 places. A full queue makes the call return `false`, and the caller tries again after the next callback.
- Songs, samples and processors travel in boxes from `std.hot`. A command carries the number of the box, and the audio thread exchanges the content.
- What the audio thread is done with goes back through a garbage queue and is freed on the window's side. When that queue is full, a command that would free something waits.
- State comes back as one block of words through `realtime.LatestBlock`. The reader always gets the newest complete one.

## The audio engine

`engine.Renderer` renders blocks of up to 512 frames. Playback and export call the same code, so an exported song sounds as it does in the app.

| Limit | Value |
| --- | --- |
| Channels, voices | 128 each |
| Mixer tracks | 33, the master and 32 inserts |
| Effect slots per track | 10 |
| Delay compensation | 16,384 frames per path |
| Automation curves | one value every 128 frames, tempo every 4 ticks |

- Parameters glide for 10 ms, so a jump does not click.
- The mixer sorts its tracks by their routes and sends. An edit that would make a loop is refused.
- An effect that delays the sound reports by how much, and the other paths wait for it.
- When a device fails, the app opens another, up to three times in 30 seconds. A callback that says nothing for three seconds counts as a failed device.

[daw/engine/README.md](../daw/engine/README.md) shows how to drive the engine without a device, as the tests and the export do.

## Plugins

Built-in processors are cases of one enum in `plugin.builtins`. Third-party plugins are handles, called through `engine.hosted`. [plugins.md](plugins.md) describes the interface both follow and how CLAP, VST3 and Audio Units are hosted. The sandbox shares its audio with the helper process through shared memory. A plugin that misses its deadline gives silence for that block, and one that crashes leaves the app running.

## Files on disk

| What | Where |
| --- | --- |
| Settings, library folders, autosaves, saved presets | The config folder |
| Waveform peaks, results of analysis, plugin scan | The cache folder. It can be deleted |
| Packs, factory presets, demo songs | The package, or `assets/` in the source tree |

[development.md](development.md#settings-and-cache) has the folders of each system and the variables that move them.

## Code conventions

[writing-blood.md](writing-blood.md) has the full set with examples. In short:

- One package per responsibility, with `caps` as small as they can be. Models, DSP and layout have none.
- Types in `types.blood`, strings, sizes and limits in `config.blood`, errors in `error.blood`, tests beside the code in `*_tests.blood`.
- Enums with data in place of flags. `Tick`, `Bpm` and ids have types of their own, so a raw number never crosses a package border.
- A function that can fail returns a `Result`. Trap only on a mistake in the program.
- Files under about 500 lines, functions under about 50, lines under 120 characters.
- A doc comment on what is public. Comments say why.
- Colors come from the theme. [blood.md](blood.md) says how things look.
