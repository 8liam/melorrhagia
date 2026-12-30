# Building and releasing Melorrhagia

CI runs on pushes to `main` and on pull requests. It checks formatting, then
runs clippy with warnings denied and the whole test suite on Ubuntu 24.04,
macOS 15 (arm64) and Windows Server 2025. A few tests that assert wall-clock
CPU budgets are skipped there, because shared runners vary too much. They
still run with a plain `cargo test`. A pull request that only touches docs or
the site skips the Rust jobs. The ruleset on `main` requires the "CI passed"
job, which fails if any other job does.

Releases are manual. Nothing is published by pushing a tag.

1. Bump `version` under `[workspace.package]` in `Cargo.toml`, run
   `cargo check` to refresh `Cargo.lock`, set the same `version` in
   `daw/app/launcher/package.blood`, and merge that to `main`.
2. Open Actions > Release > Run workflow on `main`. Leave "prerelease" on
   for alpha and beta builds.
3. The run refuses a version whose `v<version>` tag already exists. It builds
   macOS arm64, Windows x64 and Linux x64 archives with SHA-256 sidecars,
   checks the checksums, then creates the `v<version>` tag on the commit it
   built and publishes a GitHub release with generated notes. The notes are
   grouped by pull request label, as set in `.github/release.yml`.

A published release is final. Its tag cannot be moved or deleted and its files
cannot be replaced, so fix a bad release by bumping the version.

Turn "publish" off to build the archives as Actions artifacts without making
a release. `install.sh` and `install.ps1` pick the newest release that has a
build for the machine, prereleases included.

All release builds require the icons in `assets/icons/`. The macOS bundle
uses `melorrhagia.icns`, Windows embeds `melorrhagia.ico` in the executable,
and the Linux archive installs `melorrhagia-256.png` and `melorrhagia-512.png`
into the matching icon theme directories. Local Cargo builds and Unix
packaging work with an incomplete icon checkout.

## Packages from the Blood sources

One command builds the port in `daw/` and packs it for the system it runs on.
Nothing in the package comes from `crates/`.

```sh
scripts/package-blood.sh                    # into target/blood/packages
scripts/check-package.sh target/blood/packages/melorrhagia-*-macos-arm64.zip
```

It needs `blood`, and on Windows it runs in Git's bash. Linux also needs
clang 23 with its lld and the libraries that
`.github/actions/setup-blood/action.yml` installs. The script fetches
wgpu-native, which draws the window there, checks its SHA-256 and links it
into the library. wgpu-native is itself written in Rust. It is the one part of
the Linux package that is, and Blood's `ui` has no other renderer on Linux.

| | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Program | `Contents/MacOS/melorrhagia` | `bin/melorrhagia` | `melorrhagia.exe` |
| Library with the app | `Contents/Frameworks` | `lib/melorrhagia` | `melorrhagia.dll` |
| `melorrhagia-plugin-host` | `Contents/MacOS` | `lib/melorrhagia` | beside the program |
| `melorrhagia-mcp`, once `daw/mcp/server/main.blood` exists | `Contents/MacOS` | `bin` | beside the program |
| `packs`, `presets`, `demo`, `licenses` | `Contents/Resources` | `share/melorrhagia` | beside the program |
| Oldest system | macOS 15 on Apple Silicon | glibc 2.38, x64 with AVX2 | Windows 10, x64 with AVX2 |

The Rust packages run on x64 processors without AVX2. Blood builds for
x86-64-v3 by default. `BLOOD_CPU=x86-64 scripts/package-blood.sh` builds for
all of them.

The window of an installed app makes sound. A build that has no `packs` where
a package keeps them, and `--capture`, `--bench` and `--script` everywhere,
stay silent unless `--audible` is given.

On macOS the package declares the file type `.osp`, on Linux the archive has
its description and icon, and on Windows `install.ps1` registers it.

`check-package.sh` unpacks the archive into a folder with spaces and letters
of other alphabets, takes away the right to write there, and lets the app draw
the demo song. On macOS a sandbox also denies it the source tree. It opens no
window and no sound device. The workflow `blood.yml` does both steps on the
three systems for each push to `main` and keeps the packages for five days. To
try a branch, run it by hand with "only_installers" on.

To release these packages, change `PACKAGE_FROM: rust` to `blood` in
`.github/workflows/release.yml`.

`packaging/blood/licenses/NOTICE.md` lists what the packages contain. Add a
line when a part of `daw/` follows the code of others. Write
`wgpu-native.txt` anew when `scripts/install-wgpu-native.sh` gets another
version.

## Local builds

Rustup uses the version in `rust-toolchain.toml`.

- macOS requires Xcode with Metal support.
- Windows requires the MSVC C++ build tools and Windows SDK with `rc.exe`
  and `fxc.exe`. A Windows release build uses the GUI subsystem.
- Ubuntu 24.04 build dependencies include ALSA, Fontconfig, FreeType, X11/XCB,
  Wayland and XKB. Install them with
  `sudo bash scripts/install-linux-build-deps.sh`.

```sh
cargo fmt --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p melorrhagia
```

Cmd on macOS maps to Ctrl on Windows and Linux. Stop All Sound uses Ctrl+Shift+H
on Windows and Linux so Ctrl+H remains available for text replacement. The
Linux Browser shortcut uses F8 because desktop window managers can reserve
Alt+F8. F1 shows the shortcuts for the running platform.

Config and cache directories can be overridden with
`MELORRHAGIA_CONFIG_DIR` and `MELORRHAGIA_CACHE_DIR`. Default locations follow
the host conventions.

| Platform | Config | Cache |
| --- | --- | --- |
| macOS | `~/Library/Application Support/melorrhagia` | `~/Library/Caches/melorrhagia` |
| Windows | `%APPDATA%\melorrhagia` | `%LOCALAPPDATA%\melorrhagia` |
| Linux | `$XDG_CONFIG_HOME/melorrhagia` or `~/.config/melorrhagia` | `$XDG_CACHE_HOME/melorrhagia` or `~/.cache/melorrhagia` |

On first launch without a `melorrhagia` settings folder, the app and the MCP
server copy the one named `featherdaw`, if FeatherDAW is installed. That folder
stays as it is, and the cache is rebuilt.

## Release archives

- **macOS**. Extract the ZIP and move `Melorrhagia.app` to Applications. The
  bundle is ad-hoc signed. Gatekeeper may require approval on first launch.
- **Windows**. Extract the ZIP and start `melorrhagia.exe`.
- **Linux**. Extract the tarball on Ubuntu 24.04 or a compatible distribution,
  then run `bin/melorrhagia`. For a desktop launcher, copy the extracted
  `bin` and `share` trees into `~/.local`. Run
  `mkdir -p ~/.local && cp -r bin share ~/.local/` from the archive's
  top-level directory. The session needs `~/.local/bin` on its PATH.

Linux needs a Wayland or X11 session, a working GPU driver, ALSA and the
matching desktop libraries. On minimal Ubuntu installations, install
`libasound2t64 libfontconfig1 libfreetype6 libwayland-client0
libwayland-cursor0 libxcb1 libxkbcommon0 libxkbcommon-x11-0 libvulkan1
fonts-dejavu-core`. The Blood package also needs `libharfbuzz0b
libxcb-randr0 libatomic1`. Install the XDG Desktop Portal backend for your desktop
for native file dialogs.

Verify an archive in the same directory as its checksum with
`sha256sum -c <archive>.sha256` on Linux or
`shasum -a 256 -c <archive>.sha256` on macOS. On Windows, compare
`Get-FileHash -Algorithm SHA256 <archive>` with the hash in the sidecar.
