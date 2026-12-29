#!/usr/bin/env bash
# Compares the Blood port with the Rust code: writes golden data with the Rust example, then lets
# the Blood program reproduce it. Exits with an error when a ported part differs too much.
#
#   daw/parity.sh            every comparison
#   daw/parity.sh audio      one of them: audio, maths, media or project
#   daw/parity.sh speed ID…  nanoseconds per frame of processors, Rust next to Blood
#   daw/parity.sh media-speed  milliseconds for decoding, stretching, pitch, edits and search
#
# GOLDENS  Folder for the golden data. Defaults to target/goldens, which git ignores.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
goldens=${GOLDENS:-$PWD/target/goldens}
rust=target/release/examples/goldens
blood=target/parity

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
if [[ ${1:-} == media-speed ]]; then
    folder=$goldens/media-speed
    # One after the other, so that they do not take each other's processor time.
    "$rust" --media-speed "$folder" > "$goldens/media-speed.rust"
    "$blood" media-speed "$folder" > "$goldens/media-speed.blood"
    paste -d ' ' "$goldens/media-speed.rust" "$goldens/media-speed.blood" |
        awk -F ', | ms ?' 'BEGIN { print "part, Rust ms, Blood ms, change" }
            { if ($1 != $3) { print "the reports differ at " $1; exit 1 }
              printf "%s, %s, %s, %+.0f %%\n", $1, $2, $4, ($4 / $2 - 1) * 100 }'
    exit
fi

# The peak cache and the library lists that the Rust code writes and the Blood code reads.
export MELORRHAGIA_CACHE_DIR=$goldens/cache MELORRHAGIA_CONFIG_DIR=$goldens/config
rm -rf "$MELORRHAGIA_CACHE_DIR" "$MELORRHAGIA_CONFIG_DIR"
"$rust" "$goldens"
if (($# == 0)); then
    set -- maths audio media
fi
failed=0
for part in "$@"; do
    "$blood" "$part" "$goldens" || failed=1
done
exit "$failed"
