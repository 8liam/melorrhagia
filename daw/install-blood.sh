#!/usr/bin/env bash
# Puts the pinned Blood release in the folder $1, after checking its SHA-256, and prints the folder
# that holds the program. For CI. On your own machine, use Blood's installer.
set -euo pipefail
version=0.0.26
target=$1
# The Windows archive keeps its programs in `bin`.
where() { if [[ -e $target/bin/blood.exe ]]; then echo "$target/bin"; else echo "$target"; fi; }

case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) file=linux-x86_64.tar.gz sum=48d8559540831112ae35d5699db990eec5176566eee8e3ac29505fd34e62c1e6 ;;
    Linux-aarch64) file=linux-arm64.tar.gz sum=5dfb7513c951b806aa32caf6c2bfedefd07e509571634624f5f27062ad219870 ;;
    Darwin-arm64) file=macos-arm64.tar.gz sum=d057a989731a975d68da322a5cee546b72dff5a0553ae9a7df0bf3cdbe2bf028 ;;
    MINGW*-x86_64 | MSYS*-x86_64) file=windows-x86_64.zip sum=99ce754484151e748bb0a02d67c5e2889c25ba56f1b1a805a28bc4d96d3f3cbb ;;
    *) echo "no Blood $version for $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

if [[ -e $target/LICENSE ]]; then where; exit 0; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl --fail --silent --show-error --location --retry 3 --output "$work/$file" \
    "https://github.com/anomalyco/blood/releases/download/v$version/blood-$version-$file"
if command -v sha256sum > /dev/null; then
    actual=$(sha256sum "$work/$file" | cut -d' ' -f1)
else
    actual=$(shasum -a 256 "$work/$file" | cut -d' ' -f1)
fi
if [[ $actual != "$sum" ]]; then
    echo "$file has SHA-256 $actual, not $sum" >&2
    exit 1
fi
mkdir -p "$target"
if [[ $file == *.zip ]]; then
    # Git's bash has no unzip, and its tar cannot read zip files. Windows' own can.
    "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -xf "$(cygpath -w "$work/$file")" -C "$(cygpath -w "$target")"
else
    tar -xzf "$work/$file" -C "$target"
fi
where
