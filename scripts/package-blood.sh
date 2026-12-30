#!/usr/bin/env bash
# Builds Melorrhagia from its Blood sources and packs it for the system this runs on: a zip with
# Melorrhagia.app on macOS, a tar.gz on Linux, a zip on Windows (from Git's bash), each with its SHA-256.
#
#   scripts/package-blood.sh [FOLDER]     default: target/blood/packages
#
# MELORRHAGIA_LTO=off skips the link-time optimisation, which takes 40 minutes on Windows.
# Needs `blood` on the PATH, and what docs/releasing.md lists for Linux and Windows.
# scripts/check-package.sh starts what this made.
set -euo pipefail
project=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
output=${1:-$project/target/blood/packages}
mkdir -p -- "$output"
output=$(cd -- "$output" && pwd)
cd "$project"

fail() { printf 'package-blood: %s\n' "$*" >&2; exit 1; }

version=$(sed -n 's/^ *version: "\(.*\)"$/\1/p' daw/app/launcher/package.blood)
[[ -n $version ]] || fail "daw/app/launcher/package.blood has no version"
# What the plugin helper, the settings, plugins and MCP clients are told.
for place in daw/hosting/helper/package.blood daw/panels/dialogs/settings_view.blood daw/host-common/config.blood \
    daw/mcp/config.blood; do
    grep -qE "[\" ]${version//./\\.}\"" "$place" || fail "$place does not say version $version"
done
cmp -s assets/icons/melorrhagia.ico daw/app/launcher/melorrhagia.ico ||
    fail "daw/app/launcher/melorrhagia.ico is not the icon of assets/icons"

exe=
case "$(uname -s)/$(uname -m)" in
    Darwin/arm64) platform=macos-arm64; library=libmelorrhagia.dylib ;;
    Linux/x86_64) platform=linux-x64; library=libmelorrhagia.so ;;
    MINGW*/x86_64 | MSYS*/x86_64) platform=windows-x64; library=melorrhagia.dll; exe=.exe ;;
    *) fail "no package for $(uname -s) $(uname -m)" ;;
esac
name=melorrhagia-$version-$platform
helper=melorrhagia-plugin-host

# The licences lie beside the compiler, or beside its `bin` on Windows. `blood` can also be the small
# program that picks a version.
compiler=$(cd -- "$(dirname -- "$(command -v blood)")" && pwd)
pinned=$HOME/.blood/toolchains/v$(sed -n 's/^ *toolchain: "\(.*\)"$/\1/p' workspace.blood)
toolchain=
for folder in "$compiler" "$(dirname -- "$compiler")" "$pinned"; do
    if [[ -z $toolchain && -e $folder/THIRD-PARTY-NOTICES.md ]]; then toolchain=$folder; fi
done
[[ -n $toolchain ]] || fail "the licences of Blood are not beside the compiler in $compiler"

stage=$(mktemp -d "${TMPDIR:-/tmp}/melorrhagia-blood.XXXXXXXX")
# A build may still run when the other one fails.
trap 'wait; chmod -R u+w "$stage"; rm -rf -- "$stage"' EXIT
built=$stage/built
mkdir -p -- "$built"

if [[ $platform == linux-x64 ]]; then
    # The window is drawn by wgpu-native. Only its static library is on the search path, so the package
    # needs no other file for it.
    wgpu=$("$project/scripts/install-wgpu-native.sh" "$project/target/wgpu-native")
    # Clang from its own folder, so that it links with the lld of its version.
    clang=${BLOOD_CC:-$(command -v clang-23 || command -v clang)}
    clang=$(readlink -f "$clang")
    mkdir -p -- "$stage/cc"
    printf '#!/bin/sh\nexec "%s" -DUI_LINUX_HAS_WGPU=1 -I"%s/include" -L"%s/lib" "$@"\n' "$clang" "$wgpu" "$wgpu" \
        > "$stage/cc/clang"
    chmod 755 "$stage/cc/clang"
    export BLOOD_CC=$stage/cc/clang
fi

# In a program as large as the app, Blood stops inlining small functions between packages. Link-time
# optimisation does it later. Without it, a few plugins take up to twice as long: see docs/performance.md.
build() { blood build "$1" --release --lto "${MELORRHAGIA_LTO:-thin}" "${@:3}" -o "$built/$2"; }
# The smallest goes first and alone: it makes the build cache, which two builds cannot do at once. The other
# programs are built while the app is.
build app.launcher.main "melorrhagia$exe"
programs() {
    build hosting.helper.main "$helper$exe"
    # The MCP server joins the package as soon as its program is there.
    if [[ -e daw/mcp/server/main.blood ]]; then build studio_mcp.server.main "melorrhagia-mcp$exe"; fi
}
programs &
small=$!
build app "$library" --emit cdylib
wait "$small"
programs=("melorrhagia$exe")
if [[ -e $built/melorrhagia-mcp$exe ]]; then
    programs+=("melorrhagia-mcp$exe")
else
    echo "package-blood: daw/mcp has no program yet, so this package has no MCP server" >&2
fi

# The sounds and songs, and what they and the code are licensed under.
contents() {
    mkdir -p -- "$1/licenses"
    cp -R -- assets/packs assets/presets assets/demo "$1/"
    cp -- LICENSE packaging/blood/licenses/NOTICE.md packaging/blood/licenses/Apache-2.0.txt "$1/licenses/"
    cp -- daw/codec-vorbis/LICENSE-libvorbis "$1/licenses/libvorbis.txt"
    cp -- "$toolchain/LICENSE" "$1/licenses/Blood-LICENSE.txt"
    cp -- "$toolchain/THIRD-PARTY-NOTICES.md" "$1/licenses/Blood-THIRD-PARTY-NOTICES.md"
    cp -- "$toolchain/UNICODE-LICENSE.txt" "$1/licenses/Blood-UNICODE-LICENSE.txt"
}

case "$platform" in
    macos-arm64)
        bundle=$stage/Melorrhagia.app/Contents
        mkdir -p -- "$bundle/MacOS" "$bundle/Frameworks" "$bundle/Resources"
        for program in "${programs[@]}" "$helper"; do install -m 755 -- "$built/$program" "$bundle/MacOS/$program"; done
        install -m 755 -- "$built/$library" "$bundle/Frameworks/$library"
        contents "$bundle/Resources"
        install -m 644 -- assets/icons/melorrhagia.icns "$bundle/Resources/melorrhagia.icns"
        plist=$bundle/Info.plist
        cp -- packaging/blood/Info.plist "$plist"
        plutil -insert CFBundleShortVersionString -string "${version%%-*}" "$plist"
        plutil -insert CFBundleVersion -string "${version%%-*}" "$plist"
        # The oldest macOS the compiler built for.
        least=$(otool -l "$bundle/Frameworks/$library" | awk '$1 == "minos" { print $2; exit }')
        plutil -insert LSMinimumSystemVersion -string "$least" "$plist"
        plutil -lint "$plist"
        # Ad hoc, from the inside out. No certificate is asked for.
        for part in "Frameworks/$library" "MacOS/$helper" "${programs[@]:1}"; do
            [[ $part == */* ]] || part=MacOS/$part
            codesign --force --sign - "$bundle/$part"
        done
        codesign --force --sign - "$stage/Melorrhagia.app"
        codesign --verify --strict --deep "$stage/Melorrhagia.app"
        archive=$name.zip
        ditto -c -k --sequesterRsrc --keepParent "$stage/Melorrhagia.app" "$output/$archive"
        ;;
    linux-x64)
        root=$stage/$name
        icons=$root/share/icons/hicolor
        mkdir -p -- "$root/bin" "$root/lib/melorrhagia" "$root/share/applications" "$root/share/mime/packages" \
            "$root/share/melorrhagia"
        for program in "${programs[@]}"; do install -m 755 -- "$built/$program" "$root/bin/$program"; done
        install -m 755 -- "$built/$library" "$built/$helper" "$root/lib/melorrhagia/"
        contents "$root/share/melorrhagia"
        cp -- packaging/blood/licenses/wgpu-native.txt "$root/share/melorrhagia/licenses/"
        install -m 644 -- packaging/blood/melorrhagia.desktop "$root/share/applications/"
        install -m 644 -- packaging/blood/melorrhagia.xml "$root/share/mime/packages/"
        for size in 256 512; do
            mkdir -p -- "$icons/${size}x$size/apps" "$icons/${size}x$size/mimetypes"
            install -m 644 -- "assets/icons/melorrhagia-$size.png" "$icons/${size}x$size/apps/melorrhagia.png"
            install -m 644 -- "assets/icons/melorrhagia-$size.png" \
                "$icons/${size}x$size/mimetypes/application-x-melorrhagia-project.png"
        done
        archive=$name.tar.gz
        tar -czf "$output/$archive" --owner=0 --group=0 -C "$stage" "$name"
        ;;
    windows-x64)
        root=$stage/$name
        mkdir -p -- "$root"
        for program in "${programs[@]}"; do cp -- "$built/$program" "$root/"; done
        cp -- "$built/$library" "$built/$helper.exe" "$root/"
        contents "$root"
        archive=$name.zip
        rm -f -- "$output/$archive"
        # Git's tar writes no zip files. Windows' own does.
        (cd -- "$root" && "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -a -cf "$(cygpath -w "$output/$archive")" -- *)
        ;;
esac

cd -- "$output"
if command -v sha256sum > /dev/null; then sha256sum -- "$archive"; else shasum -a 256 -- "$archive"; fi |
    sed 's/ \*/  /' > "$archive.sha256"
printf '%s\n' "$output/$archive"
