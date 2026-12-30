#!/usr/bin/env bash
# Repeats what the Rust version of Melorrhagia did, against the files in daw/parity/frozen/data.
# Everything has to be bit equal. See docs/without-rust.md.
#
#   daw/parity.sh [PART]...         every part but mcp, or those named
#   daw/parity.sh mcp               the MCP server, which needs two more programs
#   daw/parity.sh record PART...    writes the new answers into those files, after a change of sound or
#                                   behaviour that was meant
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [[ ! ${1:-} =~ ^(frozen|record)$ ]]; then set -- frozen "$@"; fi

# Blood wants a lock file at the root, which the repository does not have. Make it for this run only.
if [[ ! -e package.lock ]]; then
    trap 'rm -f package.lock' EXIT
    made_lock=1
    cp daw/audio-io/examples/player/package.lock package.lock
fi

# Lays out the files that the requests to the app work on. Both programs start from the same ones.
lay_out_live() {
    rm -rf "$1/work" "$1/config" "$1/cache"
    mkdir -p "$1/work" "$1/config" "$1/cache"
    cp daw/parity/live/script.jsonl "$1/"
    cp "assets/packs/Loops/Break - 140 BPM.wav" "$1/work/loop.wav"
    cp "assets/packs/Instruments/Synth/Lead - Soft [A3].wav" "$1/work/vox.wav"
    # An FL Studio project with one channel.
    printf 'FLhd\x06\0\0\0\0\0\0\0\x60\0FLdt\x1d\0\0\0\xc7\x069.0.0\0\x9c\xe0\x22\x02\0\x40\0\0\x15\0\xc0\x08FL kick\0' \
        > "$1/work/beat.flp"
}

# The answers of the control server, against those of Rust. Sockets need real folders, so this part does not
# run in memory. `%%` stands for the checkout. Measured numbers may differ in their last digits, as in the comparison with Rust.
# shellcheck disable=SC2329 # xargs starts it.
live_part() {
    local live here answers=daw/parity/frozen/data/live.jsonl
    # The answer to a broken request counts the letters of the path in it, so the folder has a path of the same
    # length as the one that Rust worked in.
    live=$(cd "$1" && pwd -P)/live
    here=$(pwd -P)
    while ((${#live} < LIVE_PATH_LETTERS)); do live+=-; done
    mkdir -p "$live"
    lay_out_live "$live"
    export MELORRHAGIA_CACHE_DIR=$live/cache MELORRHAGIA_CONFIG_DIR=$live/config
    case $2 in
        check)
            sed "s|%%|$here|g" "$answers" > "$live/rust.jsonl"
            "$FROZEN_PROGRAM" live "$live"
            ;;
        record)
            "$FROZEN_PROGRAM" live "$live" print > "$1/live.new" || return 1
            sed "s|$here|%%|g" "$1/live.new" > "$answers"
            ;;
        *) echo "the first answers of live are the rust.jsonl of daw/parity.sh live"; return 1 ;;
    esac
}

# The answers of the MCP server. Its tools work on real files, so this part does not run in memory either.
# shellcheck disable=SC2329 # xargs starts it.
mcp_part() {
    local here folder said=$1/mcp.jsonl answers=daw/parity/frozen/data/mcp.jsonl server=target/mcp/melorrhagia-mcp
    folder=$(cd "$1" && pwd -P)/mcp
    here=$(pwd -P)
    while ((${#folder} < LIVE_PATH_LETTERS)); do folder+=-; done
    if [[ $2 == check ]]; then
        sed "s|%%|$here|g" "$answers" > "$said"
        target/frozen/mcp --frozen "$server" daw/parity/mcp/calls.txt "$folder" "$said"
        return
    fi
    # The first answers are those of the Rust server, which `daw/parity.sh mcp` builds.
    if [[ $2 == pack ]]; then server=$3/target/release/melorrhagia-mcp; fi
    target/frozen/mcp --record "$server" daw/parity/mcp/calls.txt "$folder" "$said" || return 1
    sed "s|$here|%%|g" "$said" > "$answers"
}

if [[ ${1:-} =~ ^(frozen|record)$ ]]; then
    order=$1
    shift
    if [[ $order == frozen ]]; then order=check; fi
    checkout=()
    if (($# == 0)); then
        if [[ $order != check ]]; then echo "name the parts to $order" >&2; exit 1; fi
        set -- engine compile session control preset-sound audio edits export presets media analysis kit project files \
            compose flp
        # The control server listens on a Unix socket.
        if [[ $(uname -s) != MINGW* && $(uname -s) != MSYS* ]]; then set -- live "$@"; fi
    fi
    work=$(mktemp -d "${TMPDIR:-/tmp}/parity-XXXXXX")
    trap 'rm -rf "$work"; if [[ -n ${made_lock:-} ]]; then rm -f package.lock; fi' EXIT
    # Inside the checkout, because the control server finds the packs from its program.
    export FROZEN_PROGRAM=target/frozen/parity
    mkdir -p target/frozen target/mcp
    if [[ $* != mcp ]]; then blood build parity.main --release -o "$FROZEN_PROGRAM"; fi
    if [[ " $* " == *" mcp "* ]]; then
        blood build parity.mcp.main --release -o target/frozen/mcp
        blood build studio_mcp.server.main --release -o target/mcp/melorrhagia-mcp
    fi
    echo "built in $SECONDS s"
    export -f lay_out_live live_part mcp_part
    export LIVE_PATH_LETTERS=97
    # The longest parts come first, so that they run next to the short ones.
    printf '%s\n' "$@" |
        xargs -P "${JOBS:-$(getconf _NPROCESSORS_ONLN)}" -n 1 bash -c '
            work=$1 order=$2 checkout=$3 part=$4
            start=$SECONDS
            if [[ $part == live ]]; then
                live_part "$work" "$order"
            elif [[ $part == mcp ]]; then
                mcp_part "$work" "$order" "$checkout"
            else
                "$FROZEN_PROGRAM" frozen "$order" "$part" ${checkout:+"$checkout"}
            fi > "$work/$part.log" 2>&1 || echo "$part" >> "$work/failed"
            echo "  $((SECONDS - start)) s" >> "$work/$part.log"
        ' parity "$work" "$order" "${checkout[0]:-}"
    for part in "$@"; do
        # All that a part printed when it failed, otherwise its result.
        if grep -qx "$part" "$work/failed" 2> /dev/null; then cat "$work/$part.log"; else tail -2 "$work/$part.log"; fi
    done
    if [[ -e $work/failed ]]; then echo "failed: $(paste -s -d ' ' "$work/failed")" >&2; exit 1; fi
    exit
fi
