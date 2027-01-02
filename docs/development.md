# Development

How to build, run, check and photograph Melorrhagia. [CONTRIBUTING.md](../CONTRIBUTING.md) covers how to send a change, and [writing-blood.md](writing-blood.md) how to write one.

## Requirements

Blood 0.0.26 on every system. `workspace.blood` pins the version.

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH=$HOME/.blood/bin:$PATH
```

Most of the work so far was done on macOS.

### macOS

macOS 15 or newer on Apple Silicon, with the Xcode command line tools: `xcode-select --install`.

### Windows

Windows 10 or newer on x64. The scripts run in the bash that comes with Git.

### Linux

x64 with glibc 2.38 or newer, such as Ubuntu 24.04. The window needs clang and lld 23, which come from [apt.llvm.org](https://apt.llvm.org), and these packages:

```sh
sudo apt-get install clang-23 lld-23 libasound2-dev libwayland-dev wayland-protocols \
  libxkbcommon-dev libxcb1-dev libxcb-randr0-dev libfreetype-dev libharfbuzz-dev \
  libfontconfig-dev
```

`scripts/install-wgpu-native.sh` fetches wgpu-native, which draws the window there. `scripts/package-blood.sh` runs it for you. [.github/actions/setup-blood](../.github/actions/setup-blood/action.yml) is the setup that CI uses.

## Build and run

From the root of the repository:

```sh
mkdir -p target/blood
blood build app --release --emit cdylib -o target/blood/libmelorrhagia.dylib
blood build app.launcher.main --release -o target/blood/melorrhagia

export MELORRHAGIA_CONFIG_DIR=$(mktemp -d) MELORRHAGIA_CACHE_DIR=$(mktemp -d)
target/blood/melorrhagia assets/demo/night-drive.osp --audible
```

The library is `libmelorrhagia.so` on Linux and `melorrhagia.dll` on Windows. The two variables keep your own settings out of it.

A build in the source tree is silent unless you pass `--audible`. Meters and playhead move either way, so tests and pictures never make noise.

| Argument | Effect |
| --- | --- |
| `--audible` | Let the sound out |
| `--play` | Start playback once the project is open |
| `--song` | Start in song mode |
| `--debug-overlay` | Show frame times, load and dropouts |

[daw/app/README.md](../daw/app/README.md#build-and-run) has the arguments for pictures and measurements. To build what users download, run `scripts/package-blood.sh`. [releasing.md](releasing.md#packages-from-the-blood-sources) describes it.

### The other programs

```sh
blood build hosting.helper.main --release -o target/blood/melorrhagia-plugin-host
blood build studio_mcp.server.main --release -o target/blood/melorrhagia-mcp
```

The app looks for `melorrhagia-plugin-host` beside itself. Without it, there is no plugin scan and no sandbox. [mcp.md](mcp.md#10-using-melorrhagia-mcp) says how to connect the MCP server.

## Settings and cache

| Platform | Settings | Cache |
| --- | --- | --- |
| macOS | `~/Library/Application Support/melorrhagia` | `~/Library/Caches/melorrhagia` |
| Windows | `%APPDATA%\melorrhagia` | `%LOCALAPPDATA%\melorrhagia` |
| Linux | `$XDG_CONFIG_HOME/melorrhagia` or `~/.config/melorrhagia` | `$XDG_CACHE_HOME/melorrhagia` or `~/.cache/melorrhagia` |

On first launch without a `melorrhagia` settings folder, the app and the MCP server copy the one named `featherdaw`, if FeatherDAW is installed. That folder stays as it is, and the cache is built again.

| Variable | Effect |
| --- | --- |
| `MELORRHAGIA_CONFIG_DIR` | Replaces the settings folder, which also holds autosaves and the list of sample folders |
| `MELORRHAGIA_CACHE_DIR` | Replaces the cache folder |
| `MELORRHAGIA_CONTROL` | `0` starts the app without its control socket |
| `MELORRHAGIA_MCP_LOG` | How much the MCP server logs |

The audio device, sample rate and buffer size are in Options > Audio and MIDI settings.

## Checks

From the root of the repository:

```sh
blood check --all-errors
blood lint
blood test plugin.delay     # one package. blood test alone runs them all
blood test engine --release # faster for engine and the packages in daw/plugin
daw/parity.sh audio         # one part of the frozen answers
```

`daw/check.sh` runs the check, the linter and all tests, as CI does. `daw/check.sh ui` and `daw/check.sh rest` are the two halves CI runs. It takes a while, so test the packages you changed and leave the rest to CI. There is no formatter.

[parity.md](parity.md) explains the frozen answers: sounds, project files, edits and server replies that must come out the same bit for bit.

`scripts/check-blood-deps.sh` fails when a package takes something from outside the repository that is not on its list.

## Several checkouts on one computer

Blood's build cache lies in your home folder, is shared by all checkouts, and grows by gigabytes. Move it to a disk with room and give it a limit:

```sh
export BLOOD_CACHE_DIR=/path/on/a/big/disk BLOOD_CACHE_MAX_GB=60
export BLOOD_LTO=off
```

On macOS a release build uses ThinLTO unless you turn it off, and then optimises nearly the whole app again after every edit. Without it, building the app after a change of one line took 4 seconds instead of 25 on an Apple M6, and 9 seconds of processor time instead of 250. The app runs a little slower, and a few plugins can take up to twice as long. Set the variable for this repository only, not in your shell profile. `--lto thin` on the command line overrides it, and `scripts/package-blood.sh` passes that itself.

Build and test in one checkout at a time.

## Speed

```sh
blood bench daw/plugin/dsp                             # functions of one package
target/blood/melorrhagia --bench assets/demo/black-ice.osp   # frames of the window
daw/parity.sh engine                                   # whole songs, against the frozen answers
```

[performance.md](performance.md) has the rules and the numbers of today. Measure before and after a change in the same way, with `--release --lto thin`. For `daw/parity.sh engine`, set `BLOOD_LTO=thin`.

## Pictures of the window

`--scenes` draws any state of the window into PNG files, without opening one:

```sh
mkdir -p OUT
target/blood/melorrhagia --scenes OUT daw/app/scenes.txt "mixer piano-roll" assets/demo/black-ice.osp
python3 scripts/blood/check-hue.py OUT/*.png
```

[scenes.txt](../daw/app/scenes.txt) lists the clicks, keys and dialogs for each picture. The words choose the scenes whose names hold one of them. A new dialog, menu or panel gets a scene there. `--capture FOLDER PROJECT.osp` plays the project without sound for three seconds and saves the window once in each theme. Both need a graphics card.

[design.md](design.md) has the measures to hold a picture against. `check-hue.py` fails when a picture has a color that is not blood. It needs a Python with Pillow.

Marks and widgets on their own:

```sh
mkdir -p FOLDER
blood run daw/blood-kit/gallery -- FOLDER
```

## Plugin pictures

The plugin pictures on the website lie in `site/src/assets/plugins`. The [README there](../site/src/assets/plugins/README.md) says how to take them again after an editor changes, or when you add a built-in.

## Sample packs

The WAV files in `assets/packs` are synthesized. Make them again with:

```sh
python3 scripts/generate-packs.py
```
