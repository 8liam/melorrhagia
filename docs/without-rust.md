# Removing the Rust sources

The app was written in Rust (`crates/`) and ported to Blood (`daw/`). This page prepares the pull request that deletes `crates/`: what depends on it, what proves the port afterwards, and how to do it. Until then both live side by side and `daw/parity.sh` compares them, see [porting.md](porting.md#parity-with-the-rust-code).

After the removal the last commit with `crates/` still builds. Check it out in a second worktree to compare something with Rust again.

## Frozen answers

`daw/parity.sh frozen` repeats the comparison without Rust. What the Rust program wrote is in `daw/parity/frozen/data`, and the Blood code has to give the same answers from it.

```sh
daw/parity.sh frozen                  # all parts but mcp
daw/parity.sh frozen mcp              # the MCP server, which needs two more programs
daw/parity.sh frozen audio session    # some of them
daw/parity.sh record audio            # after a change of sound or behaviour that was meant
```

Each part has two files:

- `<part>.tar.zst` holds what Rust read and what it answered: projects, edits, requests, input sounds, and every answer that is text. `zstd -dc --long=23 FILE | tar x` opens it. It does not change again.
- `<part>.txt` has one line for each result that is not in the archive: a name, a tab and the answer. For a sound that is a digest of its samples, its length, peak and RMS level, and how close it was to Rust's when it was frozen. Text answers are there only where Blood and Rust differ, such as a value that the other maths library rounds up.

The parts `live` and `mcp` have a `.jsonl` alone, the answers of the control server and of the MCP server.

The check is stricter than the comparison with Rust. That one allows -120 dBFS and 1e-5 in a measured number, because two maths libraries are at work. Here everything has to be bit equal, on every system. Only `live` and `mcp` keep their limit of 1e-5. A part runs in a file system in memory, at the path the Rust checkout had, so no answer depends on the machine and nothing touches the settings of the user. `live` needs a real socket and `mcp` starts the server, so both work in a temporary folder. They do not run on Windows.

| Part | Size in KB | Results | What is left out against the comparison with Rust |
| --- | ---: | ---: | --- |
| `audio` | 327 | 490 | |
| `kit` | 163 | 18 | |
| `engine` | 3,509 | 17 | |
| `export` | 759 | 72 | |
| `compile` | 217 | 72 | Rust's decoded samples. All projects but one decode the packs here |
| `project` | 38 | 3,097 | |
| `edits` | 207 | 4,500 | |
| `files` | 868 | 5,988 | |
| `media` | 4,316 | 56 | |
| `compose` | 701 | 3,972 | 7 of 8 calls |
| `analysis` | 1,606 | 8,392 | 12 of 13 sounds, and the six whole songs. `engine` analyses two demos instead |
| `flp` | 111 | 7,462 | |
| `presets` | 275 | 2,987 | |
| `preset-sound` | 230 | 543 | |
| `control` | 1,095 | 46,992 | |
| `session` | 1,510 | 2,484 | The contents of one zip package. `files` reads packages |
| `live` | 147 | 557 | Six requests to play, stop and record: without an engine the port refuses them, unlike Rust |
| `mcp` | 504 | 542 | The plugins of the system. The comparison inside two running apps, `daw/parity.sh mcp-live` |
| Total | 16,582 | | `maths` only prints a report |

All parts but `mcp` take about half a minute on an Apple Silicon Mac, after one to two minutes for a build from nothing. In the Blood workflow the build and the parts took 2:12 minutes on Linux, 2:44 on Windows and 3:17 on macOS, each time from nothing. Runs on macOS start from the build of `main`. `mcp` is a step of its own and took 1:29 on Linux and 2:19 on macOS.

### What it catches

Three changes were tried, each undone afterwards: 1.0 became 1.0001 in the low-pass of the delay's feedback, one word changed in an error message, and the full scale of 24-bit WAV files moved from 8,388,607 to 8,388,608. The parts `audio`, `preset-sound`, `compile` and `engine` failed for the first, `control` and `session` for the second, `export` and `session` for the third. The peak levels had not moved by a hundredth of a decibel.

The first real catch came before this was merged: a faster Fourier transform changed four sounds of the Convolver. It was meant, and the comparison with Rust showed that they had become bit equal to it.

`mcp` was tried with one letter of an error message: 23 answers differed.

### What it does not catch

- A sound that no case plays. The cases are those of Rust. A new processor or command gets its tests in its own package.
- Whether a changed sound is better or worse. The text shows only peak and RMS, so listen, and compare a render from before with `cmp` or a null test.
- The window, plugin hosting, audio devices and speed. These never were in it.
- A picture of the analysis with bars and sections, which only whole songs have.
- Three details on Windows, where the port goes its own way: the zip entries name Windows as their system, the relative path of `folder/..` is shortened, and an absolute path keeps a last `/.`. `daw/parity` translates them, because the answers come from macOS.
- Installed plugins in the answers of `mcp`. They depend on the machine, so its list of processors holds only those of the app.
- Paths with a backslash in a file name on macOS and Linux. The file system in memory takes it for a separator.

### A change that is meant

1. Run `daw/parity.sh frozen` and read what differs. Nothing else than you meant may be there.
2. Run `daw/parity.sh record PART...` for those parts.
3. Look at `git diff daw/parity/frozen/data`. Each line is one result. A changed sound says "not compared with Rust" from now on, and the others keep what they said.
4. Commit the text in the same commit as the change, and say in its message what sounds or answers differently.

While Rust is here, change it too, or let `daw/parity.sh` say how far both are apart. To freeze a part anew, run `daw/parity.sh` first and see it pass: `pack` records whatever Blood answers, right or wrong. Then write the golden data in a checkout whose path may be public, and run `daw/parity.sh pack CHECKOUT PART...`. Run `session` on its own there: it saves a preset that `files` would list.

## What depends on Rust

"Moved" was done together with this page. "Goes" and "rewritten" happen at the removal, by [the script](#the-removal) or by hand.

| What | Why it needs Rust | What happens |
| --- | --- | --- |
| `daw/project/fixtures/*.osp` | Lay in `crates/project/tests`, tests of `daw/project` read them | Moved. The Rust tests read them there |
| `daw/parity/atlas.sfz` | Lay beside the Rust example, parity plays it | Moved. The Rust example reads it there |
| `daw/parity.sh` | Builds and runs the Rust example | Script: keeps `frozen` and `record`, the first without a name |
| `daw/parity/*_speed.blood`, `instances_report.blood`, `speed_report.blood`, `device_*.blood` | Read golden data that Rust writes | By hand: they no longer have data. Delete them, or let them read the frozen files |
| `daw/parity`: branches for the live comparison | Limits, `Difference` and the golden `.f32` files | By hand, later: they do no harm |
| `daw/hosting/run.sh compare`, `compare.py`, `rust-bench/` | Compares with the Rust hosts | Script: goes. The rest of `run.sh` stays |
| `daw/codec-mp3/compare.sh`, `daw/codec-mp3/compare/` | Compares with `rusty_mp3` and symphonia | Script: goes |
| `daw/codec-compare/`, `scripts/codecs/` | Compares with the Rust codecs, and copies tables from the cargo registry | Script: goes. The tables are in `daw/codec-*` |
| `scripts/cargo-slot.sh`, `seed-target.sh`, `prune-targets.sh`, `install-nextest.sh`, `install-linux-build-deps.sh` | Run cargo | Script: goes. `.github/actions/setup-blood` lists the Linux libraries |
| `scripts/package-unix.sh`, `packaging/linux/`, `packaging/macos/` | Pack the Rust program | Script: goes. `scripts/package-blood.sh` and `packaging/blood/` replace them |
| `scripts/package-blood.sh` | Compares its version with `Cargo.toml` | Script: rewritten |
| `scripts/blood/capture.sh`, `capture-sheets.py` | Take pictures of the Rust app | Script: goes. `daw/app` takes pictures with `--scenes` and `--capture` |
| `scripts/blood/build-sprites.py` | Writes `crates/ui/src/blood/sheet.rs` and calls `rustfmt` | By hand: has to write `daw/blood-kit/sheet.blood`. Until then the sprites cannot be made again |
| `scripts/blood/build-icons.py` | A comment names the Rust brush | By hand |
| `assets/icons/build.sh`, `daw/ui-fork/build-shaders.sh` | Use `resvg` and `naga`, tools that cargo can install | Stay. Neither needs `crates/`, and both can come from elsewhere |
| `.github/workflows/ci.yml` | Jobs `fmt`, `dependencies`, `test`, `prune-caches`, and the filter for changed areas | Script: rewritten, see below |
| `.github/workflows/blood.yml` | Runs beside the CI | Script: becomes a part of it |
| `.github/workflows/release.yml` | `PACKAGE_FROM: rust` and the steps for it | Script: only the Blood steps stay |
| `.github/cargo/`, `.github/dependabot.yml` | Settings for cargo | Script: goes. GitHub Actions and npm keep their updates |
| `.github/PULL_REQUEST_TEMPLATE.md` | Asks for `cargo fmt` and clippy | Script: asks for the Blood checks |
| `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `deny.toml`, `rust-toolchain.toml` | The Rust workspace | Script: goes |
| `workspace.blood` | A comment | Script: rewritten |
| `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `docs/development.md`, `docs/releasing.md` | Say how to build, test and release with cargo | By hand, in the same pull request |
| `site/src/components/mcp/mcp.config.ts`, `mcp-guide.config.ts` | Tell visitors to build the MCP server with cargo | By hand, in the same pull request |
| `docs/architecture.md`, `blood.md`, `design.md`, `mcp.md`, `plugins.md`, `flp-import.md` | Name Rust files | By hand: name the Blood files. A test in `crates/mcp` reads `mcp.md` and goes with it |
| `site/src/assets/plugins/README.md` | Names the Rust gallery | By hand. `daw/panels/param_editor/gallery` replaces it |
| `docs/porting*.md`, `port-plan.md` | Records of the port | Stay until #69 replaces them with `parity.md` and `writing-blood.md` |
| `docs/fl-parity.md`, `fl-features.md`, `fl-visual-qa.md` | Records of the port | Go with #69 |
| Comments in `daw/` | Name the Rust file that a package or a test comes from | Stay, or change when the file is touched. No test reads `crates/` |
| `packaging/blood/licenses/` | Names two crates whose tables the port took | Stays: the licences go on |
| `LICENSE`, `CODEOWNERS`, issue templates, `install.sh`, `install.ps1`, the code of the site | Nothing | Stay |

## The removal

```sh
scripts/remove-rust.py          # deletes and rewrites, commits nothing
scripts/remove-rust.py --list   # the lines that a person still has to rewrite
```

The script stops where a file no longer looks as it expects. Afterwards:

1. Rewrite the documents and the two files of the site from the table. `--list` counts the lines.
2. Run `scripts/check-blood-deps.sh`, `daw/check.sh`, `daw/parity.sh`, `scripts/package-blood.sh`, and `pnpm check && pnpm build` in `site`.
3. In the same pull request, delete this script's entry here and what is no longer true on this page.
4. Close the open pull requests of dependabot for cargo.

### Before it

- [x] The app, the panels and the MCP server in Blood are on `main`, with their tests.
- [ ] A release was built with `PACKAGE_FROM: blood` and tried on all three systems.
- [ ] `daw/parity.sh` passes in full one last time, and the frozen files are from that state. Run `files` in a call without `session`: in one call the Rust program saves the preset "Session bell" where `files` then lists it, and one preset list differs.
- [ ] `scripts/blood/build-sprites.py` writes the Blood table.

### CI afterwards

"CI passed" stays the one check that `main` requires.

| Job | Before | After |
| --- | --- | --- |
| Find changed areas | Rust, site | Blood, site |
| Format | `cargo fmt` | Goes. Blood 0.0.26 has no formatter. `blood lint` covers part of it |
| Check dependencies | `cargo deny`: licences, advisories, sources | `scripts/check-blood-deps.sh`: only packages of the pinned Blood release, and only the system libraries on its list. There is no database of advisories for Blood. Licence texts are in `packaging/blood/licenses` |
| Test on three systems | clippy, nextest, doc tests | The Blood workflow, called from `ci.yml`: `daw/parity.sh`, then `daw/check.sh` with check, lint and tests |
| Prune old caches | Rust caches | Goes |
| Lint installers | `install.sh`, `install.ps1` | The same |
| Build site | pnpm check and build | The same |
| Packages | `release.yml` from Rust or Blood | `release.yml` from Blood, and `blood.yml` packs and starts the app on `main` |

Today a failing Blood test does not stop a merge, because `blood.yml` is not in "CI passed". After the removal it does.

### Rehearsal

The script ran in a copy of the repository without `crates/` and the Cargo files, on an Apple Silicon Mac on 30 December 2026:

| Check | Result |
| --- | --- |
| `daw/parity.sh`, all 17 parts | 0 differences |
| `blood check`, `blood lint` | No errors |
| `blood test` of the workspace | 5,010 passed, 15 skipped because they belong to another system |
| `scripts/package-blood.sh` | A zip of 13.4 MB |
| `pnpm check` and `pnpm build` in `site` | Built |
| `actionlint` and `shellcheck` on what the script writes | Clean |

385 lines in documents and comments still named the Rust code afterwards. The script lists them.
