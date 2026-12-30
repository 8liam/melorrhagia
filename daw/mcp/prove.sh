#!/usr/bin/env bash
# Proves the MCP server as a program: it outlives a tool that traps, no process of it stays behind, and it
# makes a song in the real app, which runs without a window and without a sound device.
#
#   daw/mcp/prove.sh          both
#   daw/mcp/prove.sh crash    or `app`, one of them
#
# The programs go to target/mcp, and what they write to a temporary folder. The settings and projects of the user are not touched.
set -euo pipefail
cd "$(dirname "$0")/../.."

parts=("$@")
if ((${#parts[@]} == 0)); then parts=(crash app); fi
folder=$PWD/target/mcp
mkdir -p "$folder"
end=
case "$(uname -s)" in MINGW* | MSYS*) end=.exe folder=$(cygpath -m "$folder") ;; esac

# The path of a socket has room for about a hundred bytes.
work=$(mktemp -d /tmp/mcp.XXXXXX)
trap 'rm -rf "$work"' EXIT
place=$work
if [[ -n $end ]]; then place=$(cygpath -m "$work"); fi

# Two builds that start together can both make the lock of the cache, and Blood 0.0.26 then refuses one of
# them ("refusing build cursor lock"). By the second try the lock is there. A real error fails twice.
build() { blood build "$1.main" -o "$2" || blood build "$1.main" -o "$2"; }

# Two at a time, because each takes several gigabytes.
programs=("studio_mcp.proof proof" "studio_mcp.trapping trapping")
# Windows has no control socket, so the proof with the app says so and needs no app.
if [[ " ${parts[*]} " == *" app "* && -z $end ]]; then programs+=("studio_mcp.server server" "parity app"); fi
for ((i = 0; i < ${#programs[@]}; i += 2)); do
    jobs=()
    for program in "${programs[@]:i:2}"; do
        read -r package name <<< "$program"
        build "$package" "$folder/$name$end" &
        jobs+=("$!")
    done
    for job in "${jobs[@]}"; do wait "$job"; done
done

for part in "${parts[@]}"; do
    case $part in
        crash) "$folder/proof$end" crash "$folder/trapping$end" "$place/crash" ;;
        app) "$folder/proof$end" app "$folder/server$end" "$folder/app$end" "$place/song" ;;
        *) echo "unknown part $part" >&2; exit 2 ;;
    esac
done
