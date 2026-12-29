#!/usr/bin/env bash
# Reruns the proof: builds, tests, then hosts real plugins offline.
#
#   ./run.sh            the proof, about 10 seconds
#   ./run.sh compare    times process calls and the sandbox against the Rust hosts, which it builds first.
#                       About a minute after that
#
# PLUGHOST_PLUGINS  Folder with .clap and .vst3 files to host, read only. Without one the proof runs on
#                   the CLAP plugin in fixtures/ and on Apple's Audio Units, and hosts no VST3.
# BLOOD             The compiler. Defaults to blood on PATH, then ~/.blood/bin/blood.
set -euo pipefail
cd "$(dirname "$0")"

blood=${BLOOD:-$(command -v blood || echo "$HOME/.blood/bin/blood")}
plugins=${PLUGHOST_PLUGINS:-/Volumes/predator/openstudio/tmp/plugin-hosts/test-plugins}
tone=build/ClapTone.clap
units=("aufx:dely:appl" "aufx:lpas:appl" "aumu:0x646c7320:appl")

found=()
for path in "$plugins"/*.clap "$plugins"/*.vst3; do
    [[ -d $path ]] && found+=("$path")
done

build() {
    mkdir -p "$tone/Contents/MacOS" build/views
    "$blood" build clap_tone --release --emit staticlib --rt-prefix clap_tone -o build/libclap_tone.a
    # A CLAP file exports data, which a Blood library cannot, so C has the entry struct.
    clang -O2 -bundle fixtures/clap-tone/entry.c build/libclap_tone.a -lobjc -framework AppKit \
        -Wl,-exported_symbol,_clap_entry -o "$tone/Contents/MacOS/ClapTone"
    "$blood" build plughost.main --release -o build/plughost
}

prove() {
    "$blood" check
    "$blood" lint
    "$blood" test
    for target in "$tone" ${found[@]+"${found[@]}"} "${units[@]}"; do build/plughost prove "$target"; done
    build/plughost scan "$tone" ${found[@]+"${found[@]}"}
    TONE_CRASH_ON_SCAN=1 build/plughost scan "$tone"
    build/plughost crash "$tone"
    for path in "$tone" ${found[@]+"${found[@]}"}; do
        case $(basename "$path") in
        ClapTone.clap | again.vst3 | note-expression-synth.vst3)
            build/plughost window "$path" "build/views/$(basename "$path").png"
            ;;
        esac
    done
}

case ${1:-} in
"")
    build
    prove
    ;;
compare)
    build
    root=$(cd ../.. && pwd)
    export CARGO_TARGET_DIR=$root/target
    "$root/scripts/cargo-slot.sh" build --offline --locked --release --manifest-path rust-bench/Cargo.toml
    python3 compare.py "$CARGO_TARGET_DIR/release/rust-bench" build/plughost \
        "$PWD/$tone" ${found[@]+"${found[@]}"} "${units[@]}"
    ;;
*)
    echo "usage: $0 [compare]" >&2
    exit 2
    ;;
esac
