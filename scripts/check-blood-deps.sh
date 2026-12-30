#!/usr/bin/env bash
# Says what the Blood sources take from outside this repository, and fails when that is more than the lists
# below allow. It does for Blood what `cargo deny` does for the Rust crates.
#
# Everything from outside has a licence text in packaging/blood/licenses. Add it there first, then here.
set -euo pipefail
cd "$(dirname "$0")/.."

# Packages of Blood itself, which are under the MIT licence.
allowed_source=https://github.com/anomalyco/blood.git
# Libraries that come with the system.
allowed_libraries=" AppKit AudioToolbox AudioUnit CoreAudio CoreAudioKit CoreFoundation CoreGraphics CoreMIDI
 CoreText CoreVideo Foundation IOSurface ImageIO Metal QuartzCore Security UniformTypeIdentifiers
 UserNotifications Carbon
 asound atomic dl pthread rt
 avrt comctl32 d3d12 dcomp dwmapi dwrite dxgi dxguid gdi32 imm32 kernel32 ole32 oleaut32 shell32 user32 uuid
 winmm
 dbus-1 fontconfig freetype harfbuzz wayland-client wgpu_native xcb xcb-randr xkbcommon "
allowed_libraries=${allowed_libraries//$'\n'/ }

failed=0
complain() { echo "check-blood-deps: $*" >&2; failed=1; }

toolchain=$(sed -n 's/^ *toolchain: "\(.*\)".*/\1/p' workspace.blood)
[[ -n $toolchain ]] || complain "workspace.blood names no toolchain"

while IFS= read -r lock; do
    while IFS= read -r url; do
        [[ $url == "$allowed_source" ]] || complain "$lock takes a package from $url"
    done < <(sed -n 's/^ *url: "\(.*\)".*/\1/p' "$lock")
    while IFS= read -r ref; do
        [[ $ref == "refs/tags/v$toolchain" ]] || complain "$lock has $ref, not the toolchain $toolchain"
    done < <(sed -n 's/^ *ref: "\(.*\)".*/\1/p' "$lock")
done < <(git ls-files -- '*package.lock')

libraries=0
while IFS= read -r package; do
    while IFS= read -r library; do
        libraries=$((libraries + 1))
        [[ $allowed_libraries == *" $library "* ]] || complain "$package links $library"
    done < <(tr "\n" " " < "$package" | grep -oE "(frameworks|libs): *\[[^]]*\]" |
        grep -oE "\"[^\"]+\"" | tr -d "\"" | sed "s|^optional=||")
done < <(git ls-files -- 'daw/*package.blood')
((libraries > 0)) || complain "found no libraries at all, so this check no longer reads the packages"

if ((failed)); then exit 1; fi
echo "Only packages of Blood $toolchain and $libraries links to system libraries."
