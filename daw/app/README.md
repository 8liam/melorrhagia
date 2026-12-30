# The app

The window of Melorrhagia in Blood. It has the toolbar, the browser, the playlist, the piano roll, the channel rack, the mixer, the performance view, the editors of a clip, the windows of plugins, and every dialog with all pages of the settings. [docs/porting-ui.md](../../docs/porting-ui.md#how-the-app-fits-together) explains the design.

| File | What is in it |
| --- | --- |
| `panels.blood` | the panels, and the one file a new panel is added to |
| `app.blood` | the state of the window, its messages, opening and saving |
| `layout.blood` | the browser beside the desk, and what is dragged between panels |
| `menus.blood` | the open menu |
| `desk.blood` | the playlist behind the others, and the messages of the editors and the rack |
| `floating.blood` | the panels that float, their order and who has the keyboard |
| `run.blood` | what each command does |
| `keys.blood` | which key makes which command |
| `loop.blood` | a turn: commands, engine, files, dialogs |
| `files.blood` | templates, packages, MIDI and FL Studio files, and the next version |
| `autosave.blood` | backups, and the offer to open one after a crash |
| `patterns.blood` | the commands that find, add, move and copy patterns |
| `to_midi.blood` | the dialog that turns audio into notes |
| `windows.blood` | the editors of plugins, each in a window of its own |
| `plugins.blood` | the plugins on this computer, the scan and the presets |
| `crews.blood` | the workers and what they answered |
| `live_half.blood` | what the window passes to recording, the keyboards and the control server, and what they say back |
| `live/` | recording of sound and notes, MIDI keyboards, monitoring, and devices that come and go |
| `control_server/` | the socket through which the MCP server works in the open project |
| `catalog.blood`, `panel_keys.blood` | every command and key by name, for the palette and the list of shortcuts |
| `exports.blood` | exports of audio, and audio rendered back into the project |
| `launch.blood`, `logo.blood` | the first view, the request for a star, and the icon it shows |
| `bar.blood` | the menu bar of macOS |
| `overlay.blood`, `glass.blood` | the frame times on the screen, and the glass over the window |
| `log.blood` | warnings and errors on the standard error output |
| `measure.blood`, `scenes.blood`, `scene_plugins.blood`, `clip_scenes.blood`, `clip_bench.blood`, `panel_bench.blood` | pictures and measurements without a window |
| `script.blood` | poses from a text file, for pictures and frame times that always show the same |
| `main.blood` | services, workers, the way in for the launcher |
| `launcher/` | the program. It opens the library beside it |

## Build and run

From `daw/`, with the settings in a folder of your own so that a trial does not touch the real ones:

```sh
mkdir -p ../target/blood
blood build app --release --emit cdylib -o ../target/blood/libmelorrhagia.dylib
blood build app.launcher.main --release -o ../target/blood/melorrhagia

export MELORRHAGIA_CONFIG_DIR=$(mktemp -d) MELORRHAGIA_CACHE_DIR=$(mktemp -d)
../target/blood/melorrhagia song.osp
```

`scripts/package-blood.sh` makes the package for users. The library is `libmelorrhagia.so` on Linux and `melorrhagia.dll` on Windows.

| Argument | What it does |
| --- | --- |
| `--audible` | lets the sound out. Without it a build in the source tree plays silence, and meters and playhead are real. The window of an installed app always sounds, see [docs/releasing.md](../../docs/releasing.md#packages-from-the-blood-sources) |
| `--capture FOLDER` | saves a picture in each theme after three seconds of playing. No window |
| `--scenes FOLDER SCRIPT WORDS` | saves the pictures of a script such as [scenes.txt](scenes.txt), those whose names hold one of the words. No window |
| `--capture-clips FOLDER` | draws the pitch, audio and automation editors as the scenes of the Rust app show them, each theme in a folder of its own. `--voice WAV` puts another file into the pitch and audio editors |
| `--bench` | prints frame times while playing, and what is drawn and spent at rest. No window |
| `--bench-panels SOUNDS FOLDER` | prints frame times of the browser with this folder of sounds and of the settings, and puts a picture of each into the folder. No window |
| `--bench-clips STEREO VOICE FOLDER` | prints frame times of the pitch, audio and automation editors with these two files and 5,000 points, and puts a picture of each into the folder. No window |
| `--script FILE` | carries out the steps in the file at 1600 x 1000 points. No window, no engine |

A script has one step in each line. `301.1` is the middle of the canvas with that family and index, and `301.1+4+8` is 4 across and 8 down from its corner.

| Step | What it does |
| --- | --- |
| `open FILE` | opens a project |
| `click POINT [MODS]`, `right POINT`, `double POINT`, `hover POINT` | uses the pointer |
| `hold POINT DX DY` | presses and drags, and does not let go |
| `wheel POINT DX DY` | scrolls the content by that much |
| `key CODE [MODS]` | presses a key |
| `play` | shows the levels and the place of a song that plays |
| `shot FILE` | saves a picture |
| `bench FRAMES` | measures frames in which every level and the playhead move, then frames drawn after Stop |

`--capture` and `--bench` still need a graphics card and an output device.

The status is 1 when the app could not start, 2 for wrong arguments, 127 when the launcher finds no library, beside it or in its package, and 134 after a crash.

## Measured

A release build on an Apple Silicon Mac that other programs were using, `night-drive` with 13 channels, a window of then 1280 x 800 points at two pixels each, without a screen. Playing means 900 frames through the real CoreAudio device with silence going out. The times of a turn and a frame are what the thread of the window spent on a core.

| What | Time |
| --- | ---: |
| Start of the process to the first frame, five runs | 32 to 77 ms |
| The same, first run after a build | 375 ms |
| First frame to the project in the engine | 13 to 20 ms |
| Turn and frame while playing, median of two runs | 0.21 and 0.24 ms |
| The same, 95th percentile | 0.30 and 0.29 ms |
| Of that the turn alone, median | 7 to 8 us |
| The same frame on the clock, with the graphics card, median and 95th percentile | 2.7 and 5.4 ms |
| Frames drawn in 3 s at rest | 0 |
| Processor time in these 3 s | 0 to 1 ms |

The two longest frames on the clock were 12.6 and 65 ms. The window counts as at rest when the tail of the reverb is over, about 6 s after Stop in this song.

100 channels, all 33 mixer tracks and 24 of them with four sends, rack and mixer open, a window of 1600 x 1000 points, 1250 frames in which every level and the playhead move, on a Mac busy with other builds:

| | p50 | p95 | p99 |
| --- | ---: | ---: | ---: |
| Rust, one tick with layout and paint, the quietest of six runs | 5.9 ms | 10.9 ms | 13.6 ms |
| Blood, turn, layout and paint, median of three runs | 0.10 ms | 0.11 ms | 0.13 ms |
| Blood with the graphics card, on the clock, the same three runs | 3.9 ms | 8.4 ms | 14.6 ms |

The Rust bench (`frame_bench`, profile `quick`) has no graphics card in it, so compare the first two rows. The third row depends on what else the Mac does: two quieter runs had 3.6 and 4.0 ms for the 95th percentile. No frame is drawn after Stop once the marks of the meters have fallen.

[docs/porting.md](../../docs/porting.md#opening-and-compiling-a-project) has the time from an edit to the engine.

## Recording, devices and the control server

The loop in `loop.blood` drives both packages. A program that wants them without this window calls the same things:

| When | Call |
| --- | --- |
| Before the loop | `Gear.new(rig)`, then `gear.start(mut studio)`, which opens the sound output and the keyboards |
| On workers | `state.rig.write_takes` as often as `WRITERS` says, `app.control_server.listen` once and `app.control_server.work` as often as `WORKERS` says |
| Each turn, before `rig.serve` | `app.serve_live(mut gear, crews, now)` |
| Each turn, after `rig.serve` | `app.serve_clients(mut gear, crews, now)` |
| Before the workers stop | `gear.stop(crews)`, which ends a take and keeps it |
| Last | `app.control_server.close_door(door)`, which removes the socket, and `gear.close()` |

What saves or replaces the project ends a running take first, with `Cue.Finish`.

The audio thread writes the input into a ring that has its memory beforehand. A worker writes it to the file, and the window reads the levels from it to draw the clip that grows. A test calls the callbacks and fails when one allocates.

A request of a client goes through `control.apply` and `Studio.apply`, as a click does. `daw/parity.sh live` sends the same 563 requests to this server and to that of the Rust app and compares the answers.

## Limits

- The theme "System" is dark, because nothing tells the app yet whether the system is light.
- On Linux and Windows CI only starts it from its package and lets it draw one picture, without a window.
- Double-clicking a project on macOS starts the app without it: `ui` does not pass on the event that names the file.
- Recording, live input and keyboards were tested with made-up devices only. No real microphone or keyboard was opened.
- The control server needs a Unix socket, so there is none on Windows. The Rust app has none there either.
- A client of the control server is told the look that is shown. With the theme "System" that is always the dark one.
