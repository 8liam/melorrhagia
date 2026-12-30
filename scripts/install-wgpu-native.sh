#!/usr/bin/env bash
# Unpacks the library that draws the window on Linux into the folder given, unless it is there, and
# prints the folder. Only the headers and the static library: what links against it needs no extra file.
set -euo pipefail
version=29.0.1.1
sum=95a4d90c071005a98d03eab348beaa6b07e16eb00d1dcdb9f8348f75eb97ec5a
folder=${1:?folder required}/$version

if [[ ! -e $folder/lib/libwgpu_native.a ]]; then
    work=$(mktemp -d)
    trap 'rm -rf -- "$work"' EXIT
    curl --fail --silent --show-error --location --retry 3 --output "$work/wgpu.zip" \
        "https://github.com/gfx-rs/wgpu-native/releases/download/v$version/wgpu-linux-x86_64-release.zip"
    echo "$sum  $work/wgpu.zip" | sha256sum --check --quiet --strict >&2
    mkdir -p -- "$folder"
    unzip -q -o "$work/wgpu.zip" 'include/*' lib/libwgpu_native.a -d "$folder"
fi
cd -- "$folder"
pwd
