#!/usr/bin/env bash
# Compares the Blood codecs in daw/ with the Rust crates the app uses: how far
# decoded samples are apart, whether written files are the same, and the time
# both take. Exits with an error when a file is outside its limit.
#
#   scripts/codecs/compare.sh [FOLDER]
#
# FOLDER keeps the test files and defaults to target/codec-compare. All files
# are made on the spot from generated music. AAC, Apple Lossless, CAF and AIFF
# files need afconvert, which comes with macOS. ADPCM files and FLAC in Ogg and
# MP4 need ffmpeg. Without them those files are left out, and a line says so.
set -euo pipefail

cd "$(dirname "$0")/../.."
work=${1:-target/codec-compare}
reference=target/release/examples/codec_reference
blood=target/codec-compare-tool
mkdir -p "$work/made"

# Blood wants a lock for the whole workspace, and another package here needs one.
if [[ ! -e package.lock ]]; then
    trap 'rm -f package.lock' EXIT
    cp daw/audio-io/examples/player/package.lock package.lock
fi

scripts/cargo-slot.sh build --quiet --release -p studio-media --example codec_reference
blood build codec_compare.main --release -o "$blood"

echo "== files, and the time the Rust encoders take"
"$reference" make "$work"

music=$work/music-16.wav
deep=$work/music-24.wav
wide=$work/wide-24.wav
made=$work/made

convert() { afconvert "$1" "$made/$2" "${@:3}"; }
if command -v afconvert >/dev/null; then
    convert "$music" music-aac.m4a -f m4af -d aac -b 192000
    convert "$music" low-aac.m4a -f m4af -d aac -b 64000
    convert "$music" mono-aac.m4a -f m4af -d aac -c 1 --mix
    convert "$music" music.aac -f adts -d aac -b 192000
    convert "$music" aac.caf -f caff -d aac
    convert "$music" alac16.m4a -f m4af -d alac
    convert "$deep" alac24.m4a -f m4af -d alac/3
    convert "$wide" alac-wide.m4a -f m4af -d alac/3
    convert "$music" alac.caf -f caff -d alac
    convert "$music" ima4.caf -f caff -d ima4
    for layout in BEI16 BEI24 BEI32 LEI16 LEI24 BEF32 LEF32 BEF64; do
        convert "$deep" "$layout.caf" -f caff -d "$layout"
    done
    for layout in I8 BEI16 BEI24 BEI32; do convert "$deep" "$layout.aiff" -f AIFF -d "$layout"; done
    for layout in BEI16 BEF32 BEF64 UI8 alaw ulaw; do convert "$deep" "$layout.aifc" -f AIFC -d "$layout"; done
    for layout in UI8 LEI16 LEI24 LEI32 LEF32 LEF64; do convert "$deep" "$layout.wav" -f WAVE -d "$layout"; done
    convert "$music" apple16.flac -f flac -d flac
    convert "$deep" apple24.flac -f flac -d flac -r 48000
    convert "$wide" apple-wide.flac -f flac -d flac
else
    echo "left out: files of afconvert, which is not here"
fi

if command -v ffmpeg >/dev/null; then
    encode() { ffmpeg -nostdin -loglevel error -y -i "$1" "${@:3}" "$made/$2"; }
    encode "$music" ms-adpcm.wav -c:a adpcm_ms
    encode "$music" ms-adpcm-mono.wav -ac 1 -c:a adpcm_ms
    encode "$music" ima-adpcm.wav -c:a adpcm_ima_wav
    encode "$music" ima-adpcm-mono.wav -ac 1 -c:a adpcm_ima_wav
    encode "$deep" flac.ogg -c:a flac
    encode "$deep" flac.mp4 -c:a flac
else
    echo "left out: files of ffmpeg, which is not here"
fi

echo "== encoders"
{
    for quality in -1 0 1 2 3 4 5 6 7 8 9 10; do
        "$blood" encode "$work/music.pcm" "$quality" "$work/music-q$quality.ogg"
    done
    for name in mono surround bursts rate8000 rate11025 rate16000 rate22050 rate32000 rate96000; do
        "$blood" encode "$work/$name.pcm" 6 "$work/$name-q6.ogg"
    done
    for depth in 16 24 32; do
        "$blood" encode "$work/music.pcm" "wav$depth" "$work/music-$depth.wav"
        "$blood" encode "$work/wide.pcm" "wav$depth" "$work/wide-$depth.wav"
    done
    "$blood" encode "$work/music.pcm" flac16 "$work/music-16.flac"
    "$blood" encode "$work/short.pcm" flac24 "$work/short-24.flac"
} | tee "$work/report"
# symphonia reads the FLAC files of the Blood encoder.
mv "$work/music-16.flac.blood" "$made/blood16.flac"
mv "$work/short-24.flac.blood" "$made/blood24.flac"
rm -f "$work"/*.blood

files=("$work"/music-q{-1,6,10}.ogg "$work"/{mono,surround,rate8000,rate96000}-q6.ogg "$work"/*-{16,24,32}.wav
    "$work/music-16.flac")
for file in "$made"/*; do
    if [[ $file != *.f32 ]]; then files+=("$file"); fi
done
rm -f "$made"/*.f32 "$work"/*.f32
echo "== symphonia"
"$reference" decode "${files[@]}"
echo "== Blood"
"$blood" "${files[@]}" | tee -a "$work/report"

if grep -E 'WRONG|refused' "$work/report" >/dev/null; then
    echo "outside the limits:" >&2
    grep -E 'WRONG|refused' "$work/report" >&2
    exit 1
fi
echo "every file is inside its limit"
