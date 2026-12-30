#!/usr/bin/env bash
# Starts a package of scripts/package-blood.sh from a folder with spaces and letters of several alphabets,
# where nothing may be written, and lets it draw the demo song. Needs no screen and no sound card: a
# script opens no device. Linux needs a Vulkan driver, and Mesa's software one will do.
#
#   scripts/check-package.sh PACKAGE [FOLDER FOR THE PICTURE]
#
# Settings and caches go to a folder that is deleted afterwards.
set -euo pipefail
project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
package=$(cd -- "$(dirname -- "$1")" && pwd)/$(basename -- "$1")

fail() { printf 'check-package: %s\n' "$*" >&2; exit 1; }

work=$(mktemp -d "${TMPDIR:-/tmp}/melorrhagia-check.XXXXXXXX")
work=$(cd -- "$work" && pwd -P)
trap 'chmod -R u+w "$work"; rm -rf -- "$work"' EXIT
pictures=${2:-$work/pictures}
mkdir -p -- "$pictures" "$work/config" "$work/cache"
pictures=$(cd -- "$pictures" && pwd)
place="$work/Meine Programme/Größe Мелодия 音"
mkdir -p -- "$place"

(cd -- "$(dirname -- "$package")" && {
    if command -v sha256sum > /dev/null; then sha256sum --check --strict -- "$(basename -- "$package").sha256"
    else shasum -a 256 -c "$(basename -- "$package").sha256"; fi
})

exe=
case "$(uname -s)" in
    Darwin)
        ditto -x -k "$package" "$place"
        root=$place/Melorrhagia.app
        programs=$root/Contents/MacOS code=$root/Contents/Frameworks/libmelorrhagia.dylib
        helper=$programs/melorrhagia-plugin-host sounds=$root/Contents/Resources
        ;;
    Linux)
        tar -xzf "$package" -C "$place"
        root=$place/$(basename -- "$package" .tar.gz)
        programs=$root/bin code=$root/lib/melorrhagia/libmelorrhagia.so
        helper=$root/lib/melorrhagia/melorrhagia-plugin-host sounds=$root/share/melorrhagia
        ;;
    *)
        exe=.exe
        # tar.exe cannot be told to go to a folder whose name the old code page has no letters for.
        (cd -- "$place" && "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -xf "$(cygpath -w "$package")")
        root=$place programs=$place code=$place/melorrhagia.dll
        helper=$place/melorrhagia-plugin-host.exe sounds=$place
        ;;
esac
app=$programs/melorrhagia$exe

for part in "$app" "$helper" "$code" "$sounds/licenses/NOTICE.md" "$sounds/licenses/Blood-THIRD-PARTY-NOTICES.md" \
    "$sounds/demo/night-drive.osp" "$sounds/packs/LICENSE.txt"; do
    [[ -s $part ]] || fail "the package has no $part"
done
for kind in packs presets demo; do
    diff -r "$project/assets/$kind" "$sounds/$kind" > /dev/null || fail "$kind differs from assets/$kind"
done

# A path of the machine that built it would let a package lean on files that others do not have.
for binary in "$app" "$helper" "$code"; do
    for path in "$project" "$HOME/.cargo"; do
        if grep -qaF -- "$path" "$binary"; then fail "$binary names the folder $path"; fi
    done
done
# What it loads has to belong to the system. libasound and the desktop libraries are in docs/releasing.md.
case "$(uname -s)" in
    Darwin)
        codesign --verify --strict --deep "$root"
        for binary in "$app" "$helper" "$code"; do
            foreign=$(otool -L "$binary" | sed 1d | grep -vE '^\s+(/usr/lib/|/System/Library/|@rpath/libmelorrhagia)' || true)
            [[ -z $foreign ]] || fail "$binary loads $foreign"
        done
        ;;
    Linux) if ldd "$code" "$helper" "$app" | tee "$work/libraries" | grep "not found"; then fail "a library is missing"; fi ;;
esac

chmod -R a-w "$place"
export MELORRHAGIA_CONFIG_DIR=$work/config MELORRHAGIA_CACHE_DIR=$work/cache
native() { if [[ -n $exe ]]; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
if [[ -n $exe ]]; then
    MELORRHAGIA_CONFIG_DIR=$(native "$work/config")
    MELORRHAGIA_CACHE_DIR=$(native "$work/cache")
fi
# macOS can put the source tree out of reach of the program.
run() { "$@"; }
if [[ $(uname -s) == Darwin ]]; then
    printf '(version 1)(allow default)(deny file-read* file-write* (subpath "%s"))' "$(cd -- "$project" && pwd -P)" \
        > "$work/no-tree.sb"
    run() { sandbox-exec -f "$work/no-tree.sb" "$@"; }
fi

cd -- "$work"
picture=$pictures/package.png
printf 'open %s\nplay\nshot %s\n' "demo.osp" "package.png" > "$work/steps.txt"
cp -- "$sounds/demo/night-drive.osp" "$work/demo.osp"
run "$app" --script steps.txt 2>&1 | tee "$work/said"
if grep -q "did nothing" "$work/said"; then fail "a step of the script did nothing"; fi
[[ $(wc -c < "$work/package.png") -gt 50000 ]] || fail "the picture is empty"
[[ $work/package.png -ef $picture ]] || cp -- "$work/package.png" "$picture"

run "$helper" --scan-plugin clap "$(native "$work/none.clap")" "$(native "$work/scan.json")"
[[ -s $work/scan.json ]] || fail "the plugin helper wrote no result"

if [[ -e $programs/melorrhagia-mcp$exe ]]; then
    # The call needs the second process that runs the tools.
    printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"check","version":"1"}}}' \
        '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"project_info","arguments":{}}}' |
        run "$programs/melorrhagia-mcp$exe" > "$work/mcp"
    head -c 400 "$work/mcp"
    grep -q '"serverInfo"' "$work/mcp" || fail "the MCP server did not answer"
    grep -q 'tempo_bpm' "$work/mcp" || fail "the MCP server did not run a tool"
fi
echo "check-package: $(basename -- "$package") starts"
