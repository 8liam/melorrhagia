#!/usr/bin/env bash
# Compares this package with symphonia and rusty_mp3, on files made on the spot.
#
#   daw/codec-mp3/compare.sh [FOLDER]
#
# FOLDER keeps the test files and defaults to a temporary one.
set -euo pipefail

package=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$package/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
files=${1:-$work/files}
mkdir -p "$files"
files=$(cd "$files" && pwd)

# The tool is a package of its own, so the codec itself needs no host access.
# They meet in a throwaway workspace.
mkdir "$work/space" "$work/space/mp3"
cp "$package"/*.blood "$work/space/mp3"
cp -R "$package/compare" "$work/space/compare"
echo 'Workspace { members: ["mp3", "compare"] }' >"$work/space/workspace.blood"

(cd "$root" && scripts/cargo-slot.sh build --release -p studio-media --example mp3_reference)
reference=$root/target/release/examples/mp3_reference
(cd "$work/space" && blood --db "$work/db" build mp3_compare.main -o "$work/compare")

"$reference" make "$files"
"$work/compare" "$files" | tee "$work/report"
"$reference" score "$files"
grep -q ', 0 outside the limit' "$work/report"
