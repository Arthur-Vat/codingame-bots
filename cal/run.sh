#!/usr/bin/env bash
# Scratch: the new speed test (the bot's own search on eight positions) as a loop and inside games, beside the frozen workload.
# cal/run.sh BASE MINUTES TARGET
set -euo pipefail
base="$1"; target="$3"; cd "$(dirname "$0")/.."
CARGO_TARGET_DIR="$target" cargo build --release --locked -p ice-and-fire-arena
bin="$(mktemp -d)"; n="$(nproc)"
for f in cal/speed.rs games/ice-and-fire/calibration/ice-and-fire-timing.rs; do
  rustc +1.90.0 --edition 2021 -O "$f" -o "$bin/$(basename "$f" .rs)" 2>/dev/null
done
echo "cpu,$(sed -n 's/^model name.*: //p' /proc/cpuinfo | head -1),$n" >"$base.csv"
start=$(date +%s); end=$((start + $2 * 60))
while (($(date +%s) < end)); do
  for w in ice-and-fire-timing speed; do
    at=$(($(date +%s) - start))
    for ((i = 0; i < n; i++)); do CG_WORKLOAD_MS=1000 "$bin/$w" >"$bin/t$i" & done; wait
    cat "$bin"/t? | awk -v at="$at" -v w="$w" '{print "loop," w "," at "," $1}' >>"$base.csv"
  done
  at=$(($(date +%s) - start))
  "$target/release/ice-and-fire-arena" match --bot a="$bin/speed" --bot b="$bin/speed" --pairs 6 --jobs "$n" --time-tolerance-ms 100 --show-bot-stderr >"$bin/out" 2>&1
  grep -o 'speed [0-9]* [0-9]* [0-9]* [0-9]*' "$bin/out" | awk -v at="$at" '{print "game," at "," $2 "," $3 "," $4 "," $5}' >>"$base.csv"
done
echo "calibration checked" >"$base.md"
