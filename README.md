<div align="center">

<img src="assets/logo.svg" alt="Melorrhagia" width="320">

**A music workstation written in blood.**

[Get started](#get-started) · [Examples](#examples) · [Features](docs/features.md) · [Shortcuts](docs/shortcuts.md) · [MCP](docs/mcp.md#10-using-melorrhagia-mcp)

</div>

![Main window with a song open: the sample browser on the left and the playlist full of drum, bass, chord and melody clips](site/src/assets/playlist.png)

> [!WARNING]
> **Melorrhagia is alpha software and has no release yet.**
> Expect bugs, and keep copies of anything you care about. It was built on macOS. The Windows and Linux builds are the least tested, and neither has loaded a plugin yet. Read the [known limitations](#known-limitations) first.

Melorrhagia is a free desktop app for making beats and songs from patterns. It is a fork of [FeatherDAW](https://github.com/8liam/featherdaw) in which everything on screen is [drawn in blood](docs/blood.md).

- **Four editors, one song.** Program drums in the channel rack, write notes in the piano roll, arrange clips in the playlist, and mix on 32 inserts with 10 effect slots each.
- **Sounds included.** [23 instruments, 48 effects and 543 presets](#batteries-included) are built in, with 30 samples to start from.
- **Your plugins too.** It hosts CLAP and VST3, plus Audio Units on macOS. Each CLAP or VST3 file is scanned in a separate process, so a broken one cannot crash the scan.
- **An AI client can play along.** The MCP server has 178 tools that write notes, arrange, mix and render. On macOS and Linux it edits the song you have open, and you can undo what it did.
- **Hard to lose work.** Undo goes back 500 steps. A changed project is backed up every 5 minutes, and the last 10 backups are kept.
- **Same files as FeatherDAW.** It opens the same `.osp` projects and presets, copies your FeatherDAW settings on first launch and installs beside it. It also imports FL Studio [`.flp` projects](docs/flp-import.md).

## Get started

Build it from source. You need [rustup](https://rustup.rs) and the tools in the table below.

```sh
git clone https://github.com/8liam/melorrhagia.git && cd melorrhagia
cargo run -p melorrhagia --release
```

The first build takes a while, and the `target` folder grows to several GB.

Or paste this prompt into your coding agent:

```text
Clone https://github.com/8liam/melorrhagia and set it up. Read CONTRIBUTING.md
for the build tools, then build and start the app. Build the MCP server too and
register it with yourself, as section 10 of docs/mcp.md says.
```

| Platform | Needs to build | Installs to |
| --- | --- | --- |
| macOS, Apple Silicon | Xcode with Metal support | `~/Applications/Melorrhagia.app` |
| Windows x64 | MSVC C++ build tools, and a Windows SDK with `rc.exe` and `fxc.exe` | `%LOCALAPPDATA%\Programs\melorrhagia` |
| Linux x64, Ubuntu 24.04 or compatible | `sudo bash scripts/install-linux-build-deps.sh`, a Wayland or X11 session, a GPU driver | `~/.local`, binary in `~/.local/bin` |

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
4. Press Cmd+R to export a WAV.

### Let an AI client edit it

Build the MCP server with [Blood](docs/porting.md#set-up) and register it. This is for Claude Code; [docs/mcp.md](docs/mcp.md#10-using-melorrhagia-mcp) covers other clients and has the full tool list.

```sh
blood build studio_mcp.server.main --release --lto thin -o target/mcp/melorrhagia-mcp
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
| Export | 16-bit or 24-bit stereo WAV, MIDI, or a zip of the project with its samples |
| Import | FL Studio `.flp`, MIDI |
| Plugins on macOS | CLAP, VST3, Audio Units |
| Plugins on Windows and Linux | CLAP, VST3 |

## Known limitations

<details>
<summary>What this alpha does not do yet</summary>

- Plugin hosting is new and only tested on macOS. Plugin windows open on macOS. On Windows and Linux only CLAP plugins with their own floating window open one, and other plugins get the knob editor.
- Plugin latency compensation stops at about 340 ms (16,384 frames at 48 kHz). Longer latencies are only partly compensated. Plugins get stereo audio only, with no sidechain.
- A plugin that crashes while playing takes Melorrhagia down with it, unless you turn on "Run sandboxed" for it (macOS and Linux, off by default). Scanning runs in a separate process, so a crash there is safe.
- Pitch bend from a MIDI keyboard plays live on the selected channel but is not recorded. A VST3 plugin bends only if it maps MIDI pitch bend to a parameter.
- Automation plays in Song mode only. Pattern mode ignores it.
- Automated plugin parameters and tempo update every 64 samples, not every sample. Mixer and channel volume and pan are smoothed between updates.
- Pitch automation only affects sample channels.
- Moving or resizing a panel counts as an undo step, so Cmd+Z may move a window before it undoes your last note.
- Melorrhagia was built on macOS, and testing so far is mostly automated. Treat the Windows and Linux builds as the least proven.

</details>

## Repository

| Folder | Contents |
| --- | --- |
| [`crates/app`](crates/app/) | The app: menus, shortcuts, wiring |
| [`crates/core`](crates/core/), [`crates/project`](crates/project/) | Project model and edits, then files, undo and import |
| [`crates/engine`](crates/engine/) | Audio thread, mixer, export |
| [`crates/plugin`](crates/plugin/), [`crates/hosting`](crates/hosting/) | Built-in instruments and effects, then CLAP, VST3 and AU hosting |
| [`crates/ui`](crates/ui/), [`crates/panels`](crates/panels/), [`crates/editors`](crates/editors/) | Widgets, panels and editors |
| [`daw/mcp`](daw/mcp/), [`crates/mcp`](crates/mcp/), [`crates/control`](crates/control/) | MCP server in Blood and in Rust, and its protocol |
| [`assets`](assets/) | Icons, logo, sample packs, presets, demo songs |
| [`docs`](docs/) | [Architecture](docs/architecture.md), [development](docs/development.md), [the look](docs/blood.md) and the guides linked above |
| [`site`](site/) | Website source |

## Issues and license

Report bugs in [issues](https://github.com/8liam/melorrhagia/issues). Reports from Windows and Linux help most. To send a change, read [CONTRIBUTING.md](CONTRIBUTING.md) and open an issue before anything larger than a fix. Report security holes [privately](SECURITY.md).

Melorrhagia is [MIT licensed](LICENSE). The sample packs are [CC0 1.0](assets/packs/LICENSE.txt).
