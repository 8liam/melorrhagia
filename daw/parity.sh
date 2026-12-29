#!/usr/bin/env bash
# Compares the Blood port with the Rust code: writes golden data with the Rust example, then lets
# the Blood program reproduce it. Exits with an error when a ported part differs too much.
#
#   daw/parity.sh            every comparison
#   daw/parity.sh audio      one of them: maths, kit, audio, project or edits
#   daw/parity.sh speed ID…  nanoseconds per frame of processors (openstudio.delay) or kit
#                            pieces (kit.voices), Rust next to Blood
#
# GOLDENS  Folder for the golden data. Defaults to target/goldens, which git ignores.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
goldens=${GOLDENS:-target/goldens}
rust=target/release/examples/goldens
blood=target/parity

# Blood wants a lock file at the root, which the repository does not have. Make it for this run only.
if [[ ! -e package.lock ]]; then
    trap 'rm -f package.lock' EXIT
    cp daw/audio-io/examples/player/package.lock package.lock
fi

scripts/cargo-slot.sh build --quiet --release -p studio-project --example goldens
blood build parity.main --release -o "$blood"

if [[ ${1:-} == speed ]]; then
    shift
    echo "Rust:"
    "$rust" --speed "$@"
    echo "Blood:"
    "$blood" speed "$goldens" "$@"
    exit
fi

if (($# == 0)); then
    set -- maths kit audio project edits
fi
"$rust" "$goldens" "$@"
failed=0
for part in "$@"; do
    "$blood" "$part" "$goldens" || failed=1
done
exit "$failed"
