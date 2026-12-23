#!/usr/bin/env bash
# Scratch: how much compute a runner gives at N games at once, and how much of
# it real games use. Run from the repository root; PAIRS pairs a measure.
set -euo pipefail
source scripts/lib/evaluation.sh
load_settings ice-and-fire
P="${PAIRS:-40}" D=target/probe; mkdir -p "$D/bin"
lscpu | grep -E 'Model name|^CPU\(s\)|Thread|Core'
cargo build --quiet --release --locked -p ice-and-fire-arena
for v in v045 v046; do CG_BIN_DIR="$D/bin" scripts/cg-check.sh "games/ice-and-fire/releases/ice-and-fire-$v.rs" >/dev/null 2>&1; done
for j in ${CAL:-1 2 4 5 6}; do
  TIME_SCALE=auto TIME_TOLERANCE_MS=auto CALIBRATION_JOBS=$j
  calibrate_settings ice-and-fire "$D" 2>/dev/null
  printf 'PROBE calibration jobs=%s units=%s total=%s scale=%s tol=%s\n' "$j" "$MACHINE_SPEED" "$(awk "BEGIN{print $MACHINE_SPEED*$j}")" "$TIME_SCALE" "$TIME_TOLERANCE_MS"
  [[ $j -lt 4 ]] && continue
  TIMEFORMAT='%R %U %S'
  t=$( { time target/release/ice-and-fire-arena match --bot "a=$D/bin/ice-and-fire-v046" --bot "b=$D/bin/ice-and-fire-v045" --pairs "$P" --seed 7 --jobs "$j" --time-scale "$TIME_SCALE" --time-tolerance-ms "$TIME_TOLERANCE_MS" >"$D/m$j.txt" 2>/dev/null; } 2>&1 )
  awk -v t="$t" -v j="$j" -v p="$P" -v n="$(nproc)" 'BEGIN{split(t,a," "); printf "PROBE games jobs=%s wall=%.1fs user=%.1f sys=%.1f busy=%.0f%% pairs_per_min=%.1f\n",j,a[1],a[2],a[3],100*(a[2]+a[3])/a[1]/n,p/a[1]*60}'
  grep -i -E 'timeout|fault' "$D/m$j.txt" | head -4 | sed "s/^/PROBE jobs=$j /" || true
done
