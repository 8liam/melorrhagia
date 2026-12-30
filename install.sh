#!/bin/sh
# Install Melorrhagia on macOS (Apple Silicon) or Linux (x86_64).
#
#   curl -fsSL https://raw.githubusercontent.com/8liam/melorrhagia/main/install.sh | sh
#
# Environment:
#   MELORRHAGIA_VERSION      Release to install, e.g. 0.1.0-alpha.8. Defaults to the newest.
#   MELORRHAGIA_INSTALL_DIR  macOS: folder for Melorrhagia.app (default ~/Applications).
#                           Linux: prefix for bin/ and share/ (default ~/.local).
set -eu

REPO="8liam/melorrhagia"
API="https://api.github.com/repos/$REPO/releases?per_page=30"

say() { printf '%s\n' "$*"; }
fail() { printf 'Melorrhagia install: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || fail "needs '$1' on PATH"; }

need curl
need uname
need mktemp

os=$(uname -s)
arch=$(uname -m)
case "$os/$arch" in
    Darwin/arm64) platform=macos-arm64; ext=zip ;;
    Darwin/x86_64)
        # Rosetta shells report x86_64 on Apple Silicon.
        if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || echo 0)" = 1 ]; then
            platform=macos-arm64; ext=zip
        else
            fail "Intel Macs have no build yet. Build from source: https://github.com/$REPO/blob/main/docs/development.md"
        fi
        ;;
    Linux/x86_64 | Linux/amd64) platform=linux-x64; ext=tar.gz ;;
    *) fail "no build for $os $arch. Builds exist for macOS Apple Silicon, Linux x86_64 and Windows x64." ;;
esac

if [ -n "${MELORRHAGIA_VERSION:-}" ]; then
    version=${MELORRHAGIA_VERSION#v}
    url="https://github.com/$REPO/releases/download/v$version/melorrhagia-$version-$platform.$ext"
else
    # Releases are listed newest first. Take the newest one that has this platform,
    # prereleases included.
    url=$(curl -fsSL -H "Accept: application/vnd.github+json" "$API" |
        grep -o "\"browser_download_url\": *\"[^\"]*/melorrhagia-[^\"]*-$platform\\.$ext\"" |
        head -n 1 |
        sed 's/.*"\(https:[^"]*\)"$/\1/') || true
    [ -n "$url" ] || fail "could not find a $platform release at https://github.com/$REPO/releases"
fi
archive=${url##*/}
version=${archive#melorrhagia-}
version=${version%-"$platform"."$ext"}

tmp=$(mktemp -d "${TMPDIR:-/tmp}/melorrhagia-install.XXXXXXXX")
trap 'rm -rf -- "$tmp"' EXIT INT TERM

say "Downloading Melorrhagia $version for $platform"
curl -fL --progress-bar -o "$tmp/$archive" "$url" || fail "download failed: $url"
curl -fsSL -o "$tmp/$archive.sha256" "$url.sha256" || fail "checksum download failed: $url.sha256"

expected=$(cut -d ' ' -f 1 <"$tmp/$archive.sha256")
if command -v sha256sum >/dev/null 2>&1; then
    actual=$(sha256sum "$tmp/$archive" | cut -d ' ' -f 1)
else
    actual=$(shasum -a 256 "$tmp/$archive" | cut -d ' ' -f 1)
fi
[ "$expected" = "$actual" ] || fail "checksum mismatch for $archive"
say "Checksum verified"

case "$platform" in
    macos-arm64)
        dest=${MELORRHAGIA_INSTALL_DIR:-"$HOME/Applications"}
        mkdir -p -- "$dest"
        ditto -x -k "$tmp/$archive" "$tmp/unpacked"
        [ -d "$tmp/unpacked/Melorrhagia.app" ] || fail "archive has no Melorrhagia.app"
        rm -rf -- "$dest/Melorrhagia.app"
        mv -- "$tmp/unpacked/Melorrhagia.app" "$dest/Melorrhagia.app"
        say "Installed $dest/Melorrhagia.app"
        say "Open it from Launchpad, Spotlight or: open \"$dest/Melorrhagia.app\""
        ;;
    linux-x64)
        need tar
        prefix=${MELORRHAGIA_INSTALL_DIR:-"$HOME/.local"}
        tar -xzf "$tmp/$archive" -C "$tmp"
        root="$tmp/melorrhagia-$version-$platform"
        [ -x "$root/bin/melorrhagia" ] || fail "archive has no bin/melorrhagia"
        mkdir -p -- "$prefix/bin" "$prefix/share"
        rm -rf -- "$prefix/share/melorrhagia"
        cp -R -- "$root/share/." "$prefix/share/"
        # Replace the files instead of writing into them: a running Melorrhagia still uses the old ones.
        for program in "$root"/bin/*; do
            rm -f -- "$prefix/bin/${program##*/}"
            cp -- "$program" "$prefix/bin/"
            chmod 755 "$prefix/bin/${program##*/}"
        done
        rm -rf -- "$prefix/lib/melorrhagia"
        if [ -d "$root/lib/melorrhagia" ]; then
            mkdir -p -- "$prefix/lib"
            cp -R -- "$root/lib/melorrhagia" "$prefix/lib/melorrhagia"
        fi
        # Launchers do not always see ~/.local/bin on PATH, so point at the binary.
        desktop="$prefix/share/applications/melorrhagia.desktop"
        if [ -f "$desktop" ]; then
            sed "s|^Exec=melorrhagia|Exec=$prefix/bin/melorrhagia|" "$desktop" >"$tmp/melorrhagia.desktop"
            mv -- "$tmp/melorrhagia.desktop" "$desktop"
        fi
        if command -v update-desktop-database >/dev/null 2>&1; then
            update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true
        fi
        if [ -d "$root/share/mime" ] && command -v update-mime-database >/dev/null 2>&1; then
            update-mime-database "$prefix/share/mime" >/dev/null 2>&1 || true
        fi
        say "Installed $prefix/bin/melorrhagia"
        case ":$PATH:" in
            *":$prefix/bin:"*) say "Run it with: melorrhagia" ;;
            *) say "Add $prefix/bin to your PATH, or run: $prefix/bin/melorrhagia" ;;
        esac
        ;;
esac
