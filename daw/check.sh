#!/usr/bin/env bash
# Checks, lints and tests every Blood package under daw/, on macOS, Linux and Windows. A new
# package needs no entry here. Needs `blood` and `git` on the PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

# The workspace names every package. Until the repository has one, make it for this run only.
made=()
clean() { if ((${#made[@]})); then rm -f "${made[@]}"; fi; }
trap clean EXIT
if [[ ! -e workspace.blood ]]; then
    made+=(workspace.blood)
    echo 'Workspace { members: ["daw/**"], toolchain: "0.0.26" }' > workspace.blood
    if [[ ! -e package.lock ]]; then
        made+=(package.lock)
        # The only package here with a dependency from outside the repository.
        cp daw/audio-io/examples/player/package.lock package.lock
    fi
fi

echo "== packages"
find daw -name package.blood | sort
failed=()
for step in check lint test; do
    echo "== blood $step"
    blood "$step" || failed+=("$step")
done
if ((${#failed[@]})); then
    echo "failed: ${failed[*]}" >&2
    exit 1
fi
