#!/usr/bin/env bash
# The SPRT of a release played over several calibrated runners (ADR 0074), run
# by the workflow .github/workflows/sprt-parallel.yml with the game's
# evaluation settings (games/GAME/evaluation.env: SPRT_*, TIME_SCALE=auto).
# scripts/sprt.sh stays the SPRT on one machine, for local runs and for games
# with one runner.
#
# Usage:
#   scripts/sprt-blocks.sh classify GAMES_JSON [FILE...]
#   scripts/sprt-blocks.sh plan GAME CANDIDATE.rs [BASELINE.rs]
#   scripts/sprt-blocks.sh build GAME CANDIDATE.rs BASELINE
#   scripts/sprt-blocks.sh calibrate GAME CANDIDATE.rs RUNNER
#   scripts/sprt-blocks.sh smoke GAME CANDIDATE.rs BASELINE
#   scripts/sprt-blocks.sh check GAME CANDIDATE.rs BASELINE BLOCKS
#   scripts/sprt-blocks.sh fail GAME CANDIDATE.rs BASELINE BLOCKS REASON
#   scripts/sprt-blocks.sh verdict
#
# How it works. The pairs of the test are numbered from 0, and a pair's games
# depend on its number and the test's seed only. They are cut into blocks of
# SPRT_BLOCK_PAIRS consecutive pairs, which SPRT_RUNNERS runners claim and play
# one after the other (scripts/sprt-queue.cjs `play`), so that a fast runner
# plays more of them. The coordinator (`coordinate` there) takes the blocks in
# the order of their numbers, whoever played them, and has `check` look at the
# SPRT's bounds after every SPRT_CHECK_PAIRS pairs. So the number of runners
# and their speeds change how long the test takes, not which games it counts:
# the verdict is that of the same pairs played on one machine and checked as
# often. At the cap, SPRT_MAX_PAIRS (rounded up to a check), the test ends.
# The coordinator's machine plays the smoke test first, while the runners play:
# a candidate that fails it stops them. A partial re-run of a workflow run
# ("re-run failed jobs") cannot work: the artifacts are named after the run's
# attempt, which the jobs not re-run do not share. The workflow refuses it.
#
# classify: for the games of the JSON array GAMES_JSON and the added release
# FILEs of the pull request, prints (and appends to $GITHUB_OUTPUT) three lines:
#   serial_games=["id",...]     the games with SPRT_RUNNERS 1 (or none)
#   parallel_games=["id",...]   the games with more
#   parallel_candidates={"id":"games/id/releases/x.rs",...}   the candidate of each
# A game with more than one runner needs TIME_SCALE=auto (calibrated; the
# runners differ in speed otherwise), SPRT_BLOCK_PAIRS, SPRT_CHECK_PAIRS (a
# whole number of blocks), and exactly one added release: one experiment per
# pull request. Exit status 1 otherwise.
#
# plan: checks the game and the files (a game folder name, releases of
# games/GAME/releases), finds the baseline (BASELINE.rs, else the newest
# release older than the candidate, else `bot:` and the game's BASELINE_BOT),
# and prints, also to $GITHUB_OUTPUT: candidate, candidate_name, baseline,
# baseline_name, runners (a JSON array of numbers), block_pairs, blocks (up to
# the cap), check_pairs, seed (the candidate's, ADR 0066) and key (of the kept
# result: the framework's and the game's code and these two bots; the seed
# follows from the candidate's name).
#
# Seed (ADR 0066): the smoke test and the SPRT take their seed from the
# candidate's name, or from SPRT_SEED in the environment when set.
#
# build: compiles, once for every machine of the run, into
# target/sprt-parallel/bin: the arena as `arena`, the two bots and the random
# bot under their names, and the calibration's bot as `calibration`.
#
# calibrate: measures this machine at its own parallelism (ADR 0048, decision
# 2) and writes the arena's options to target/sprt-parallel/options, and its
# line of the report to target/sprt-parallel/calibration.txt.
#
# smoke: calibrates this machine and plays the smoke test of scripts/sprt.sh.
# Writes target/sprt-parallel/head.txt (the report's beginning, with the smoke
# test) and smoke-status (0 passed, 1 failed); a failed one is also the
# result. The games are kept as records in RECORDS_DIR when it is set, a sample
# of RECORDS_SAMPLE (10). Exit status 2 on errors only.
#
# check: runs the arena's `sprt-check` over the blocks 0 to BLOCKS - 1 in
# target/sprt-parallel/blocks. Exit status 0 when they give a verdict: the
# result is then in target/sprt-result, report.txt, status (0 accepted; 1
# rejected, inconclusive at the cap, or a candidate's fault; 2 error) and
# origin. Exit status 4 when they do not yet, 2 on errors.
#
# fail: writes a result of status 2 with the REASON, after BLOCKS blocks.
#
# verdict: ends with the status of the result, and with 2 when there is none: a
# test that ends without a word has not accepted its candidate.
#
# Environment: SPRT_WORK (target/sprt-parallel), SPRT_RESULT
# (target/sprt-result), RUN_ID and RUN_ATTEMPT (the result's origin).
set -euo pipefail

cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/evaluation.sh
source scripts/lib/evaluation.sh

work="${SPRT_WORK:-target/sprt-parallel}"
result_dir="${SPRT_RESULT:-target/sprt-result}"
# A block leaves two artifacts, its claim and its games, or a few more when two
# runners played it.
readonly MAX_BLOCKS=400

usage() {
  sed -n '/^# Usage:/,/^# How it works/p' "$0" | sed '$d;s/^# \{0,1\}//' >&2
  exit 2
}

die() {
  echo "error: $*" >&2
  exit 2
}

valid_game() { [[ ${1-} =~ ^[A-Za-z0-9_-]+$ ]]; }

# A release of game $1 given as path $2: games/GAME/releases/NAME.rs, a file.
check_release() { # check_release <game> <path> <what>
  local pattern="^games/$1/releases/[A-Za-z0-9._-]+\\.rs\$"
  [[ $2 =~ $pattern ]] || die "$3 '$2' is not a release of $1 (games/$1/releases/NAME.rs)"
  [[ -f $2 ]] || die "$3 $2 does not exist"
}

emit() { # emit <name>=<value>: to stdout and to $GITHUB_OUTPUT
  echo "$1"
  if [[ -n ${GITHUB_OUTPUT:-} ]]; then
    echo "$1" >>"$GITHUB_OUTPUT"
  fi
}

name_of() { basename "$1" .rs; }

# The name in the games of baseline $1, as `plan` prints it: a release's, or
# that of the file that `build` makes of a bot of game $game.
baseline_name() {
  if [[ $1 == bot:* ]]; then echo "$game-${1#bot:}"; else name_of "$1"; fi
}

# Sets the shared settings for game $1 and checks the ones a parallel SPRT needs.
parallel_settings() {
  load_settings "$1"
  TIME_SCALE="${SPRT_TIME_SCALE:-$TIME_SCALE}"
  TIME_TOLERANCE_MS="${SPRT_TIME_TOLERANCE_MS:-$TIME_TOLERANCE_MS}"
  local key
  for key in SPRT_RUNNERS SPRT_BLOCK_PAIRS SPRT_CHECK_PAIRS SPRT_MAX_PAIRS; do
    [[ ${!key:-} =~ ^[1-9][0-9]*$ ]] || die "$key must be a positive number (now '${!key:-}') in games/$1/evaluation.env"
  done
  if ((SPRT_RUNNERS < 2)); then
    die "$1 has SPRT_RUNNERS=$SPRT_RUNNERS: its SPRT is not played over runners"
  fi
  if [[ $TIME_SCALE != auto || $TIME_TOLERANCE_MS != auto ]]; then
    die "$1 plays its SPRT over $SPRT_RUNNERS runners, which differ in speed: it needs TIME_SCALE=auto and TIME_TOLERANCE_MS=auto (calibrated, ADR 0048, ADR 0049 decision 8)"
  fi
  if ((SPRT_CHECK_PAIRS % SPRT_BLOCK_PAIRS != 0)); then
    die "SPRT_CHECK_PAIRS ($SPRT_CHECK_PAIRS) must be a whole number of blocks of SPRT_BLOCK_PAIRS ($SPRT_BLOCK_PAIRS) pairs in games/$1/evaluation.env"
  fi
  ROUND_BLOCKS=$((SPRT_CHECK_PAIRS / SPRT_BLOCK_PAIRS))
  if ((SPRT_MAX_PAIRS > MAX_BLOCKS * SPRT_BLOCK_PAIRS)); then
    die "SPRT_MAX_PAIRS ($SPRT_MAX_PAIRS) is more than $MAX_BLOCKS blocks of SPRT_BLOCK_PAIRS ($SPRT_BLOCK_PAIRS) pairs in games/$1/evaluation.env: each makes two artifacts or more, and GitHub lists only 1,000 of a run"
  fi
}

# Sets game, candidate, cand and the settings from GAME ($1) and CANDIDATE.rs
# ($2), for every mode after `plan`.
start() {
  game="$1"
  candidate="$2"
  valid_game "$game" || die "'$game' is not a game name"
  check_release "$game" "$candidate" "the candidate"
  parallel_settings "$game"
  use_candidate_seed "$candidate"
  cand="$(name_of "$candidate")"
}

# ---- classify ----------------------------------------------------------

mode_classify() {
  (($# >= 1)) || usage
  local games_json="$1" game runners file rest count
  shift
  local -a serial=() parallel=() entries=() found=()
  while IFS= read -r game; do
    [[ -n $game ]] || continue
    valid_game "$game" || die "'$game' is not a game name"
    runners="$(sed -n 's/^SPRT_RUNNERS=//p' "games/$game/evaluation.env" | head -n 1)"
    if [[ -z $runners || $runners == 1 ]]; then
      serial+=("$game")
      continue
    fi
    [[ $runners =~ ^[1-9][0-9]*$ ]] || die "SPRT_RUNNERS of $game is '$runners', not a number"
    # The settings of a game over runners are checked in full here, before any
    # runner starts.
    (
      parallel_settings "$game"
    ) || exit 2
    found=()
    for file in "$@"; do
      file="${file#./}"
      rest="${file#"games/$game/releases/"}"
      if [[ $file == "games/$game/releases/"* && $rest != */* && $file == *.rs ]]; then
        found+=("$file")
      fi
    done
    count=${#found[@]}
    if ((count != 1)); then
      echo "::error title=$game SPRT::the pull request adds $count releases of $game, which plays its SPRT over $runners runners; one experiment per pull request, so add exactly one release" >&2
      exit 1
    fi
    [[ ${found[0]} =~ ^[A-Za-z0-9._/-]+$ ]] || die "unsupported characters in the name of ${found[0]}"
    parallel+=("$game")
    entries+=("$(jq -cn --arg game "$game" --arg candidate "${found[0]}" '{key: $game, value: $candidate}')")
  done < <(jq -r '.[]' <<<"$games_json")
  emit "serial_games=$(printf '%s\n' ${serial[@]+"${serial[@]}"} | jq -R . | jq -sc 'map(select(. != ""))')"
  emit "parallel_games=$(printf '%s\n' ${parallel[@]+"${parallel[@]}"} | jq -R . | jq -sc 'map(select(. != ""))')"
  emit "parallel_candidates=$(printf '%s\n' ${entries[@]+"${entries[@]}"} | jq -sc 'map(select(. != null)) | from_entries')"
}

# ---- plan --------------------------------------------------------------

mode_plan() {
  (($# >= 2 && $# <= 3)) || usage
  game="$1"
  local candidate="$2" baseline="${3:-}"
  valid_game "$game" || die "'$game' is not a game name"
  [[ -f games/$game/evaluation.env ]] || die "'$game' is not a game with an evaluation.env"
  check_release "$game" "$candidate" "the candidate"
  parallel_settings "$game"
  use_candidate_seed "$candidate"
  if [[ -n $baseline ]]; then
    check_release "$game" "$baseline" "the baseline"
  else
    local candidate_name
    candidate_name="$(name_of "$candidate")"
    baseline="$(releases "$game" | awk -v c="$candidate_name" '
      { n = $0; sub(".*/", "", n); sub("\\.rs$", "", n) }
      n == c { exit }
      { last = $0 }
      END { print last }')"
    if [[ -z $baseline ]]; then
      [[ ${BASELINE_BOT:-} =~ ^[A-Za-z0-9_-]+$ ]] || die "BASELINE_BOT is missing in games/$game/evaluation.env"
      baseline="bot:$BASELINE_BOT"
    fi
  fi
  [[ $baseline != "$candidate" ]] || die "the candidate and the baseline are the same file"
  local base
  base="$(baseline_name "$baseline")"
  # A result is kept for the exact code and settings it was obtained with, as
  # in sprt.yml, and for these two bots: a run may test any two releases.
  local hash
  hash="$(git ls-tree -r HEAD -- Cargo.toml Cargo.lock crates scripts "games/$game" | grep -v -e '\.md$' -e "[[:space:]]games/$game/league\.jsonl\$" | sha256sum | cut -c 1-20)"
  emit "candidate=$candidate"
  emit "candidate_name=$(name_of "$candidate")"
  emit "baseline=$baseline"
  emit "baseline_name=$base"
  emit "runners=[$(seq -s, 0 $((SPRT_RUNNERS - 1)))]"
  emit "block_pairs=$SPRT_BLOCK_PAIRS"
  local rounds=$(((SPRT_MAX_PAIRS + SPRT_CHECK_PAIRS - 1) / SPRT_CHECK_PAIRS))
  emit "blocks=$((rounds * ROUND_BLOCKS))"
  emit "check_pairs=$SPRT_CHECK_PAIRS"
  emit "seed=$SEED"
  emit "key=sprt-blocks-$game-$(name_of "$candidate")-$base-$hash"
}

# ---- build and calibrate -----------------------------------------------

mode_build() {
  (($# == 3)) || usage
  local candidate cand baseline="$3"
  start "$1" "$2"
  mkdir -p "$work/bin"
  build_tools "$game"
  cp "target/release/$game-arena" "$work/bin/arena"
  local -a files=("$candidate")
  if [[ $baseline == bot:* ]]; then
    bundle_bot "$game" "${baseline#bot:}" "$work"
    files+=("$work/$(baseline_name "$baseline").rs")
  else
    check_release "$game" "$baseline" "the baseline"
    files+=("$baseline")
  fi
  bundle_bot "$game" random "$work"
  files+=("$work/$game-random.rs")
  CG_BIN_DIR="$work/bin" scripts/cg-check.sh "${files[@]}" >&2
  compile_calibration "$game" "$work/calibration"
  cp "$work/calibration/bin/$game-$CALIBRATION_BOT" "$work/bin/calibration"
}

# Calibrates this machine (CALIBRATION_JOBS copies at once, the number of CPUs:
# the games the arena plays at once, ADR 0048) with the programs of `build`.
calibrate_machine() {
  # An artifact does not keep the programs' execution rights.
  chmod +x "$work"/bin/*
  CALIBRATION_BIN="$work/bin/calibration" calibrate_settings "$game" "$work/calibration"
}

mode_calibrate() {
  (($# == 3)) || usage
  local candidate cand runner="$3"
  start "$1" "$2"
  [[ $runner =~ ^[0-9]{1,2}$ ]] || die "RUNNER must be a number"
  calibrate_machine
  arena_options >"$work/options"
  calibration_line "runner $runner" | tee "$work/calibration.txt"
}

# One line on a runner's calibration.
calibration_line() { # calibration_line <label>
  echo "  $1: $CALIBRATION_BOT workload${CALIBRATION_FILE:+ (frozen, ADR 0070)} at $MACHINE_SPEED units a millisecond, $CALIBRATION_JOBS games at a time (CodinGame $CG_SPEED): time scale $TIME_SCALE, tolerance $TIME_TOLERANCE_MS ms"
}

# The settings in words, apart from each runner's calibration.
describe_parallel() {
  local percent
  percent="$(awk -v rate="$MAX_TIMEOUT_RATE" 'BEGIN { print rate * 100 }')"
  echo "opening plies $OPENING_PLIES, seed $SEED (from $SEED_ORIGIN, ADR 0066), timeouts allowed in up to $percent% of games; each runner calibrated to CodinGame's speed and real limit (ADR 0048); the SPRT played in blocks of $SPRT_BLOCK_PAIRS pairs shared between $SPRT_RUNNERS runners, checked after every $SPRT_CHECK_PAIRS pairs in the order of their numbers (ADR 0074)"
}

# ---- smoke -------------------------------------------------------------

mode_smoke() {
  (($# == 3)) || usage
  local candidate cand base
  start "$1" "$2"
  base="$(baseline_name "$3")"
  calibrate_machine
  local -a options
  read -r -a options <<<"$(arena_options)"
  local -a records=()
  if [[ -n ${RECORDS_DIR:-} ]]; then
    records=(--records "$RECORDS_DIR/$cand-smoke" --records-sample "${RECORDS_SAMPLE:-10}")
  fi
  local head="$work/head.txt" status=0
  {
    echo "Candidate: $cand. Baseline: $base."
    echo "Settings: $(describe_parallel)."
    echo
  } >"$head"
  if ((SMOKE_PAIRS > 0)); then
    {
      echo "Smoke test against $game-random, on a runner calibrated as follows:"
      calibration_line "smoke test"
    } >>"$head"
    "$work/bin/arena" match "${options[@]}" ${records[@]+"${records[@]}"} --expect-no-faults-from "$cand" \
      --bot "$cand=$work/bin/$cand" --bot "random=$work/bin/$game-random" \
      --pairs "$SMOKE_PAIRS" --min-score "$SMOKE_MIN_SCORE" \
      --out "$work/$cand-smoke.jsonl" >>"$head" || status=$?
    if ((status >= 2)); then
      die "the smoke test could not run (arena status $status)"
    fi
    if ((status != 0)); then
      {
        echo
        echo "Verdict: SMOKE TEST FAILED (needs a score of $SMOKE_MIN_SCORE, no crash or invalid answer, and timeouts within MAX_TIMEOUT_RATE=$MAX_TIMEOUT_RATE)"
      } >>"$head"
    else
      echo >>"$head"
    fi
  fi
  cat "$head"
  if ((status != 0)); then
    write_result 1 ""
  fi
  echo "$status" >"$work/smoke-status"
}

# ---- check and fail ----------------------------------------------------

# Writes the result: $1 the status, $2 the text after the head and the
# calibrations (the SPRT's lines, or the reason), empty when the smoke test
# failed, which is the whole report then.
write_result() {
  mkdir -p "$result_dir"
  {
    cat "$work/head.txt" 2>/dev/null || true
    if [[ -n $2 ]]; then
      echo "Calibration of the runners whose blocks came in:"
      cat "$work"/calibrations/*.txt 2>/dev/null | sort -V || true
      echo
      echo "SPRT against $base, in blocks of $SPRT_BLOCK_PAIRS pairs shared between $SPRT_RUNNERS runners:"
      echo "$2"
    fi
  } | sed '/^::error title=/d' >"$result_dir/report.txt"
  echo "${RUN_ID:-local}-${RUN_ATTEMPT:-0}" >"$result_dir/origin"
  echo "$1" >"$result_dir/status"
  echo "Result: status $1."
}

# Runs sprt-check over the first $1 blocks; sets check_code and check_output.
run_check() {
  local block
  local -a blocks=()
  for ((block = 0; block < $1; block++)); do
    blocks+=(--block "$work/blocks/$block.jsonl")
  done
  check_code=0
  check_output="$("$work/bin/arena" sprt-check "${blocks[@]}" --round-blocks "$ROUND_BLOCKS" --block-pairs "$SPRT_BLOCK_PAIRS" \
    --candidate "$cand" --baseline "$base" \
    --elo0 "$SPRT_ELO0" --elo1 "$SPRT_ELO1" --alpha "$SPRT_ALPHA" --beta "$SPRT_BETA" \
    --max-pairs "$SPRT_MAX_PAIRS" --expect-no-faults-from "$cand" \
    --max-timeout-rate "$MAX_TIMEOUT_RATE" 2>&1)" || check_code=$?
}

mode_check() {
  (($# == 4)) || usage
  local candidate cand base check_code check_output
  start "$1" "$2"
  base="$(baseline_name "$3")"
  [[ $4 =~ ^[1-9][0-9]*$ ]] || die "BLOCKS must be a positive number"
  run_check "$4"
  echo "$(($4 * SPRT_BLOCK_PAIRS)) pairs: sprt-check exit $check_code. $(grep -E '^SPRT ' <<<"$check_output" | tail -n 1)"
  case $check_code in
    0) write_result 0 "$check_output" ;;
    1 | 3) write_result 1 "$check_output" ;;
    4) exit 4 ;;
    *)
      echo "$check_output" >&2
      die "sprt-check failed (status $check_code)"
      ;;
  esac
}

mode_fail() {
  (($# == 5)) || usage
  local candidate cand base check_code check_output=""
  start "$1" "$2"
  base="$(baseline_name "$3")"
  [[ $4 =~ ^[0-9]+$ ]] || die "BLOCKS must be a number"
  if (($4 > 0)); then
    run_check "$4"
  fi
  write_result 2 "${check_output:+$check_output
}error: $5 ($(($4 * SPRT_BLOCK_PAIRS)) pairs counted)."
}

mode_verdict() {
  (($# == 0)) || usage
  local status
  status="$(cat "$result_dir/status" 2>/dev/null || true)"
  if [[ ! $status =~ ^[0-9]+$ ]]; then
    echo "::error title=SPRT::the test ended without a verdict: look at the steps before this one"
    exit 2
  fi
  exit "$status"
}

# ---- main --------------------------------------------------------------

(($# >= 1)) || usage
mode="$1"
shift
case $mode in
  classify) mode_classify "$@" ;;
  plan) mode_plan "$@" ;;
  build) mode_build "$@" ;;
  calibrate) mode_calibrate "$@" ;;
  smoke) mode_smoke "$@" ;;
  check) mode_check "$@" ;;
  fail) mode_fail "$@" ;;
  verdict) mode_verdict "$@" ;;
  *)
    echo "sprt-blocks: unknown mode $mode" >&2
    usage
    ;;
esac
