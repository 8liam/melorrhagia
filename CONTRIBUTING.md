# Contributing to Melorrhagia

Bug reports, plugin test results, docs fixes and code are all welcome. You do not need to know Blood to help: Melorrhagia has had little testing on Windows and Linux, so a clear bug report from either is worth a lot.

By taking part you agree to follow the [code of conduct](CODE_OF_CONDUCT.md).

## Where to start

| You want to | Go to |
| --- | --- |
| Ask a question | [A new issue](https://github.com/8liam/melorrhagia/issues/new?template=feature_request.yml) |
| Report a bug | [Bug report form](https://github.com/8liam/melorrhagia/issues/new?template=bug_report.yml) |
| Report a CLAP, VST3 or AU problem | [Plugin problem form](https://github.com/8liam/melorrhagia/issues/new?template=plugin_problem.yml) |
| Suggest a feature | [Feature request form](https://github.com/8liam/melorrhagia/issues/new?template=feature_request.yml) |
| Report a security hole | [SECURITY.md](SECURITY.md). Do not open a public issue |
| Find something to work on | Issues labelled [good first issue](https://github.com/8liam/melorrhagia/labels/good%20first%20issue) or [help wanted](https://github.com/8liam/melorrhagia/labels/help%20wanted), and the [known limitations](README.md#known-limitations) |

Small fixes can go straight to a pull request. For a new feature, a new dependency, a file format change or a large refactor, open an issue first and agree on the approach before you write code. That saves you from building something that cannot be merged.

## What happens to an issue

| Label | Meaning | Closes when |
| --- | --- | --- |
| `needs triage` | New. A maintainer has not read it yet | |
| `needs info` | Waiting for the reporter. Your reply removes the label | No reply for 14 days, then 7 more after a reminder |
| `good first issue`, `help wanted` | Checked and free to pick up | |
| any other, or none | | Nothing happens for 60 days, then 14 more after a reminder |

Pull requests get a reminder after 30 quiet days and close 14 days later. A comment or a commit restarts the clock, and a closed issue can be reopened if it still applies. The limits are in [stale.yml](.github/workflows/stale.yml).

To claim an issue, comment on it and a maintainer assigns you. If you go quiet for 14 days, someone else may take it over.

Every issue ends in one of two ways: a merged pull request that says `Fixes #123`, which closes it, or a comment that says why it was closed.

## Set up

Melorrhagia is written in [Blood](https://github.com/anomalyco/blood). Install the compiler:

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
```

Then, for your platform:

- macOS 15 or newer on Apple Silicon: the Xcode command line tools.
- Windows 10 or newer on x64: Git, for its bash.
- Linux on x64 with glibc 2.38 or newer: clang and lld 23 and a few libraries. [docs/development.md](docs/development.md#linux) has the command.

Fork the repository, then:

```sh
git clone https://github.com/<you>/melorrhagia.git
cd melorrhagia
git switch -c fix/short-description
blood test plugin.delay
```

[docs/development.md](docs/development.md#build-and-run) shows how to build and start the app. Its build cache lies in your home folder and grows to many GB. `BLOOD_CACHE_DIR` moves it and `BLOOD_CACHE_MAX_GB` limits it. While you work, check and test only the packages you change.

To keep your own settings and recent files out of it, set `MELORRHAGIA_CONFIG_DIR` and `MELORRHAGIA_CACHE_DIR` to scratch folders.

New to Blood? `blood guide language` prints the guide to the language. [docs/writing-blood.md](docs/writing-blood.md) has our conventions and the traps we met.

## Find your way around

The app is a set of packages in `daw/`. These are the folders most changes touch:

| Folder | What it holds |
| --- | --- |
| `daw/core` | Project model and every edit. No files, no window |
| `daw/engine`, `daw/audio-io` | Audio thread: renderer, sampler voices, mixer, export, then audio devices |
| `daw/plugin` | Built-in instruments and effects |
| `daw/hosting`, `daw/host-*` | CLAP, VST3 and AU hosting |
| `daw/project` | Undo, `.osp` files, settings, `.flp` import |
| `daw/state` | What the interface reads and every way to change it |
| `daw/blood-kit`, `daw/panels`, `daw/editors` | Widgets, then the browser, rack, mixer and dialogs, then the piano roll and playlist |
| `daw/app` | The app: window, menus, shortcuts, recording, control socket |
| `daw/control`, `daw/mcp` | Control protocol and the MCP server |
| `site` | The website, built with Astro |

[docs/architecture.md](docs/architecture.md) shows how they depend on each other, [docs/interface.md](docs/interface.md) how to write a panel, and [docs/writing-blood.md](docs/writing-blood.md#add-a-processor) how to add an instrument or effect.

## Rules for code

The full list is in [docs/writing-blood.md](docs/writing-blood.md). Reviews come back to these most:

- Nothing on the audio thread may allocate, lock or block. Read the [real-time rules](docs/plugins.md#real-time-rules) before you change `process`, `reset` or `set_param`.
- Old projects must open and sound the same. Never reuse or renumber a parameter id, change an existing parameter's range, or rename an `openstudio.*` id. Add a parameter with the next free id and a default that keeps the old sound. `daw/parity.sh` compares sounds and files with [frozen answers](docs/parity.md). Record new ones only for a change you meant.
- A change to what a user can do in a project needs matching MCP support in the same pull request. [AGENTS.md](AGENTS.md) lists the steps.
- A function that can fail returns an error. No `trap` in place of missing code. Keep the `caps` of a package as small as they are.
- Strings, sizes and limits go in a `config.blood`, and types in a `types.blood`.
- Fix one thing per pull request. Leave unrelated refactors and formatting out.

Add a test for a bug you fix or a behaviour you add. If you cannot test it, say why in the pull request.

A performance change needs numbers: measure before and after in the same way, and put both in the pull request.

## Assets and dependencies

- Only add sounds, presets, icons and images you made or that are free to redistribute under MIT or CC0. Name the source in the pull request.
- Do not add samples, artwork, presets or code from FL Studio or any other commercial product. Melorrhagia follows FL Studio's workflow with its own art and sound.
- Do not commit audio files over 100 KB. Tests generate their audio.
- The app takes nothing from outside this repository but packages of Blood itself and libraries of the system. `scripts/check-blood-deps.sh` holds the list. Agree on a new dependency in an issue first. Code under GPL, LGPL or AGPL is refused.

## Before you open a pull request

```sh
blood check --all-errors
blood lint
blood test <packages you changed>
daw/parity.sh <parts your change can reach>
```

Run `blood` from the root of the repository, one command at a time. CI runs all tests, so you do not have to: on Linux for a pull request, and on Linux, macOS and Windows once it is on `main`. `daw/check.sh` does the same on your machine. For a change in `site`, run `pnpm install`, `pnpm check` and `pnpm build` in that folder.

## Pull requests

- Write the title as a [conventional commit](https://www.conventionalcommits.org), 72 characters at most: `fix(mixer): keep solo state after undo`. Common types are `feat`, `fix`, `perf`, `refactor`, `test`, `docs` and `chore`.
- Fill in the template. Write `Fixes #123` for every issue the pull request finishes, so they close when it merges. For part of an issue, write `Part of #123`. Add a screenshot or a short recording for anything visible, and a rendered WAV or a description for anything audible.
- Open a draft if you want early feedback.
- Tick "Allow edits by maintainers" so small fixes do not need another round.
- CI checks, lints and tests every package on Linux. macOS and Windows follow after the merge, so say in the pull request which system you tried it on. On your first pull request a maintainer has to approve the run.
- `main` only takes pull requests with a passing "CI passed" check and no open review threads. Nobody can push to it directly or force-push it.

Reviews are done by volunteers, so allow some time. If a pull request has gone quiet, leave a comment on it.

### AI tools

You may use AI tools. You are the author of what you submit: read every line, run it, and be able to explain it in review. Pull requests and issues that nobody has read or tested get closed.

## Licence

Melorrhagia is under the [MIT license](LICENSE), and the sample packs are under [CC0 1.0](assets/packs/LICENSE.txt). By contributing you agree that your work is released under the same terms, and you confirm that you have the right to submit it. There is no CLA to sign.
