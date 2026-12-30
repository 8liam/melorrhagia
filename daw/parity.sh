#!/usr/bin/env bash
# Compares the Blood port with the Rust code: writes golden data with the Rust example, then lets
# the Blood program reproduce it. Exits with an error when a ported part differs too much.
#
#   daw/parity.sh            every comparison
#   daw/parity.sh audio      one of them: maths, kit, audio, engine, export, compile,
#                            project, edits, files, media, compose, analysis, flp, presets,
#                            preset-sound, control, session, live (the control server of the app)
#                            or mcp
#   daw/parity.sh mcp-live   the MCP servers in their running apps, which show no window
#   daw/parity.sh frozen [PART]...  the same parts against the files in daw/parity/frozen/data, without
#                            Rust. Everything has to be bit equal. See docs/without-rust.md
#   daw/parity.sh frozen mcp  the MCP server against the answers of the Rust one. Not in `frozen` alone,
#                            because it needs two more programs
#   daw/parity.sh record PART...  writes the answers of the Blood code into those files, after a
#                            change of sound or behaviour that was meant
#   daw/parity.sh pack CHECKOUT PART...  makes those files anew from golden data that Rust wrote in
#                            the target/goldens of a checkout
#   daw/parity.sh speed ID…  nanoseconds per frame of processors (openstudio.delay) or kit
#                            pieces (kit.voices), Rust next to Blood. openstudio.delay@high plays
#                            another golden case than the default settings
#   daw/parity.sh media-speed  milliseconds for decoding, stretching, pitch, edits and search
#   daw/parity.sh analysis-speed  milliseconds for songs, notes, pictures and folders
#   daw/parity.sh compile-speed  milliseconds for opening projects, compiling their songs, presets
#                            and MIDI files
#   daw/parity.sh flp-speed  milliseconds for the import of a large FL Studio project
#   daw/parity.sh session-speed  milliseconds for snapshots, the catalog, an analysis and a render
#   daw/parity.sh stems-speed  seconds for rendering many ranges and all stems of a demo, one by one
#                            and together, as the ignored timing tests of crates/control do
#   daw/parity.sh mcp-speed  milliseconds from the start of the MCP server to its list of tools, for a
#                            mix analysis and for the analysis of a reference song. SONG names the project
#   daw/parity.sh engine-speed  whole songs in callbacks of 64 frames: milliseconds in all, then the
#                            median, 99th percentile and longest callback in microseconds
#   daw/parity.sh instances  milliseconds for the first and the second instance of the processors with
#                            large tables or files, and the megabytes that ten take
#   daw/parity.sh device SONG SECONDS FRAMES  plays a demo (black-ice) through the default output
#                            for 60 seconds in buffers of 64 frames, with the output muted, and
#                            prints load, dropouts and the slowest callbacks
#
# The speed of a busy machine changes from second to second, so the programs run in turns of a
# fraction of a second and the fastest run of each counts.
#
# GOLDENS  Folder for the golden data. Defaults to target/goldens, which git ignores.
# BEFORE   Another build of the Blood program, such as a copy of target/parity from before a
#          change. It joins the speed comparison.
# ROUNDS   Turns each program takes in the speed comparison. Defaults to 12.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
goldens=${GOLDENS:-$PWD/target/goldens}
rust=target/release/examples/goldens
blood=target/parity
# The peak cache, the library lists and the presets that the Rust code writes and the Blood code reads.
# It also keeps both programs away from the settings of the user.
export MELORRHAGIA_CACHE_DIR=$goldens/cache MELORRHAGIA_CONFIG_DIR=$goldens/config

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

if [[ ${1:-} =~ ^(frozen|record|pack)$ ]]; then
    order=$1
    shift
    if [[ $order == frozen ]]; then order=check; fi
    checkout=()
    if [[ $order == pack ]]; then
        checkout=("${1:?the checkout with the golden data}")
        shift
    fi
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
    if [[ $order == pack ]] && command -v zstd > /dev/null; then
        # The program compresses too, but `zstd` saves another fifth.
        for part in "$@"; do
            if [[ $part == mcp ]]; then continue; fi
            archive=daw/parity/frozen/data/$part.tar.zst
            zstd -q -dc "$archive" | zstd -q -19 --long=23 -f -o "$work/$part.zst"
            cp "$work/$part.zst" "$archive"
        done
    fi
    if [[ -e $work/failed ]]; then echo "failed: $(paste -s -d ' ' "$work/failed")" >&2; exit 1; fi
    exit
fi

# The servers compare each other and need no golden data.
if [[ $* =~ ^mcp(-speed)?$ ]]; then
    scripts/cargo-slot.sh build --quiet --release -p studio-mcp
    mkdir -p target/mcp "$goldens/mcp"
    blood build studio_mcp.server.main --release --lto thin -o target/mcp/melorrhagia-mcp
    blood build parity.mcp.main --release -o "$blood-mcp"
    servers=(target/release/melorrhagia-mcp target/mcp/melorrhagia-mcp)
    # Real paths, because the servers resolve links in the paths they answer with.
    folder=$(cd "$goldens/mcp" && pwd -P)
    if [[ $1 == mcp-speed ]]; then
        export SONG=${SONG:-$PWD/assets/demo/night-drive.osp}
        "$blood-mcp" --speed "${servers[@]}" "$folder/speed"
    else
        "$blood-mcp" "${servers[@]}" daw/parity/mcp/calls.txt "$folder/calls"
    fi
    exit
fi

# The Rust server in the Rust app next to the Blood server in the Blood app, both without a window.
if [[ $* == mcp-live ]]; then
    scripts/cargo-slot.sh build --quiet --release -p studio-mcp
    # The app of Rust is the test that answers the requests of `live`. It serves whoever comes meanwhile.
    rust_app=$(scripts/cargo-slot.sh test --no-run -p melorrhagia --bin melorrhagia 2>&1 |
        sed -n 's/.*Executable.*(\(.*\)).*/\1/p' | tail -1)
    [[ -x $rust_app ]] || { echo "no test program of the Rust app" >&2; exit 1; }
    mkdir -p target/mcp
    blood build studio_mcp.server.main --release --lto thin -o target/mcp/melorrhagia-mcp &
    server=$!
    blood build parity.main --release -o "$blood-live"
    wait "$server"
    blood build parity.mcp.main --release -o "$blood-mcp"

    # The path of a socket has room for about a hundred bytes.
    folder=$(mktemp -d /tmp/mcp.XXXXXX)
    apps=()
    # shellcheck disable=SC2329 # The trap calls it.
    leave() {
        exec 9>&- || true
        for app in ${apps[@]+"${apps[@]}"}; do kill "$app" 2> /dev/null || true; done
        wait 2> /dev/null
        rm -rf "$folder"
        if [[ -n ${made_lock:-} ]]; then rm -f package.lock; fi
    }
    trap leave EXIT
    "$blood-mcp" --lay-out "$folder"

    # Questions about the status keep the test at work until it is stopped.
    mkdir "$folder/play" "$folder/one/tmp"
    yes '{"id":1,"payload":"status"}' | head -n 1000000 > "$folder/play/script.jsonl" || true
    TMPDIR=$folder/one/tmp MELORRHAGIA_LIVE_PARITY=$folder/play MELORRHAGIA_CONFIG_DIR=$folder/one/config \
        MELORRHAGIA_CACHE_DIR=$folder/one/cache "$rust_app" --quiet control_server::parity &
    apps+=("$!")
    # The test picks folders of its own for the settings and the socket.
    for ((tries = 0; tries < 600; tries++)); do
        socket=$(find "$folder/one/tmp" -name control.sock)
        if [[ -n $socket ]]; then break; fi
        sleep 0.1
    done
    [[ -n $socket ]] || { echo "the Rust app did not start" >&2; exit 1; }
    # Both sides use that name, so that the answers name the same paths.
    settings=$(cd "$folder/one" && echo tmp/melorrhagia-test-config-*)
    [[ -d $folder/one/$settings ]] || { echo "no settings folder of the Rust app" >&2; exit 1; }
    ln -s "$socket" "$folder/one/$settings/control.sock"
    mkdir -p "$folder/two/$settings"
    for side in one two; do
        mv "$folder/$side/config/library.json" "$folder/$side/$settings/"
        rmdir "$folder/$side/config"
        ln -s "$settings" "$folder/$side/config"
    done
    # Its input stays open for as long as the descriptor 9.
    mkfifo "$folder/end"
    MELORRHAGIA_CONFIG_DIR=$folder/two/$settings MELORRHAGIA_CACHE_DIR=$folder/two/cache \
        "$blood-live" live host < "$folder/end" > "$folder/said" &
    apps+=("$!")
    exec 9> "$folder/end"
    for ((tries = 0; tries < 600; tries++)); do
        if [[ -s $folder/said ]]; then break; fi
        sleep 0.1
    done
    "$blood-mcp" --live target/release/melorrhagia-mcp target/mcp/melorrhagia-mcp daw/parity/mcp/live.txt "$folder"
    exit
fi

# The answers of the app come from a test of the app itself, not from the example.
if [[ $* != live ]]; then
    scripts/cargo-slot.sh build --quiet --release -p studio-project --example goldens
fi
# Blood stops inlining small functions between packages once a program is large. Link-time
# optimisation does it later, see "Fast loops" in docs/porting.md. Linux needs ld.lld for it.
blood build parity.main --release --lto thin -o "$blood"

if [[ ${1:-} == speed ]]; then
    shift
    if [[ ! -d $goldens/audio ]]; then "$rust" "$goldens"; fi
    for ((round = 0; round < ${ROUNDS:-12}; round++)); do
        "$rust" --speed "$@" | sed 's/^/rust /'
        if [[ -n ${BEFORE:-} ]]; then "$BEFORE" speed "$goldens" "$@" | sed 's/^/before /'; fi
        "$blood" speed "$goldens" "$@" | sed 's/^/blood /'
    done | awk '
        !($2 in seen) { seen[$2]; ids[++count] = $2 }
        !(($1, $2) in best) || $3 < best[$1, $2] { best[$1, $2] = $3 }
        $1 == "before" { compared = 1 }
        END {
            printf "%-32s %7s", "ns per frame", "Rust"
            if (compared) printf " %7s", "before"
            printf " %7s %11s\n", "Blood", "Blood/Rust"
            for (i = 1; i <= count; i++) {
                id = ids[i]
                printf "%-32s %7.2f", id, best["rust", id]
                if (compared) printf " %7.2f", best["before", id]
                printf " %7.2f %11.2f\n", best["blood", id], best["blood", id] / best["rust", id]
            }
        }'
    exit
fi
if [[ ${1:-} =~ ^(media|analysis|compile|flp|session)-speed$ ]]; then
    folder=$goldens/$1
    mkdir -p "$goldens"
    # One after the other, so that they do not take each other's processor time.
    "$rust" "--$1" "$folder" > "$goldens/$1.rust"
    "$blood" "$1" "$folder" > "$goldens/$1.blood"
    paste -d ' ' "$goldens/$1.rust" "$goldens/$1.blood" |
        awk -F ', | ms ?' 'BEGIN { print "part, Rust ms, Blood ms, change" }
            { if ($1 != $3) { print "the reports differ at " $1; exit 1 }
              printf "%s, %s, %s, %+.0f %%\n", $1, $2, $4, ($4 / $2 - 1) * 100 }'
    exit
fi

if [[ ${1:-} == stems-speed ]]; then
    echo "Rust:"
    scripts/cargo-slot.sh test --quiet --release -p studio-control --test stems -- \
        --ignored --nocapture --test-threads 1 | grep 'one by one'
    echo "Blood:"
    "$blood" stems-speed "$goldens/stems-speed"
    exit
fi

if [[ ${1:-} == instances ]]; then
    folder=$goldens/instances
    "$rust" "$goldens" instances
    echo "case, Rust first ms, second ms, ten MB, Blood first ms, second ms, ten MB"
    while read -r name; do
        # Each in a process of its own, because the memory of a process seldom shrinks.
        echo "$("$rust" --instances "$folder" "$name") $("$blood" instances "$folder" "$name" | cut -d ' ' -f 2-)"
    done < "$folder/names.txt"
    exit
fi

if [[ ${1:-} == device ]]; then
    if [[ ! -d $goldens/engine ]]; then "$rust" "$goldens" engine; fi
    blood build parity.device.main --release --lto thin -o "$blood-device"
    "$blood-device" "$goldens" "${2:-black-ice}" "${3:-60}" "${4:-64}"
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

rm -rf "$MELORRHAGIA_CACHE_DIR" "$MELORRHAGIA_CONFIG_DIR"
if (($# == 0)); then
    set -- maths kit audio engine export compile project edits files media compose analysis flp \
        presets preset-sound control session live mcp
fi
# The example knows nothing of `live` and `mcp`.
examples=()
for part in "$@"; do if [[ $part != live && $part != mcp ]]; then examples+=("$part"); fi; done
if ((${#examples[@]})); then "$rust" "$goldens" "${examples[@]}"; fi

failed=0
for part in "$@"; do
    if [[ $part == mcp ]]; then
        daw/parity.sh mcp || failed=1
    elif [[ $part == session ]]; then
        # Settings of its own, because the Rust code left some behind.
        MELORRHAGIA_CONFIG_DIR=$goldens/session/settings "$blood" session "$goldens" || failed=1
    elif [[ $part == live ]]; then
        live=$goldens/live
        lay_out_live "$live"
        MELORRHAGIA_CACHE_DIR=$live/cache MELORRHAGIA_LIVE_PARITY=$live \
            scripts/cargo-slot.sh test --quiet -p melorrhagia control_server::parity
        lay_out_live "$live"
        MELORRHAGIA_CACHE_DIR=$live/cache MELORRHAGIA_CONFIG_DIR=$live/config "$blood" live "$live" || failed=1
    else
        "$blood" "$part" "$goldens" || failed=1
    fi
    # The packages that the Blood code wrote have to open in the Rust code too.
    if [[ $part == files ]]; then "$rust" --read-packages "$goldens" || failed=1; fi
done
exit "$failed"
