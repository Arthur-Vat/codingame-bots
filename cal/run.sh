#!/usr/bin/env bash
# Scratch (E227): how well the calibration stands for the bot, and how a machine's speed moves with time.
# cal/run.sh BASE MINUTES TARGET: cycles of the frozen workload, then the bots' fixed work as the arena plays it.
set -euo pipefail
base="$1"; end=$(($(date +%s) + $2 * 60)); target="$3"; cd "$(dirname "$0")/.."
CARGO_TARGET_DIR="$target" cargo build --release --locked -p ice-and-fire-arena
bin="$(mktemp -d)"; n="$(nproc)"
for f in cal/w-cal.rs cal/w-cal55.rs games/ice-and-fire/calibration/ice-and-fire-timing.rs; do
  rustc +1.90.0 --edition 2021 -O "$f" -o "$bin/$(basename "$f" .rs)" 2>/dev/null
done
echo "cpu,$(sed -n 's/^model name.*: //p' /proc/cpuinfo | head -1),$n" >"$base.csv"
start=$(date +%s)
while (($(date +%s) < end)); do
  at=$(($(date +%s) - start))
  for ((i = 0; i < n; i++)); do CG_WORKLOAD_MS=1000 "$bin/ice-and-fire-timing" >"$bin/t$i" & done; wait
  cat "$bin"/t* | awk -v at="$at" '{print "timing," at "," $1}' >>"$base.csv"
  for w in w-cal w-cal55; do
    at=$(($(date +%s) - start))
    "$target/release/ice-and-fire-arena" match --bot a="$bin/$w" --bot b="$bin/$w" --pairs 4 --jobs "$n" --time-tolerance-ms 100 --show-bot-stderr >"$bin/out" 2>&1
    awk -v at="$at" -v w="$w" '$1 == "W" && $2 > 1 {print w "," at "," $3 "," $4 "," $5}' "$bin/out" >>"$base.csv"
  done
done
echo "calibration checked" >"$base.md"
