#!/usr/bin/env bash
# Checks, lints and tests every Blood package under daw/, on macOS, Linux and Windows. A new
# package needs no entry here. Needs `blood` and `git` on the PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

# Blood reads the workspace and its lock from the root. Make what the repository does not have yet,
# for this run only.
made=()
clean() { if ((${#made[@]})); then rm -f "${made[@]}"; fi; }
trap clean EXIT
if [[ ! -e workspace.blood ]]; then
    made+=(workspace.blood)
    echo 'Workspace { members: ["daw/**"], toolchain: "0.0.26" }' > workspace.blood
fi
if [[ ! -e package.lock ]]; then
    made+=(package.lock)
    # The only package here with a dependency from outside the repository.
    cp daw/audio-io/examples/player/package.lock package.lock
fi

echo "== packages"
find daw -name package.blood | sort
failed=()
# These split at `/` alone, also on Windows, where the system writes a backslash.
if grep -rnE 'std\.path\.(parent|file_name|extension|with_extension)(_view)?\(' daw --include='*.blood' |
    grep -vE '^daw/ui-fork/|_tests\.blood:'; then
    echo 'use the ones that end in _in, with std.path.host_flavor()' >&2
    failed+=("paths")
fi
# The output of the tests says which device was missing where a test ended early.
for step in check lint "test --show-output"; do
    echo "== blood $step"
    # shellcheck disable=SC2086 # The step holds a flag.
    blood $step || failed+=("$step")
done
# The MCP server as a program, which no test of a package can start.
echo "== daw/mcp/prove.sh"
daw/mcp/prove.sh || failed+=("proof")
if ((${#failed[@]})); then
    echo "failed: ${failed[*]}" >&2
    exit 1
fi
