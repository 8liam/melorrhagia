#!/usr/bin/env bash
# Checks, lints and tests every Blood package under daw/, on macOS, Linux and Windows. A new
# package needs no entry here. Needs `blood` and `git` on the PATH.
#
#   daw/check.sh          everything
#   daw/check.sh ui       the tests of the interface folders alone
#   daw/check.sh rest     everything else, so CI can run the two on two machines
set -euo pipefail
cd "$(dirname "$0")/.."

# With the check, the linter and the proof in `rest`, both take about as long on macOS and Windows. Every other folder belongs to `rest`, new ones too.
ui_folders=" app blood-kit editors panels ui-fork "
part=${1:-all}
case $part in all | ui | rest) ;; *) echo "unknown part $part" >&2; exit 2 ;; esac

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

failed=()
if [[ $part != ui ]]; then
    echo "== packages"
    find daw -name package.blood | sort
    # These split at `/` alone, also on Windows, where the system writes a backslash.
    if grep -rnE 'std\.path\.(parent|file_name|extension|with_extension)(_view)?\(' daw --include='*.blood' |
        grep -vE '^daw/ui-fork/|_tests\.blood:'; then
        echo 'use the ones that end in _in, with std.path.host_flavor()' >&2
        failed+=("paths")
    fi
    for step in check lint; do
        echo "== blood $step"
        blood "$step" || failed+=("$step")
    done
fi
# Blood prints nothing before all tests of a call have ended. One call for each folder shows where a run stands,
# and a run that is stopped names the folder it was in.
for path in daw/*/; do
    folder=$(basename "$path")
    interface=false
    if [[ $ui_folders == *" $folder "* ]]; then interface=true; fi
    if [[ $part == ui && $interface == false || $part == rest && $interface == true ]]; then continue; fi
    # Blood fails when it is asked for a folder without tests.
    if ! grep -rqE '^test ' "$path" --include='*.blood'; then continue; fi
    echo "== blood test daw/$folder ($((SECONDS / 60)) min so far)"
    # The output of the tests says which device was missing where a test ended early.
    blood test "daw/$folder" --show-output || failed+=("test daw/$folder")
done
if [[ $part != ui ]]; then
    # The MCP server as a program, which no test of a package can start.
    echo "== daw/mcp/prove.sh"
    daw/mcp/prove.sh || failed+=("proof")
fi
if ((${#failed[@]})); then
    echo "failed:" >&2
    printf '  %s\n' "${failed[@]}" >&2
    exit 1
fi
