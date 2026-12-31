# Building and releasing Melorrhagia

## CI

CI runs on pushes to `main` and on pull requests.

| Job | Does |
| --- | --- |
| Blood | On Ubuntu 24.04 for a pull request, and on macOS 15 and Windows Server 2025 too for `main`: compares sounds, files and answers with [the frozen ones](parity.md), then checks, lints and tests every package. Two machines for each system share the work: `ui` tests the app and the interface folders, `rest` does everything else |
| Check dependencies | Fails when a package takes something new from outside the repository |
| Lint installers | Checks `install.sh` and `install.ps1` |
| Build site | Type check and build of the website, when `site/` changed |
| CI passed | Fails if any other job does. The ruleset on `main` requires this one |

A pull request that only touches docs or the site skips the Blood job. On `main` the Blood workflow also builds the packages for users on all three systems, starts each from its archive, and keeps the archives for five days. To try a branch, run that workflow by hand with "only_installers" on.

The log prints the name of each folder of `daw/` before its tests, so the last one in the log of a run that was stopped is the one to look at. On Windows, a folder that takes many times longer than before may have a link error: Blood then builds and links each test alone, and prints the error when the folder ends.

GitHub sometimes has no macOS machine and cancels a job after 15 minutes with "The job was not acquired by Runner". The workflow "Retry refused runners" starts such jobs of a push to `main` again, up to four tries in all. It leaves a run alone when any job failed for another reason.

## Make a release

Releases are manual. Pushing a tag publishes nothing.

1. Set the new version in these five files and merge that to `main`. `scripts/package-blood.sh` stops when one of them differs from the first.
   - `daw/app/launcher/package.blood`, the program
   - `daw/hosting/helper/package.blood`, the plugin helper
   - `daw/panels/dialogs/settings_view.blood`, what the settings show
   - `daw/host-common/config.blood`, what plugins are told
   - `daw/mcp/config.blood`, what MCP clients are told
2. Open Actions > Release > Run workflow on `main`. Leave "prerelease" on for alpha and beta builds.
3. The run refuses a version whose `v<version>` tag exists. It builds the archives for macOS on Apple Silicon, Windows x64 and Linux x64 with SHA-256 files beside them, checks the sums, creates the tag on the commit it built, and publishes a GitHub release. The notes are grouped by pull request label, as set in `.github/release.yml`.

A published release is final. Its tag cannot be moved or deleted and its files cannot be replaced, so fix a bad release with a new version.

Turn "publish" off to build the archives without making a release. `install.sh` and `install.ps1` pick the newest release that has a build for the machine, prereleases included.

## Packages from the Blood sources

One command builds the app and packs it for the system it runs on. [development.md](development.md#requirements) lists what it needs.

```sh
scripts/package-blood.sh                    # into target/blood/packages
scripts/check-package.sh target/blood/packages/melorrhagia-*-macos-arm64.zip
```

| | macOS | Linux | Windows |
| --- | --- | --- | --- |
| Program | `Contents/MacOS/melorrhagia` | `bin/melorrhagia` | `melorrhagia.exe` |
| Library with the app | `Contents/Frameworks` | `lib/melorrhagia` | `melorrhagia.dll` |
| `melorrhagia-plugin-host` | `Contents/MacOS` | `lib/melorrhagia` | beside the program |
| `melorrhagia-mcp` | `Contents/MacOS` | `bin` | beside the program |
| `packs`, `presets`, `demo`, `licenses` | `Contents/Resources` | `share/melorrhagia` | beside the program |
| Oldest system | macOS 15 on Apple Silicon | glibc 2.38, x64 with AVX2 | Windows 10, x64 with AVX2 |

Blood builds for x86-64-v3 by default, which needs AVX2. `BLOOD_CPU=x86-64 scripts/package-blood.sh` builds for every x64 processor.

On Linux the script fetches wgpu-native, which draws the window, checks its SHA-256 and links it into the library. wgpu-native is written in Rust. Blood's `ui` has no other renderer on Linux.

The window of an installed app makes sound. A build that has no `packs` where a package keeps them stays silent unless `--audible` is given, and so do `--capture`, `--bench` and `--script` everywhere.

On macOS the package declares the file type `.osp`, on Linux the archive has its description and icon, and on Windows `install.ps1` registers it.

`check-package.sh` unpacks the archive into a folder with spaces and letters of other alphabets, takes away the right to write there, and lets the app draw the demo song. On macOS a sandbox also denies it the source tree. It opens no window and no sound device.

The icons are in `assets/icons/`. The macOS bundle uses `melorrhagia.icns`, Windows embeds `melorrhagia.ico` in the program, and the Linux archive installs `melorrhagia-256.png` and `melorrhagia-512.png` into the matching folders of the icon theme.

`packaging/blood/licenses/NOTICE.md` lists what the packages contain. Add a line when a part of `daw/` follows the code of others. Write `wgpu-native.txt` anew when `scripts/install-wgpu-native.sh` gets another version.

## Release archives

No release has been published yet. Once there is one, `install.sh` and `install.ps1` do these steps for you.

- **macOS**: extract the ZIP and move `Melorrhagia.app` to Applications. The bundle is ad-hoc signed, so Gatekeeper may ask for approval on first launch.
- **Windows**: extract the ZIP and start `melorrhagia.exe`.
- **Linux**: extract the tarball and run `bin/melorrhagia`. For a desktop launcher, run `mkdir -p ~/.local && cp -r bin lib share ~/.local/` from the top folder of the archive. The session needs `~/.local/bin` on its PATH.

Linux needs a Wayland or X11 session, a working GPU driver, ALSA and the matching desktop libraries. On minimal Ubuntu installations, install `libasound2t64 libatomic1 libfontconfig1 libfreetype6 libharfbuzz0b libwayland-client0 libwayland-cursor0 libxcb1 libxcb-randr0 libxkbcommon0 libxkbcommon-x11-0 libvulkan1 fonts-dejavu-core`. File dialogs need the XDG Desktop Portal backend for your desktop.

Verify an archive in the folder of its checksum with `sha256sum -c <archive>.sha256` on Linux or `shasum -a 256 -c <archive>.sha256` on macOS. On Windows, compare `Get-FileHash -Algorithm SHA256 <archive>` with the hash in the file beside it.
