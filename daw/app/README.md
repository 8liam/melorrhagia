# The app

The window of Melorrhagia in Blood, with every panel, dialog and editor of the app. [docs/porting-ui.md](../../docs/porting-ui.md#how-the-app-fits-together) explains the design.

| File | What is in it |
| --- | --- |
| `panels.blood` | the panels, and the one file a new panel is added to |
| `app.blood` | the state of the window, its messages, opening and saving |
| `layout.blood` | the browser beside the desk, and what is dragged between panels |
| `glass.blood` | the canvas over the panels: the clock of the bleeding, and what the master throws when it clips |
| `menus.blood` | the open menu |
| `bar.blood` | the menu bar of macOS. Other systems have the one in the toolbar |
| `desk.blood` | the playlist behind the others, and the messages of the editors and the rack |
| `floating.blood` | the panels that float, their order and who has the keyboard |
| `run.blood` | what each command does |
| `keys.blood` | which key makes which command |
| `controls.blood` | the keys that walk through the controls, and the way back from a dialog |
| `panel_keys.blood` | the keys that the panels hear themselves, for the list of the shortcuts |
| `launch.blood` | what happens at the start: a file, a first project, `--play` and `--song` |
| `loop.blood` | a turn: commands, engine, files, dialogs |
| `files.blood` | templates, packages, MIDI and FL Studio files, and the next version |
| `exports.blood` | exports of audio, stems, and audio that is rendered back into the project |
| `package.blood` | projects packed together with their samples |
| `autosave.blood` | backups, and the offer to open one after a crash |
| `patterns.blood` | the commands that find, add, move and copy patterns |
| `to_midi.blood` | the dialog that turns audio into notes |
| `windows.blood` | the editors of plugins, each in a window of its own |
| `plugins.blood` | the plugins on this computer, the scan and the presets |
| `crews.blood` | the workers and what they answered |
| `live_half.blood` | what the window passes to recording, the keyboards and the control server, and what they say back |
| `system.blood` | the look of the system, and files it asks the app to open |
| `live/` | recording of sound and notes, MIDI keyboards, monitoring, and devices that come and go |
| `control_server/` | the socket through which the MCP server works in the open project |
| `catalog.blood` | every command and key by name, for the palette and the list of shortcuts |
| `logo.blood` | the icon that the request for a star shows |
| `overlay.blood` | the frame times that `--debug-overlay` shows |
| `log.blood` | warnings and errors on the standard error output |
| `measure.blood`, `clip_scenes.blood`, `clip_bench.blood`, `panel_bench.blood` | pictures and measurements without a window |
| `scenes.blood`, `scene_plugins.blood` | the pictures that lie beside those of the Rust app |
| `script.blood` | uses the app as a text file says, for pictures, frame times and whole songs |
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
| `--play` | plays the project at once |
| `--song` | starts in song mode |
| `--debug-overlay` | shows the frame times |
| `--audible` | lets the sound out. Without it a build in the source tree plays silence, and meters and playhead are real. The window of an installed app always sounds, see [docs/releasing.md](../../docs/releasing.md#packages-from-the-blood-sources) |
| `--capture FOLDER` | saves a picture in each theme after three seconds of playing. No window |
| `--scenes FOLDER SCRIPT WORDS` | saves the pictures of a script such as [scenes.txt](scenes.txt), those whose names hold one of the words. No window |
| `--capture-clips FOLDER` | draws the pitch, audio and automation editors as the scenes of the Rust app show them, each theme in a folder of its own. `--voice WAV` puts another file into the pitch and audio editors |
| `--bench` | prints frame times while playing, and what is drawn and spent at rest. No window |
| `--bench-panels SOUNDS FOLDER` | prints frame times of the browser with this folder of sounds and of the settings, and puts a picture of each into the folder. No window |
| `--bench-clips STEREO VOICE FOLDER` | prints frame times of the pitch, audio and automation editors with these two files and 5,000 points, and puts a picture of each into the folder. No window |
| `--script FILE` | carries out the steps in the file. No window. The dialogs of the system get their answers from the script |

A script has one step in each line. `301.1` is the middle of the canvas with that family and index, `301.1+4+8` is 4 across and 8 down from its corner, and `400,300` is a place in the window. [song.txt](song.txt) makes a song from an empty project and exports it: drums, notes, mixer, effect, automation and arrangement.

| Step | What it does |
| --- | --- |
| `size W H` | the window has this size, and not 1600 x 1000 points |
| `open FILE` | opens a project |
| `live` | starts the engine and the workers. Without it, levels and playhead stay as `play` and `bench` pose them |
| `wait MS` | lets the app run for that long |
| `answer PATH` | the next file dialog of the system answers with this file |
| `finish` | waits until the project is saved and the export is done |
| `click POINT [MODS]`, `right POINT`, `double POINT`, `hover POINT` | uses the pointer |
| `hold POINT DX DY`, `drag POINT DX DY` | presses and drags. `drag` lets go |
| `write TEXT` | types |
| `wheel POINT DX DY` | scrolls the content by that much |
| `key CODE [MODS]` | presses a key |
| `up CODE [MODS]` | lets go of a key, for the typing keyboard |
| `places WORD` | prints where each canvas lies, and what a screen reader says of each control. Only lines that hold the word |
| `play` | shows the levels and the place of a song that plays |
| `shot FILE` | saves a picture |
| `window FILE` | saves a picture of the plugin editor that was opened last |
| `editor STEP` | does a step with the pointer, a key or `places` in the window of that editor |
| `crowd` | opens the four large panels and the lane with the most notes |
| `bench FRAMES` | measures frames in which every level and the playhead move, then frames drawn after Stop |
| `wheels FRAMES` | measures frames in which the wheel scrolls the playlist as well, then zooms it |

`--capture` and `--bench` still need a graphics card and an output device.

The status is 1 when the app could not start, 2 for wrong arguments, 127 when the launcher finds no library, beside it or in its package, and 134 after a crash.

## Measured

Release builds on an Apple M6 with little else to do (a load of 3), December 2026. The window has 1440 x 900 points and `black-ice`, the demo song. Playing is 1250 frames, scrolling and zooming 312 each.

| Milliseconds per frame | Rust p50 | p95 | p99 | Blood p50 | p95 | p99 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `black-ice`, playing | 2.01 | 2.17 | 2.29 | 0.033 | 0.041 | 0.042 |
| `black-ice`, scrolling | 2.24 | 2.54 | 2.76 | 0.49 | 1.27 | 2.39 |
| `black-ice`, zooming | 1.58 | 2.42 | 2.62 | 0.49 | 0.62 | 0.62 |

Both columns are layout and paint without the graphics card, and Blood's has the turn of the app as well: `frame_bench` of `crates/app` never reaches a graphics card. With the card on the clock, Blood took 4.1 ms (p95 4.1, p99 4.2). There is no Rust number for that. At rest none of 1250 frames was drawn.

A made-up project with 100 channels and 4,000 clips was only measured on a busy Mac (a load of 35 to 44), where a frame while playing had a p95 of 134 ms in Rust and 0.067 ms in Blood, and 8.0 ms with the graphics card.

| `black-ice` | Rust | Blood |
| --- | ---: | ---: |
| Start of the process to a window | 241 to 267 ms | 253 to 279 ms |
| The same, first run after a build | 2295 ms | 344 ms |
| Memory after 3 s | 131 MB | 150 MB |
| Largest amount of memory | 165 MB | 184 MB |

A song made with `--script` from an empty project (drums, notes, mixer, reverb, automation, arrangement) and exported as 32-bit float has the same bits as the file that the Rust engine renders from the saved project.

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

## The system around the window

`daw/host-system` asks the system, `system.blood` tells the app. On Linux the answers come over the session bus, from the desktop portal, with the client in `daw/dbus`.

| What | Rust | Blood |
| --- | --- | --- |
| Theme "System" | light or dark as the system, at the start and while it runs | the same. Read twice a second: the look of the app on macOS, `AppsUseLightTheme` on Windows, the portal on Linux |
| Double click on a project, or a drop on the icon | macOS starts the app without the file. Windows and Linux pass it as an argument | macOS opens it too, also while the app runs, and asks first when the song has unsaved changes |
| `melorrhagia song.osp` while the app runs | a second app | a second app |
| Closing or quitting with unsaved changes | asks | asks |
| Mark of unsaved changes | in the title, and as the dot in the close button on macOS | the same |
| Title of the window | song, mark, name of the app | the same |
| Menu bar on macOS | yes | yes |
| Look of dialogs and title bar | as the theme of the app | as the theme of the app |
| Name and icon in the task bar | `melorrhagia` on Linux | the same. On Wayland it was made from the first title, with the name of the song |
| Dialogs, file manager and links on Linux | portal | portal, without helper programs. The window goes on drawing behind a dialog |
| F11 | song information | the same. Blood's `ui` kept it for full screen on Windows and Linux |
| Full screen | button of the window on macOS | the same. Linux also has Ctrl+Super+F |
| Shortcuts on a layout without Latin letters | the letter the key has on a Latin layout | the same, also for the typing keyboard |
| Shortcuts of one letter with Caps Lock | work | work |
| Keys held down | a typed note sounds until the key is let go | the same. `ui` did not report the end of a key on Linux |
| Scale of the screen, and a move to another screen | follows, fractions too | follows. Whole numbers only on Wayland |
| Links, such as the one of the request for a star | yes | yes |
| Text in the clipboard | yes | yes |
| Files dropped on the window | all systems | macOS and Windows |
| Sleep and wake | a device that is gone is replaced, and taken back when it returns | the same, in `live/` |

## Limits

- "Wait for input", "Blend recording" and "Step editing" say "Not available yet", as in the Rust app.
- On Linux and Windows CI only starts it from its package and lets it draw one picture, without a window.
- Files cannot be dropped on the window on Linux. The Rust app takes them there.
- A Wayland screen scaled by a fraction, such as 125 %, gets a picture made for the next whole number and shrunk by the compositor. gpui draws at the fraction itself.
- What Windows and Linux do with the points under [The system around the window](#the-system-around-the-window) was tested with made-up services and by CI, not by hand on a desktop.
- Recording, live input and keyboards were tested with made-up devices only. No real microphone or keyboard was opened.
- The control server needs a Unix socket, so there is none on Windows. The Rust app has none there either.
