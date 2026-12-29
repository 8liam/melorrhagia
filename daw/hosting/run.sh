#!/usr/bin/env bash
# Hosts real plugins offline with the Blood hosts. macOS only: elsewhere the tests of the packages do
# what can be done without a display and installed plugins.
#
#   daw/hosting/run.sh            plays, saves, scans and crashes plugins, and opens windows for a moment
#   daw/hosting/run.sh compare    compares results, catalog and speed with the Rust hosts, which it builds
#
# HOSTING_PLUGINS  Folder with .clap and .vst3 files to host, read only. Without one the proof runs on the
#                  CLAP plugin in fixtures/ and on Apple's Audio Units, and hosts no VST3.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"

root=$(cd ../.. && pwd)
tone=$PWD/build/ClapTone.clap
units=("aufx:dely:appl" "aufx:lpas:appl" "aumu:0x646c7320:appl")

found=()
if [[ -n ${HOSTING_PLUGINS:-} ]]; then
    for path in "$HOSTING_PLUGINS"/*.clap "$HOSTING_PLUGINS"/*.vst3; do
        [[ -e $path ]] && found+=("$path")
    done
fi
files=("$tone" ${found[@]+"${found[@]}"})

build() {
    mkdir -p "$tone/Contents/MacOS"
    blood build clap_tone --release --emit staticlib --rt-prefix clap_tone -o build/libclap_tone.a
    # A CLAP file exports data, which a Blood library cannot, so C has the entry struct.
    clang -O2 -bundle fixtures/clap-tone/entry.c build/libclap_tone.a -lobjc -framework AppKit \
        -Wl,-exported_symbol,_clap_entry -o "$tone/Contents/MacOS/ClapTone"
    blood build hosting.proof.main --release -o build/proof
}

case ${1:-} in
"")
    build
    build/proof prove "${files[@]}" "${units[@]}"
    build/proof scan "${files[@]}"
    TONE_CRASH_ON_SCAN=1 build/proof scan "$tone"
    build/proof crash "$tone"
    build/proof window "${files[@]}" "${units[@]}"
    ;;
compare)
    build
    export CARGO_TARGET_DIR=$root/target
    "$root/scripts/cargo-slot.sh" build --offline --locked --release --manifest-path rust-bench/Cargo.toml
    python3 compare.py "$CARGO_TARGET_DIR/release/rust-bench" build/proof "${files[@]}" "${units[@]}"
    ;;
*)
    echo "usage: $0 [compare]" >&2
    exit 2
    ;;
esac
