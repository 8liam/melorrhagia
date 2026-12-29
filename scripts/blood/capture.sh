#!/usr/bin/env bash
# Draws every part of the app without a window, in every theme, and checks it.
#
#   scripts/blood/capture.sh [--out DIR] [--theme a,b] [--no-build] [name ...]
#   scripts/blood/capture.sh --list
#
# Names pick scenes and plugin editors that hold one of them, so
# "capture.sh menu prism" draws all menus and Prism. Without names it draws
# everything. The pictures are DIR/<theme>/<scene>.png and
# DIR/plugins/<theme>/<plugin>-<tab>.png, and the contact sheets are in
# DIR/sheets, or DIR/sheets/selection when names were given.
#
# Fails when a picture is missing or scripts/blood/check-hue.py finds a hue
# that is not blood.
#
# BLOOD_PYTHON  Python with Pillow. Defaults to python3.
# BLOOD_JOBS    Pictures are drawn by this many processes. Defaults to 4.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
python=${BLOOD_PYTHON:-python3}
jobs=${BLOOD_JOBS:-4}
shots=/Volumes/predator/melorrhagia-shots
target=${CARGO_TARGET_DIR:-$root/target}
# Where the last build left the two programs.
built=$target/blood-capture
themes=(clot gauze flesh vein)

out=
picked=
build=true
list=false
names=()

fail() {
    echo "capture: $1" >&2
    exit 2
}

usage() {
    sed -n '2,/^set /s/^# \{0,1\}//p' "$0"
}

# The name a theme has now, for its name now or before.
theme_name() {
    case $(tr '[:upper:]' '[:lower:]' <<<"$1") in
        clot | dark) echo clot ;;
        gauze | light) echo gauze ;;
        flesh | classic) echo flesh ;;
        vein | lagoon) echo vein ;;
        *) return 1 ;;
    esac
}

while (($# > 0)); do
    case $1 in
        --out | --theme)
            (($# > 1)) || fail "$1 needs a value"
            if [[ $1 == --out ]]; then out=$2; else picked=$2; fi
            shift
            ;;
        --out=*) out=${1#*=} ;;
        --theme=*) picked=${1#*=} ;;
        --no-build) build=false ;;
        --list) list=true ;;
        -h | --help)
            usage
            exit
            ;;
        -*) fail "unknown option $1" ;;
        *) names+=("$1") ;;
    esac
    shift
done

if [[ ! $jobs =~ ^[1-9][0-9]*$ ]]; then
    fail "BLOOD_JOBS must be a whole number above 0, not '$jobs'"
fi
if [[ -n $picked ]]; then
    themes=()
    IFS=, read -r -a words <<<"$picked"
    for word in "${words[@]}"; do
        theme=$(theme_name "$word") || fail "no theme is called '$word'"
        themes+=("$theme")
    done
fi
if [[ -z $out ]]; then
    if [[ -d $shots ]]; then out=$shots; else out=$target/blood-shots; fi
fi

command -v "$python" >/dev/null || fail "no $python; set BLOOD_PYTHON to a Python with Pillow"
if ! $list && ! "$python" -c 'import PIL' 2>/dev/null; then
    fail "$python has no Pillow; run '$python -m pip install pillow' or set BLOOD_PYTHON"
fi

# Builds with the given cargo arguments and prints the program it made.
program() {
    "$root/scripts/cargo-slot.sh" "$@" --message-format=json-render-diagnostics |
        "$python" -c '
import json, sys
made = [json.loads(line) for line in sys.stdin if line.startswith("{")]
names = ("melorrhagia", "plugin_gallery")
print([m["executable"] for m in made
       if m.get("executable") and m["target"]["name"] in names
       and m["target"]["kind"] != ["lib"]][-1])'
}

if $build; then
    mkdir -p "$built"
    cd "$root"
    program test --locked -p melorrhagia --bin melorrhagia --no-run >"$built/app"
    program build --locked -p studio-panels --example plugin_gallery >"$built/gallery"
fi
[[ -s $built/app && -s $built/gallery ]] || fail "nothing is built yet; run without --no-build"
app=$(<"$built/app")
gallery=$(<"$built/gallery")
[[ -x $app && -x $gallery ]] || fail "the built programs are gone; run without --no-build"

known=$("$app" list_scenes --ignored --nocapture | grep -E $'^(scene|skipped)\t')
scenes=$(awk -F '\t' '$1 == "scene" { print $2 }' <<<"$known")
plugins=$("$gallery" --list)

if $list; then
    echo "Themes: ${themes[*]}"
    printf '\nScenes:\n%s\n' "$scenes"
    printf '\nPlugin editors:\n%s\n' "$plugins"
    printf '\nVisible, but without a picture:\n'
    awk -F '\t' '$1 == "skipped" { print $2 ": " $3 }' <<<"$known"
    exit
fi

# The lines of $1 that hold one of the names, or all without names.
matching() {
    if ((${#names[@]} == 0)); then
        echo "$1"
        return
    fi
    local patterns=() name
    for name in "${names[@]}"; do patterns+=(-e "$name"); done
    grep -F "${patterns[@]}" <<<"$1" || true
}
for name in ${names[@]+"${names[@]}"}; do
    grep -qF -e "$name" <<<"$scenes"$'\n'"$plugins" || fail "no scene or plugin holds '$name'; see --list"
done
scenes=$(matching "$scenes")
plugins=$(matching "$plugins")

scratch=$(mktemp -d "${TMPDIR:-/tmp}/blood-capture.XXXXXX")
trap 'rm -rf -- "${scratch:?}"' EXIT
mkdir -p "$scratch/new/plugins" "$scratch/logs"
mkdir -p "$out"
out=$(cd "$out" && pwd)

# Draws one kind of picture in one theme. Runs in a folder of its own, so
# that no run sees another's settings and paths in the pictures stay the same.
draw() {
    local kind=$1 theme=$2 work=$scratch/work-$1-$2 list
    mkdir -p "$work"
    cd "$work"
    export MELORRHAGIA_CONFIG_DIR=config MELORRHAGIA_CACHE_DIR=$work/cache
    if [[ $kind == scenes ]]; then
        list=$(tr '\n' ' ' <<<"$scenes")
        WINDOW_SCENES=$list WINDOW_SCENES_THEMES=$theme WINDOW_SCENES_OUT=$scratch/new \
            nice -n 10 "$app" capture_scenes --ignored --nocapture
    else
        # Words, one id each.
        # shellcheck disable=SC2086
        nice -n 10 "$gallery" "$scratch/new/plugins" "--themes=$theme" $plugins
    fi
}

started=$SECONDS
status=0
running=()
labels=()
finish() {
    local index
    for index in ${running[@]+"${!running[@]}"}; do
        if ! wait "${running[index]}"; then
            status=1
            echo "capture: ${labels[index]} failed:" >&2
            tail -n 40 "$scratch/logs/${labels[index]}" >&2
        fi
    done
    running=()
    labels=()
}
for kind in scenes plugins; do
    if [[ -z ${!kind} ]]; then continue; fi
    for theme in "${themes[@]}"; do
        if ((${#running[@]} >= jobs)); then finish; fi
        (draw "$kind" "$theme") >"$scratch/logs/$kind-$theme" 2>&1 &
        running+=($!)
        labels+=("$kind-$theme")
    done
done
finish

sheets=$out/sheets
if ((${#names[@]} > 0)); then sheets=$sheets/selection; fi
mkdir -p "$sheets"
pictures=()
for kind in scenes plugins; do
    for theme in "${themes[@]}"; do
        folder=$theme
        if [[ $kind == plugins ]]; then folder=plugins/$theme; fi
        drawn=()
        for picture in "$scratch/new/$folder"/*.png; do
            [[ -e $picture ]] || continue
            mkdir -p "$out/$folder"
            mv -f "$picture" "$out/$folder/"
            drawn+=("$out/$folder/${picture##*/}")
        done
        # An earlier run may have needed more pages.
        rm -f "${sheets:?}/${theme:?}-${kind:?}"-[0-9]*.png
        if ((${#drawn[@]} == 0)); then continue; fi
        pictures+=("${drawn[@]}")
        "$python" "$root/scripts/blood/capture-sheets.py" "$sheets/$theme-$kind" "${drawn[@]}" \
            >"$scratch/logs/sheet-$kind-$theme" 2>&1 &
        running+=($!)
        labels+=("sheet-$kind-$theme")
    done
done
finish
echo "capture: ${#pictures[@]} pictures in $out, sheets in $sheets, $((SECONDS - started))s"

hue=$root/scripts/blood/check-hue.py
if ((${#pictures[@]} == 0)); then
    echo "capture: nothing was drawn" >&2
    status=1
elif [[ -f $hue ]]; then
    if printf '%s\0' "${pictures[@]}" | xargs -0 -n 60 -P "$jobs" "$python" "$hue"; then
        echo "capture: hue check passed"
    else
        echo "capture: hue check FAILED" >&2
        status=1
    fi
else
    echo "capture: HUE CHECK SKIPPED, there is no scripts/blood/check-hue.py"
fi
exit "$status"
