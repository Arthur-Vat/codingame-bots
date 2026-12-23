#!/usr/bin/env bash
# Scratch: does this runner choose the same plans, and is its search as fast,
# next to the calibration's workload, as on another processor?
set -euo pipefail
source scripts/lib/evaluation.sh
load_settings ice-and-fire
D=target/probe; mkdir -p "$D"
lscpu | grep -E 'Model name'
cargo build --quiet --release --locked -p ice-and-fire-bot-plan --features analysis
for j in 1 4; do
  for r in 1 2; do
    TIME_SCALE=auto TIME_TOLERANCE_MS=auto CALIBRATION_JOBS=$j
    calibrate_settings ice-and-fire "$D" 2>/dev/null
    pids=()
    for ((i = 0; i < j; i++)); do
      target/release/ice-and-fire-bot-plan speed --positions games/ice-and-fire/bots/plan/speed-bank.txt --tries 600 --reps 4 --answers "$D/ans-$i.txt" >"$D/speed-$i.txt" 2>&1 &
      pids+=("$!")
    done
    for p in "${pids[@]}"; do wait "$p"; done
    echo "PROBE jobs=$j round=$r units=$MACHINE_SPEED answers=$(sha256sum "$D/ans-0.txt" | cut -c1-12)"
    for ((i = 0; i < j; i++)); do grep "Tries a ms" "$D/speed-$i.txt" | sed "s/^/PROBE speed jobs=$j copy=$i /"; done
  done
done
