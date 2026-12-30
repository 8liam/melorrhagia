# Frozen answers

Melorrhagia was first a Rust program. Before that version was removed, its answers were saved: how each processor sounds, what bytes a project file has, what the control server says to each request. `daw/parity.sh` gives the same input to the Blood code and compares. Saved songs, presets and scripts of users keep working because of it, and a change of sound that nobody meant fails in CI.

```sh
daw/parity.sh                         # all parts but mcp
daw/parity.sh mcp                     # the MCP server, which needs two more programs
daw/parity.sh audio session           # some of them
daw/parity.sh record audio            # after a change of sound or behaviour that was meant
```

The Rust code came from FeatherDAW. The last commit that has it is `43238920`, which still builds. Check it out in a second worktree when you want to hear or read the original.

## The parts

| Part | What it repeats |
| --- | --- |
| `audio` | the 71 processors with five settings each: defaults, everything low, everything high, a mix, and parameters that move while notes play. Some are also played with a sidechain, a file or the settings of old projects |
| `kit` | 18 pieces that processors share, such as the oscillators, the crossover and the pitch detector |
| `engine` | 15 whole songs with everything the engine reports: 12 made for one feature each, and the demos of `assets/demo` |
| `export` | two songs in every format and bit depth, a range, a wrapped tail, both kinds of normalising |
| `compile` | 24 projects as the song that the engine plays |
| `project` | five `.osp` files of versions 1 to 4, loaded and saved again, and 3,092 damaged copies |
| `edits` | 4,500 random edits: the project after the edit, after the undo, and the message when an edit is refused |
| `files` | settings, templates, presets, MIDI files, score logs, controller links and packages |
| `media` | decoding, stretching, the edits of the audio editor, loudness, the pitch of a voice, the search in a library |
| `compose` | every generator with many seeds and genres |
| `analysis` | tempo, key, class, notes, slices and pictures of sounds |
| `flp` | 26 FL Studio projects and 7,384 damaged copies |
| `presets` | the factory presets, the browser lists, searches, rankings and randomized states |
| `preset-sound` | every factory preset played for half a second |
| `control` | the JSON Schemas, request and response lines, and 6,000 random scripts of commands |
| `session` | 14 sessions without a window with 1,971 requests, and the files they leave |
| `live` | 557 requests through the socket of the app |
| `mcp` | 542 calls of the MCP server's tools |

Everything has to be bit equal, on Linux, macOS and Windows. Only `live` and `mcp` allow a difference, of 1e-5 in a measured number. A part runs in a file system in memory, so nothing touches your settings. `live` needs a real socket and `mcp` starts the server, so both work in a temporary folder. They do not run on Windows.

The answers are in `daw/parity/frozen/data`, 16 MB in all:

- `<part>.tar.zst` holds the input and every answer that is text. `zstd -dc --long=23 FILE | tar x` opens it. It does not change again.
- `<part>.txt` has one line for each result that is not in the archive: a name, a tab and the answer. For a sound that is a digest of its samples, its length, peak and RMS level, and how close it was to the Rust version when it was frozen.
- `live.jsonl` and `mcp.jsonl` have the answers of the control server and of the MCP server.

## A change that is meant

1. Run `daw/parity.sh` and read what differs. Nothing else than you meant may be there.
2. Run `daw/parity.sh record PART...` for those parts.
3. Look at `git diff daw/parity/frozen/data`. Each line is one result. A changed sound says "not compared with Rust" from now on, and the others keep what they said.
4. Commit the text in the same commit as the change, and say in its message what sounds or answers differently.

`record` writes down whatever the code answers, right or wrong. Look before you record.

## What it does not catch

- A sound that no case plays. A new processor or command gets its tests in its own package.
- Whether a changed sound is better or worse. The text shows only peak and RMS, so listen.
- The window, plugin hosting, audio devices and speed.
- A picture of the analysis with bars and sections, which only whole songs have.
- Paths with a backslash in a file name on macOS and Linux. The file system in memory takes it for a separator.

## Known differences from the Rust version

The two versions use different maths libraries, whose answers differ in the last bit for some inputs. Most processors are bit equal or differ by less than -120 dBFS. These differ by more in at least one case, and in each the cause was proven by giving both sides the same functions:

| Processor | Largest difference, dBFS | Cause |
| --- | ---: | --- |
| Hex FM, with every parameter moving | -18.4 | six operators modulate each other, which is chaotic: a step in the last bit grows |
| Formant Shifter, Pitch Corrector, Descant, Pitch Shifter | -52.7, -75.9, -77.4, -88.6 | the Fourier transform counts in 64 bits here |
| Trisquash | -72.2 at a peak of 3266 | one step of an `f32` at that level |
| Shift | -77.4 | the shape is a read position |
| Tideline in linear phase | -79.5 at a peak of 48.8 | the Fourier transform |
| Flanger, Phaser, Chorus, Doubler | -86.5, -102.5, -98.4, -96.4 | the sine of the slow oscillator, repeated by feedback |
| Delay, one old project | -93.7 | the read position |
| Dust Deck, Undertow, Tape | -98.2, -105.3, -102.4 | the sine moves the read position |
| Loop Slicer with formants, Stack, Prism, Xenology with their effects | -102.0, -104.9, -108.1, -116.9 | the effects above, inside them |
| Stereo, Grit | -114.4, -115.6 | sine and `tanh` |
| Strand, faint notes at the highest settings | -119.8 | its feedback |

Some things differ on purpose:

- The Delay with its feedback resonance turned far up grew without end. Its loop now bends what is above twice full scale. Songs that stay below that sound as before.
- CLAP and VST3 plugins with a second input get the sidechain. The Rust hosts gave them silence.
- `play`, `stop`, `set_position` and the `launch` actions of the control server answer `unavailable` while the app has no audio engine. The Rust app answered that it was done.
- A render of a clip whose file lies in the packs or in a folder that cannot be written goes to the settings folder. It went beside its source, into the app itself for a packaged one.
- A project whose recorded takes hold a note out of range is refused when it opens. It opened, and could not be opened again after the next save.

Beyond sound:

- MP3 and Ogg files are not the same bytes, because the encoders are other programs. FLAC files hold the same samples in other bytes.
- A project with a number too large for its field, such as a panel 1e300 wide, is refused. The Rust version read it as infinity and saved `null`.
- `mix_analyze` can round its summary the other way when a level lies exactly between two decimals.
- The editor of a built-in plugin is a window of the system. It was a dialog inside the main window.
