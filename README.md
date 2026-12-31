<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
  <img src="assets/logo.svg" alt="Melorrhagia" width="320">
</picture>

**A music workstation written in blood.**

[Get started](#get-started) · [Examples](#examples) · [Features](docs/features.md) · [Shortcuts](docs/shortcuts.md) · [MCP](docs/mcp.md#10-using-melorrhagia-mcp)

</div>

![Main window while a song plays: the sample browser on the left and the playlist full of melody, chord, bass and drum clips](site/src/assets/playlist.png)

> [!WARNING]
> **Melorrhagia is alpha software and has no release yet.**
> Expect bugs, and keep copies of anything you care about. It was built and used on macOS. On Windows and Linux only CI has built, tested and started it: nobody has used the window there yet. Read the [known limitations](#known-limitations) first.

Melorrhagia is a free desktop app for making beats and songs from patterns. It is written in [Blood](https://github.com/anomalyco/blood): the interface, the audio engine, every built-in instrument and effect, and the MCP server. Only the layer that opens a window on each system also has [C and Objective-C](#repository). It is a fork of [FeatherDAW](https://github.com/8liam/featherdaw), and everything on screen is [drawn in blood](docs/blood.md) too.

- **Four editors, one song.** Program drums in the channel rack, write notes in the piano roll, arrange clips in the playlist, and mix on 32 inserts with 10 effect slots each.
- **Sounds included.** [23 instruments, 48 effects and 543 presets](#batteries-included) are built in, with 30 samples to start from.
- **Your plugins too.** It hosts CLAP and VST3, plus Audio Units on macOS. Each CLAP or VST3 file is scanned in a separate process, so a broken one cannot crash the scan.
- **An AI client can play along.** The MCP server has 178 tools that write notes, arrange, mix and render. On macOS and Linux it edits the song you have open, and you can undo what it did.
- **Hard to lose work.** Undo goes back 500 steps. A changed project is backed up every 5 minutes, and the last 10 backups are kept.
- **Same files as FeatherDAW.** It opens the same `.osp` projects and presets, copies your FeatherDAW settings on first launch and installs beside it. It also imports FL Studio [`.flp` projects](docs/flp-import.md).

## Get started

Build it from source with [Blood](https://github.com/anomalyco/blood) 0.0.26 and the tools in the table below.

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH="$HOME/.blood/bin:$PATH"

git clone https://github.com/8liam/melorrhagia.git && cd melorrhagia
scripts/package-blood.sh
```

This puts the same package that a release has into `target/blood/packages`: the app, its helper for plugins, the MCP server, the sample packs and the presets. Unpack it and start the app. [docs/development.md](docs/development.md) says how to build only the app and run it from the source tree.

Or paste this prompt into your coding agent:

```text
Clone https://github.com/8liam/melorrhagia and set it up. Read CONTRIBUTING.md
for the build tools, then build and start the app. Build the MCP server too and
register it with yourself, as section 10 of docs/mcp.md says.
```

| Platform | Needs to build | A release installs to |
| --- | --- | --- |
| macOS 15 or later, Apple Silicon | Xcode Command Line Tools | `~/Applications/Melorrhagia.app` |
| Windows 10 or later, x64 | Git, whose bash runs the script | `%LOCALAPPDATA%\Programs\melorrhagia` |
| Linux x64, Ubuntu 24.04 or compatible | clang 23, lld 23 and the libraries in [docs/development.md](docs/development.md#linux) | `~/.local`, program in `~/.local/bin` |

On Windows and Linux the processor needs AVX2. `BLOOD_CPU=x86-64 scripts/package-blood.sh` builds for older ones.

### Install a release

The install scripts download the newest release and check its SHA-256. **Until the first one is on the [Releases page](https://github.com/8liam/melorrhagia/releases), they stop with an error and install nothing.**

```sh
# macOS and Linux
curl -fsSL https://raw.githubusercontent.com/8liam/melorrhagia/main/install.sh | sh
```

```powershell
# Windows
irm https://raw.githubusercontent.com/8liam/melorrhagia/main/install.ps1 | iex
```

### First launch

- macOS: a released app is ad-hoc signed, so Gatekeeper may block it. Right-click the app and choose Open.
- Windows: if SmartScreen warns you, click "More info", then "Run anyway".
- Linux: `~/.local/bin` must be on your PATH. The runtime libraries are listed in [docs/releasing.md](docs/releasing.md#release-archives).

To hear something at once, choose Help > Open demo song and press Space. Night drive is 83 seconds long and uses only what ships with the app. It opens as an unsaved copy.

## Examples

Keys are for macOS. On Windows and Linux, press Ctrl for Cmd. Press F1 in the app for every shortcut.

### Make a beat

<img src="site/src/assets/rack.webp" alt="Channel rack with drum channels on the left and a row of steps for each" width="720">

A new project opens with Kick, Clap, Hat and Snare in the channel rack.

1. Click steps 1, 5, 9 and 13 on Kick.
2. Click steps 5 and 13 on Clap.
3. Drag across all 16 steps on Hat. Right-click a step to erase it.
4. Press Space. The pattern loops, and you can keep changing it while it plays.

### Write a bass line

<img src="site/src/assets/piano.webp" alt="Piano roll with notes on a grid, the keyboard on the left and the velocity lane below" width="720">

1. Choose Add > Plugin picker and click Thump, an 808 synth. It becomes the selected channel. Close the picker.
2. Press F7 to open the piano roll, then P for the draw tool.
3. Click low on the grid, around C1 to C2, to place notes. Drag either end of a note to change its length, and right-click to delete it.
4. Press Cmd+L to stretch each note to the next one. Undo with Cmd+Z.

### Arrange a song

1. Press P in the playlist, then click a track to place the current pattern. Click again further along to repeat it.
2. Press Cmd+Shift+C to clone the pattern. Change a few steps and place the copy on the next track.
3. Press L for song mode, then Space to play the arrangement.
4. Press Cmd+R to export it.

### Let an AI client edit it

Build the MCP server and register it. A package has it built already. This is for Claude Code; [docs/mcp.md](docs/mcp.md#10-using-melorrhagia-mcp) covers other clients and has the full tool list.

```sh
mkdir -p target/mcp
blood build studio_mcp.server.main --release -o target/mcp/melorrhagia-mcp
claude mcp add melorrhagia -- "$PWD/target/mcp/melorrhagia-mcp"
```

Keep the app open on the beat you made, start the client and ask:

```text
Look at the project I have open in Melorrhagia. Add a Thump channel and write
a 4-bar 808 line in F minor that locks to the kick. Check the notes for clashes,
then play it.
```

The edits show up in the app as they are made, and Cmd+Z takes them back. On Windows the server works on project files instead of the running app. It uses only the built-in sounds and sample folders you added in the browser, fetches nothing from the network and needs no API key.

Agent skills written for FeatherDAW work here too. They are in [featherdaw-skills](https://github.com/8liam/featherdaw-skills/).

## Batteries included

<img src="site/src/assets/plugins/prism.webp" alt="Editor of Prism, a wavetable synth, with oscillators, filters, envelopes and macros" width="720">

### Instruments

| Kind | Instruments |
| --- | --- |
| Synths | Prism and Wavetable (wavetable), Stack (four oscillators), Xenology (four-part workstation), Tri Osc, Synth |
| FM and additive | Hex FM (six operators), FM Synth, Filament (resynthesizes audio files) |
| Bass and drums | Thump, Bass Drum, Step Bass (16-step sequencer), Drum Synth |
| Keys, mallets and strings | Tines (electric piano), Drawbar (tonewheel organ), Bellwood, Strand |
| Samples | Sampler, Loop Slicer, Drum Pads (16 pads), Atlas (SFZ and SF2), Grain Cloud |
| Build your own | Weave Synth, a graph of other instruments and effects |

### Effects

| Kind | Effects |
| --- | --- |
| EQ and filter | Equalizer, Tideline (eight-band dynamic EQ), Filter |
| Dynamics | Compressor, Limiter, Gate, Multiband Dynamics, Tri-Squash, Ducker, Transient Shaper, Loudness Maximizer, Soft Clipper |
| Drive and lo-fi | Distortion, Waveshaper, Grit, Floorline, Crusher, Tape, Dust Deck, Undertow |
| Reverb and delay | Reverb, Plate, Spring, Shimmer, Convolver, Delay, Grain Haze |
| Modulation and stereo | Chorus, Flanger, Phaser, Tremolo, Rotary, Stereo |
| Vocals and pitch | Pitch Corrector, Pitch Shifter, Formant Shifter, Descant (harmonizer), Vocoder, De-esser, Doubler, Vocal Rider |
| Rhythm | Shift, Reelcut, Slackline |
| Meters and routing | Tuner, Visualizer, Spectrum Analyzer, Weave |

[docs/plugins.md](docs/plugins.md#built-ins) describes them, and [docs/features.md](docs/features.md) covers the rest of the app: automation, recording, audio clips and export.

### Files and formats

| What | Formats |
| --- | --- |
| Samples | WAV, AIFF, FLAC, MP3, Ogg |
| Export | Stereo WAV (16, 24 or 32-bit float), FLAC (16 or 24-bit), MP3, Ogg, MIDI, or a zip of the project with its samples |
| Import | FL Studio `.flp`, MIDI |
| Plugins on macOS | CLAP, VST3, Audio Units |
| Plugins on Windows and Linux | CLAP, VST3 |

## Known limitations

<details>
<summary>What this alpha does not do yet</summary>

- Nobody has used the window on Windows or Linux. CI draws pictures of it there and runs the tests.
- Plugin hosting is new. It was tested with real plugins on macOS only, and with no commercial one. VST3 windows and embedded CLAP windows are written for Windows and Linux but were never tried. Every plugin also has a knob editor.
- CLAP and VST3 plugins get stereo audio and a sidechain. Audio Units get no sidechain.
- A plugin that crashes while playing takes Melorrhagia down with it, unless you turn on "Run sandboxed" for it (macOS and Linux, off by default). Scanning runs in a separate process, so a crash there is safe.
- Plugin latency compensation stops at 16,384 frames, about 340 ms at 48 kHz. Longer latencies are only partly compensated.
- Recording and MIDI keyboards were tested with made-up devices, not yet with a real microphone or keyboard. When macOS asks whether the app may use the microphone, the window goes on working and the recording waits for your answer. That was not tried with the real question either.
- Recorded pitch bend plays back on Wavetable, Synth, FM, Filament, Prism, Xenology, Atlas, and CLAP and VST3 plugins that follow note expression. The other built-in instruments bend while you play, but not from the recording. Sample channels bend in Song mode only.
- Automation plays in Song mode only. Pattern mode ignores it. Pitch automation only affects sample channels.
- Moving or resizing a panel counts as an undo step, so Cmd+Z may move a window before it undoes your last note.
- On Linux you cannot drop files on the window. Use the browser or File > Open.
- On a Wayland screen scaled by a fraction, such as 125 %, the window is drawn at the next whole number and shrunk, so it can look soft.
- On Windows an AI client cannot edit the open song. The MCP server works on project files there.
- An AI client cannot play or stop the song while the app has no sound output. The call answers with an error.
- Pitch edits and samples made from a sound in the built-in packs are saved in the settings folder, not beside the sound. File > Export > Zipped loop package puts them in one file with the song.
- A screen reader reads the controls but cannot change their values. The arrow keys can.
- Testing is mostly automated.

</details>

## Repository

| Folder | Contents |
| --- | --- |
| [`daw/app`](daw/app/) | The app: window, loop, menus, keys, control socket |
| [`daw/panels`](daw/panels/), [`daw/editors`](daw/editors/) | Panels, dialogs and plugin editors, then the playlist, piano roll and clip editors |
| [`daw/state`](daw/state/) | Everything the interface reads, and every way to change it |
| [`daw/core`](daw/core/), [`daw/project`](daw/project/) | Project model and edits, then files, undo and import |
| [`daw/engine`](daw/engine/), [`daw/media`](daw/media/) | Audio thread, mixer and export, then audio files |
| [`daw/plugin`](daw/plugin/), [`daw/hosting`](daw/hosting/) | Built-in instruments and effects, then CLAP, VST3 and AU hosting |
| [`daw/mcp`](daw/mcp/), [`daw/control`](daw/control/) | MCP server and its protocol |
| [`daw/blood-kit`](daw/blood-kit/), [`daw/ui-fork`](daw/ui-fork/) | Widgets and painted marks, then our copy of Blood's `ui` |
| [`assets`](assets/) | Icons, logo, sample packs, presets, demo songs |
| [`docs`](docs/) | [Architecture](docs/architecture.md), [development](docs/development.md), [writing Blood](docs/writing-blood.md), [the look](docs/blood.md) and the guides linked above |
| [`site`](site/) | Website source |

Our code is 323,000 lines of Blood in 202 packages, tests included and tables of data left out, with 3,795 tests.

The library that draws the window, `daw/ui-fork`, is a [changed copy](daw/ui-fork/PATCHES.md) of the `ui` that comes with Blood: 170,000 lines with 1,691 tests, most of them not ours. It has C and Objective-C for the window and the drawing on each system. On Linux it draws through [wgpu-native](https://github.com/gfx-rs/wgpu-native), a library in Rust that is linked into the package. Everything else in the app is Blood.

## Credits and license

Report bugs in [issues](https://github.com/8liam/melorrhagia/issues). Reports from Windows and Linux help most. To send a change, read [CONTRIBUTING.md](CONTRIBUTING.md) and open an issue before anything larger than a fix. Report security holes [privately](SECURITY.md).

Melorrhagia comes from [FeatherDAW](https://github.com/8liam/featherdaw), a DAW in Rust, and still opens its projects. The language, its standard library and the `ui` package under the window are [Blood](https://github.com/anomalyco/blood), by Anomaly. [packaging/blood/licenses](packaging/blood/licenses/NOTICE.md) lists everything else that ships with the app.

Melorrhagia is [MIT licensed](LICENSE). The sample packs are [CC0 1.0](assets/packs/LICENSE.txt).
