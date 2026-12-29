#!/bin/sh
# Builds the proof and runs every measurement. Usage: scripts/measure.sh [SECONDS] [BUSY_THREADS]
# Plays at -100 dB through the default output. Takes about a minute with the default 30 s.
set -eu
cd "$(dirname "$0")/.."
export PATH="$HOME/.blood/bin:$PATH"
seconds=${1:-30}
busy=${2:-8}
mkdir -p build
blood build rtaudio.main --release -o build/rtaudio
blood build rtaudio.trap.main --release -o build/trap_demo
blood build rtaudio --release --emit cdylib -o build/librtaudio.dylib
blood build rtlaunch.main --release -o build/rtlaunch
clang -O2 -dynamiclib -Wall -o build/watch-callback.dylib scripts/watch-callback.c -framework AudioToolbox
clang -O2 -Wall -o build/control scripts/control.c -framework AudioToolbox -framework CoreAudio

echo "== $seconds s beside $busy busy threads, load average $(sysctl -n vm.loadavg)"
build/control "$seconds" > build/control.txt &
build/rtaudio "$seconds" "$busy"
wait
echo "== a silent C callback on the same device in the same $seconds s"
cat build/control.txt
echo "== calls to the allocator, locks and blocking functions inside the callback, 4 s"
WATCH_TRACE=1 DYLD_INSERT_LIBRARIES=build/watch-callback.dylib build/rtaudio 4 "$busy" 2>&1 >/dev/null
echo "== a trap in the callback of an executable"
status=0
build/trap_demo 0 2>&1 | head -1
build/trap_demo 0 2>/dev/null || status=$?
echo "exit code $status"
echo "== the same traps in a dynamic library: bounds, then overflow"
build/rtlaunch build/librtaudio.dylib rtaudio_trap_demo 0
build/rtlaunch build/librtaudio.dylib rtaudio_trap_demo 1
