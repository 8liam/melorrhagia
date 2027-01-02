# Agent rules for Melorrhagia

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. Its rules for code, assets, dependencies and pull requests apply to agents too. `main` only takes pull requests: never try to push to it.

## Share the machine

Several agents often build this workspace on one computer at once. Keep each one's share small.

- Before the first `blood` command, set `BLOOD_CACHE_DIR` to a folder on a disk with room, and `BLOOD_CACHE_MAX_GB` to limit it. The cache grows by gigabytes. Set `BLOOD_LTO=off` as well, for this repository only: on macOS a release build of the app otherwise optimises nearly the whole app again after every edit.
- Run `blood` from the root of the repository. Run one `blood check`, `blood lint`, `blood test` or build at a time in a worktree: two would wait for each other or fight over memory. Do not raise `BLOOD_JOBS`.
- While you work, check and test only the packages you changed: `blood test <package>`. Add `--release` for packages in `daw/plugin` and for `engine`, whose tests then take a fraction of the time. Leave it out for `control` and `app`, where the first run costs more, and when you look for a bug that only shows without optimisation.
- Leave `daw/check.sh` and tests of the whole workspace to CI. A pull request runs them on Linux, and `main` on Linux, macOS and Windows. For code that only macOS or Windows runs, test the packages you changed on that system, or start the Blood workflow by hand on your branch. Run everything here only for a change that CI cannot cover, and once. Report local results as partial.
- Never start a virtual machine or a container runtime (Colima, Docker, Lima). One took 24 GB, the Mac ran out of memory and restarted. Test Linux and Windows in CI.
- Do not poll with `sleep`. Start a long command in the background and wait for its completion notice.

## Keep issues in step with the code

- Before you start, search the open issues for the same work. If there is one, use its "Done when" list.
- Put `Fixes #N` in the pull request description for every open issue the change finishes, and `Part of #N` for one it only advances.
- If you find that an open issue is already solved, say so in your report with the file that solves it, so it can be closed.
- When you lift a limitation, remove it from "Known limitations" in `README.md` and from the limits sections in `docs/` in the same change.

## Run the app without side effects

- Set `MELORRHAGIA_CONFIG_DIR` and `MELORRHAGIA_CACHE_DIR` to scratch folders for each run. The real settings and projects belong to the user.
- Look at the window with `--scenes`, `--capture` or `--script`. They open no window and make no sound. [docs/development.md](docs/development.md#pictures-of-the-window) has the commands.
- Do not pass `--audible`.

## Keep sounds and files as they are

`daw/parity.sh` compares sounds, project files, edits and server answers with frozen ones. Read [docs/parity.md](docs/parity.md) before you run `daw/parity.sh record`, and record only what the change was meant to alter.

## Everything visible is blood

Read [docs/blood.md](docs/blood.md) before you change anything a user can see. Colors come from the theme, marks are drawn with the kit in `daw/blood-kit`, and text stays in the interface font: there is no custom typeface. Run `scripts/blood/check-hue.py` on a picture of what you changed.

## Keep the MCP server in step with the app

The MCP server (`daw/mcp`, program `melorrhagia-mcp`) is a first-class way to use Melorrhagia. Maintain it alongside every new feature.

- A feature that adds or changes something a user can do in a project (channels, patterns, notes, playlist, mixer, effects, automation, plugins, settings, export) also gets matching MCP support in the same change: a `Command` in `daw/control`, live handling in `daw/app/control_server`, and a tool in `daw/mcp`.
- A change to an existing behaviour updates the MCP tools that use it, so they never act on stale assumptions.
- A change to the control wire format bumps `PROTOCOL_VERSION` in `daw/control`.
- Update `docs/mcp.md` (tool tables and design notes) whenever tools are added, removed or changed.
- Add or update MCP tests for every new or changed tool, in headless mode and against the fake live server.
- If a feature cannot be exposed over MCP, say why in the PR description.

## Measure with release builds

A number that goes into a pull request comes from a `--release` build, taken before and after the change in the same way. Pass `--lto thin` to these builds, and put `BLOOD_LTO=thin` before `daw/parity.sh`. Use ThinLTO only for such numbers and for packages, which `scripts/package-blood.sh` builds with it. [docs/performance.md](docs/performance.md) says how.
