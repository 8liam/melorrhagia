#!/usr/bin/env bash
# Compares the Blood port with the Rust code: writes golden data with the Rust example, then lets
# the Blood program reproduce it. Exits with an error when a ported part differs too much.
#
#   daw/parity.sh            every comparison
#   daw/parity.sh audio      one of them: maths, kit, audio, engine, project, edits,
#                            media, compose or analysis
#   daw/parity.sh speed ID…  nanoseconds per frame of processors (openstudio.delay) or kit
#                            pieces (kit.voices), Rust next to Blood
#   daw/parity.sh media-speed  milliseconds for decoding, stretching, pitch, edits and search
#   daw/parity.sh analysis-speed  milliseconds for songs, notes, pictures and folders
#   daw/parity.sh engine-speed  whole songs in callbacks of 64 frames: milliseconds in all, then the
#                            median, 99th percentile and longest callback in microseconds
#
# GOLDENS  Folder for the golden data. Defaults to target/goldens, which git ignores.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
goldens=${GOLDENS:-$PWD/target/goldens}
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
if [[ ${1:-} == media-speed || ${1:-} == analysis-speed ]]; then
    folder=$goldens/$1
    # One after the other, so that they do not take each other's processor time.
    "$rust" "--$1" "$folder" > "$goldens/$1.rust"
    "$blood" "$1" "$folder" > "$goldens/$1.blood"
    paste -d ' ' "$goldens/$1.rust" "$goldens/$1.blood" |
        awk -F ', | ms ?' 'BEGIN { print "part, Rust ms, Blood ms, change" }
            { if ($1 != $3) { print "the reports differ at " $1; exit 1 }
              printf "%s, %s, %s, %+.0f %%\n", $1, $2, $4, ($4 / $2 - 1) * 100 }'
    exit
fi

if [[ ${1:-} == engine-speed ]]; then
    "$rust" "$goldens" engine
    echo "Rust: song, ms, p50 us, p99 us, max us"
    "$rust" --engine-speed
    echo "Blood:"
    "$blood" engine-speed "$goldens"
    exit
fi

# The peak cache and the library lists that the Rust code writes and the Blood code reads.
export MELORRHAGIA_CACHE_DIR=$goldens/cache MELORRHAGIA_CONFIG_DIR=$goldens/config
rm -rf "$MELORRHAGIA_CACHE_DIR" "$MELORRHAGIA_CONFIG_DIR"
if (($# == 0)); then
    set -- maths kit audio engine project edits media compose analysis
fi
"$rust" "$goldens" "$@"
failed=0
for part in "$@"; do
    "$blood" "$part" "$goldens" || failed=1
done
exit "$failed"
