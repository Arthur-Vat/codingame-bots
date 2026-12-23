#!/usr/bin/env bash
# Tests scripts/sprt-blocks.sh and scripts/sprt-queue.cjs without a network or
# a build: which games play their SPRT over runners, the plan of a test, the
# seed, the calibration and the smoke test, and a whole test over runners with
# a stand-in arena and folders for the artifacts: which blocks count, in which
# order, and what happens when a runner or the smoke test fails.
# Usage: scripts/tests/sprt-blocks-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset GITHUB_OUTPUT GITHUB_ENV SPRT_WORK SPRT_RESULT RECORDS_DIR RUN_ID RUN_ATTEMPT
unset "${!SPRT_@}" TIME_SCALE TIME_TOLERANCE_MS

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}
expect() { # expect <description> <actual> <expected>
  checks=$((checks + 1))
  if [[ $2 != "$3" ]]; then fail "$1: expected '$3', got '$2'"; fi
}
contains() { # contains <description> <text> <needle>
  checks=$((checks + 1))
  if [[ $2 != *"$3"* ]]; then fail "$1: '$3' not found in: $2"; fi
}

repo="$tmp_dir/repo"
mkdir -p "$repo/scripts/lib"
cp "$repo_root/scripts/sprt-blocks.sh" "$repo_root/scripts/sprt-queue.cjs" "$repo/scripts/"
cp "$repo_root/scripts/lib/evaluation.sh" "$repo_root/scripts/lib/pair-queue.cjs" "$repo/scripts/lib/"
for game in toy solo; do
  mkdir -p "$repo/games/$game/releases"
  touch "$repo/games/$game/releases/$game-v001.rs" "$repo/games/$game/releases/$game-v002.rs"
done
cat >"$repo/games/toy/evaluation.env" <<'ENV'
TIME_SCALE=auto
TIME_TOLERANCE_MS=auto
SEED=1
OPENING_PLIES=0
MAX_TIMEOUT_RATE=0.01
SPRT_ELO0=0
SPRT_ELO1=10
SPRT_ALPHA=0.05
SPRT_BETA=0.05
SPRT_MAX_PAIRS=390
SPRT_RUNNERS=3
SPRT_BLOCK_PAIRS=5
SPRT_CHECK_PAIRS=20
BASELINE_BOT=greedy
SMOKE_PAIRS=4
SMOKE_MIN_SCORE=0.99
CALIBRATION_BOT=greedy
CG_SPEED=50
CG_EXTRA_MS=10
CALIBRATION_JOBS=2
ENV
sed -e 's/^TIME_SCALE=.*/TIME_SCALE=1/' -e 's/^TIME_TOLERANCE_MS=.*/TIME_TOLERANCE_MS=0/' -e 's/^SPRT_RUNNERS=.*/SPRT_RUNNERS=1/' \
  "$repo/games/toy/evaluation.env" >"$repo/games/solo/evaluation.env"
(
  cd "$repo"
  git init -q
  git add -A
  git -c user.name=t -c user.email=t@example.com commit -q -m init
)
script="$repo/scripts/sprt-blocks.sh"
run() { # run <args>...: the script in the stand-in repository; sets output, status
  status=0
  output="$("$script" "$@" 2>&1)" || status=$?
}

# ---- classify ----
run classify '["solo","toy"]' games/toy/releases/toy-v002.rs games/solo/releases/solo-v002.rs
expect "classify status" "$status" 0
contains "classify" "$output" 'serial_games=["solo"]'
contains "classify" "$output" 'parallel_games=["toy"]'
contains "classify" "$output" 'parallel_candidates={"toy":"games/toy/releases/toy-v002.rs"}'
run classify '["solo"]' games/solo/releases/solo-v002.rs
contains "classify serial only" "$output" 'parallel_candidates={}'
run classify '[]'
contains "classify nothing" "$output" 'serial_games=[]'
run classify '["toy"]' games/toy/releases/toy-v001.rs games/toy/releases/toy-v002.rs
expect "two releases" "$status" 1
contains "two releases" "$output" "one experiment per pull request"
run classify '["toy"]' games/solo/releases/solo-v002.rs
expect "no release of the game" "$status" 1
sed -i 's/^TIME_SCALE=auto/TIME_SCALE=1/' "$repo/games/toy/evaluation.env"
run classify '["toy"]' games/toy/releases/toy-v002.rs
expect "not calibrated" "$status" 2
contains "not calibrated" "$output" "needs TIME_SCALE=auto"
sed -i 's/^TIME_SCALE=1/TIME_SCALE=auto/' "$repo/games/toy/evaluation.env"

# ---- plan ----
run plan toy games/toy/releases/toy-v002.rs
expect "plan status" "$status" 0
contains "plan" "$output" "baseline=games/toy/releases/toy-v001.rs"
contains "plan" "$output" "runners=[0,1,2]"
contains "plan" "$output" "block_pairs=5"
contains "plan" "$output" "check_pairs=20"
# 390 pairs are 20 checks of 20, the last one past the cap, of 4 blocks each.
contains "plan" "$output" "blocks=80"
contains "plan" "$output" "key=sprt-blocks-toy-toy-v002-toy-v001-"
run plan toy games/toy/releases/toy-v001.rs
contains "plan first release" "$output" "baseline=bot:greedy"
contains "plan first release" "$output" "baseline_name=toy-greedy"
SPRT_CHECK_PAIRS=18 run plan toy games/toy/releases/toy-v002.rs
expect "checks between blocks" "$status" 2
contains "checks between blocks" "$output" "must be a whole number of blocks"
SPRT_MAX_PAIRS=2000 run plan toy games/toy/releases/toy-v002.rs
expect "as many blocks as GitHub can list" "$status" 0
SPRT_MAX_PAIRS=2001 run plan toy games/toy/releases/toy-v002.rs
expect "more blocks than GitHub can list" "$status" 2
contains "more blocks than GitHub can list" "$output" "is more than 400 blocks"
run plan 'toy/../x' games/toy/releases/toy-v002.rs
expect "bad game" "$status" 2
run plan toy 'games/toy/releases/../../../etc/passwd'
expect "bad candidate" "$status" 2
run plan toy games/toy/releases/toy-v002.rs games/toy/releases/toy-v002.rs
expect "same bot" "$status" 2

# ---- the seed (ADR 0066) ----
seed_v038=854398777087864477
seed_of() { (cd "$repo_root" && source scripts/lib/evaluation.sh && candidate_seed "$1"); }
expect "candidate_seed" "$(seed_of ice-and-fire-v038)" "$seed_v038"
checks=$((checks + 1))
if [[ "$(seed_of ice-and-fire-v039)" == "$seed_v038" ]]; then fail "another candidate should have another seed"; fi
expect "plan seed is the candidate's" "$(sed -n 's/^seed=//p' <<<"$(run plan toy games/toy/releases/toy-v002.rs; echo "$output")")" "$(seed_of toy-v002)"
use_seed() { # use_seed <candidate file>: prints "SEED|SEED_ORIGIN"; fails as the function does
  local status=0
  (cd "$repo_root" && source scripts/lib/evaluation.sh && use_candidate_seed "$1" && echo "$SEED|$SEED_ORIGIN") 2>&1 || status=$?
  return "$status"
}
expect "use_candidate_seed" "$(unset SPRT_SEED; use_seed games/x/releases/ice-and-fire-v038.rs)" "$seed_v038|the candidate's name"
expect "empty SPRT_SEED" "$(SPRT_SEED="" use_seed games/x/releases/ice-and-fire-v038.rs)" "$seed_v038|the candidate's name"
expect "SPRT_SEED wins" "$(SPRT_SEED=18446744073709551615 use_seed games/x/releases/ice-and-fire-v038.rs)" "18446744073709551615|SPRT_SEED"
bad_seed="$(SPRT_SEED=abc use_seed games/x/releases/a.rs)" && bad_status=0 || bad_status=$?
expect "bad SPRT_SEED status" "$bad_status" 2
contains "bad SPRT_SEED" "$bad_seed" "SPRT_SEED must be a decimal number"
expect "too large SPRT_SEED" "$(SPRT_SEED=18446744073709551616 use_seed games/x/releases/a.rs >/dev/null 2>&1; echo $?)" 2
# shellcheck disable=SC2016
# Every mode that plays or reports takes the candidate's seed, as sprt.sh does.
expect "modes using the candidate's seed" "$(grep -c '^  use_candidate_seed "\$candidate"$' "$repo_root/scripts/sprt-blocks.sh")" 2
# shellcheck disable=SC2016
expect "every other mode starts so" "$(grep -c '^  start "\$1" "\$2"$' "$repo_root/scripts/sprt-blocks.sh")" 5
# shellcheck disable=SC2016
expect "sprt.sh uses the candidate's seed" "$(grep -c '^use_candidate_seed "\$candidate"$' "$repo_root/scripts/sprt.sh")" 1
# shellcheck disable=SC2016
contains "reports say the origin" "$(grep -h 'seed \$SEED' "$repo_root/scripts/sprt-blocks.sh" "$repo_root/scripts/lib/evaluation.sh")" 'ADR 0066'

# ---- calibration and smoke test ----
work="$tmp_dir/work"
result="$tmp_dir/result"
export SPRT_WORK="$work" SPRT_RESULT="$result" RUN_ID=5 RUN_ATTEMPT=1
mkdir -p "$work/bin"
candidate=games/toy/releases/toy-v002.rs
baseline=games/toy/releases/toy-v001.rs
printf '#!/usr/bin/env bash\necho 100\necho 100\n' >"$work/bin/calibration"
# A stand-in arena. `match` plays the pairs of standard input, TOY_MS a pair,
# or the smoke test, which fails when the file smoke-fails exists. `sprt-check`
# needs every block to hold the pairs of its number, and accepts from
# TOY_ACCEPT blocks on.
cat >"$work/bin/arena" <<'ARENA'
#!/usr/bin/env node
const fs = require('node:fs');
const args = process.argv.slice(2);
const all = (name) => args.flatMap((arg, i) => (arg === name ? [args[i + 1]] : []));
if (args[0] === 'sprt-check') {
  const files = all('--block');
  if (all('--block-pairs')[0] !== '5') process.exit(2);
  files.forEach((file, block) => {
    const pairs = fs.readFileSync(file, 'utf8').trim().split('\n').map((line) => JSON.parse(line).pair).sort((a, b) => a - b);
    const wanted = [0, 1, 2, 3, 4].flatMap((pair) => [5 * block + pair, 5 * block + pair]);
    if (String(pairs) !== String(wanted)) {
      console.log(`${file} holds the pairs ${pairs}`);
      process.exit(2);
    }
  });
  console.log(`SPRT: LLR 1.00 after ${5 * files.length} pairs, rounds of ${all('--round-blocks')[0]} blocks`);
  const accepted = files.length >= Number(process.env.TOY_ACCEPT);
  console.log(accepted ? 'Verdict: ACCEPTED' : 'NO VERDICT YET');
  process.exit(accepted ? 0 : 4);
}
if (!args.includes('--pairs-from-stdin')) {
  console.log(`${args.join(' ')}\nsmoke test played`);
  process.exit(fs.existsSync(`${__dirname}/smoke-fails`) ? 1 : 0);
}
const out = all('--out')[0];
fs.writeFileSync(out, '');
const queue = [];
let ended = false;
require('node:readline').createInterface({ input: process.stdin })
  .on('line', (line) => {
    const [first, pairs] = line.split(' ').map(Number);
    for (let pair = first; pair < first + pairs; pair++) queue.push(pair);
  })
  .on('close', () => (ended = true));
const timer = setInterval(() => {
  if (queue.length === 0) {
    if (ended) clearInterval(timer);
    return;
  }
  const pair = queue.shift();
  for (const swapped of [false, true]) fs.appendFileSync(out, `${JSON.stringify({ pair, swapped, by: process.env.RUNNER })}\n`);
}, Number(process.env.TOY_MS));
ARENA
run calibrate toy "$candidate" 2
expect "calibrate: status" "$status" 0
expect "calibrate: the line" "$(cat "$work/calibration.txt")" "  runner 2: greedy workload at 100.00 units a millisecond, 2 games at a time (CodinGame 50): time scale 0.500, tolerance 5 ms"
contains "calibrate: the arena's options" "$(cat "$work/options")" "--seed $(seed_of toy-v002) --time-scale 0.500 --time-tolerance-ms 5"
run smoke toy "$candidate" "$baseline"
expect "smoke: status" "$status" 0
expect "smoke: passed" "$(cat "$work/smoke-status")" 0
contains "smoke: the head" "$(cat "$work/head.txt")" "Candidate: toy-v002. Baseline: toy-v001."
contains "smoke: the opponent" "$(cat "$work/head.txt")" "--bot random=$work/bin/toy-random --pairs 4"
expect "smoke: no result yet" "$(ls "$result" 2>/dev/null)" ""

# ---- a test over runners ----
node_status() { # node_status <mode>: scripts/sprt-queue.cjs in the stand-in repository
  timeout 40 node "$repo/scripts/sprt-queue.cjs" "$1"
}
export GAME=toy CANDIDATE="$candidate" BASELINE="$baseline" CANDIDATE_NAME=toy-v002 BASELINE_NAME=toy-v001
export BLOCKS=80 BLOCK_PAIRS=5 CHECK_PAIRS=20 POLL_MS=5 SETTLE_MS=0 POLL_SECONDS=0.05 LOOK_SECONDS=0.05 RETRY_SECONDS=0.01
export TOY_ACCEPT=12 TOY_MS=2
fresh() { # fresh <name>: no artifact, no block and no result yet
  store="$tmp_dir/store-$1"
  export DRY_DIR="$store"
  rm -rf "$store" "$result" "$work/blocks" "$work/calibrations"
  mkdir -p "$store"
}
player() { # player <runner> <ms a pair>: one runner with a folder of its own
  local dir="$tmp_dir/runner-$1"
  rm -rf "$dir"
  mkdir -p "$dir"
  cp -r "$work/bin" "$work/options" "$dir/"
  echo "  runner $1: calibrated" >"$dir/calibration.txt"
  RUNNER="$1" TOY_MS="$2" SPRT_WORK="$dir" node_status play >"$tmp_dir/player-$1.log" 2>&1
}
coordinator() { # coordinator: sets status and output
  status=0
  output="$(node_status coordinate 2>&1)" || status=$?
}
verdict() { cat "$store/sprt-verdict-toy-1-1/status" 2>/dev/null || echo none; }
report() { cat "$store/sprt-verdict-toy-1-1/report.txt" 2>/dev/null || true; }

# Three runners, one 15 times slower than the others: the verdict comes from
# whole rounds of the lowest blocks, and stops them all.
fresh shared
# Far more blocks than the runners can play before the verdict.
export BLOCKS=4000
pids=()
for runner in "0 2" "1 2" "2 30"; do
  # shellcheck disable=SC2086
  player $runner &
  pids+=("$!")
done
coordinator
expect "shared: the coordinator's status" "$status" 0
expect "shared: accepted" "$(verdict)" 0
for runner in 0 1 2; do
  status=0
  wait "${pids[$runner]}" || status=$?
  expect "shared: runner $runner's status" "$status" 0
  contains "shared: runner $runner stops" "$(cat "$tmp_dir/player-$runner.log")" "and the verdict is in"
done
contains "shared: the report's head" "$(report)" "Candidate: toy-v002. Baseline: toy-v001."
contains "shared: the calibrations" "$(report)" "  runner 0: calibrated
  runner 1: calibrated"
contains "shared: the verdict" "$(report)" "Verdict: ACCEPTED"
contains "shared: rounds of 4 blocks" "$(report)" "rounds of 4 blocks"
expect "shared: origin" "$(cat "$store/sprt-verdict-toy-1-1/origin")" "5-1"
checks=$((checks + 1))
if grep -vE '^[0-9]+ pairs: sprt-check exit [04]\. |^Result: status 0\.$' <<<"$output" | grep -q .; then
  fail "shared: the coordinator met errors: $output"
fi
expect "shared: checks come after whole rounds" "$(sed -n 's/ pairs: sprt-check.*//p' <<<"$output" | awk '$1 % 20 || $1 <= last { print "bad" } { last = $1 }')" ""

# With no verdict, the runners play every block once and end by themselves, and
# the coordinator checks all of them.
fresh whole
export BLOCKS=16 TOY_ACCEPT=16
player 0 2 &
pids=("$!")
player 1 2 &
pids+=("$!")
coordinator
expect "whole: accepted at the last block" "$status $(verdict)" "0 0"
for pid in "${pids[@]}"; do
  status=0
  wait "$pid" || status=$?
  expect "whole: a runner's status" "$status" 0
done
contains "whole: every pair" "$(report)" "after 80 pairs"
export BLOCKS=80 TOY_ACCEPT=12

# ---- which copy of a block counts ----
artifact() { # artifact <name> <time>: puts the files of $tmp_dir/new into the store
  rm -rf "$store/hidden-new"
  cp -r "$tmp_dir/new" "$store/hidden-new"
  echo "$2" >"$store/hidden-new/.at"
  mv "$store/hidden-new" "$store/$1"
}
claimed() { # claimed <block> <runner> <time>
  rm -rf "$tmp_dir/new"
  mkdir "$tmp_dir/new"
  artifact "sprt-claim-toy-1-$1-$2" "$3"
}
handed_in() { # handed_in <block> <runner>
  rm -rf "$tmp_dir/new"
  mkdir "$tmp_dir/new"
  echo "  runner $2: calibrated" >"$tmp_dir/new/calibration.txt"
  jq -cn --argjson first $((5 * $1)) --arg by "$2" 'range(5) as $pair | (false, true) as $swapped | {pair: ($first + $pair), swapped: $swapped, by: $by}' >"$tmp_dir/new/$1.jsonl"
  artifact "sprt-games-toy-1-$1-$2-1" 900
}
fresh copies
export TOY_ACCEPT=4
# Block 0: runner 2 claimed it first. Block 1: at the same time, so the lower
# number counts. Blocks 2 and 3: one runner each.
claimed 0 1 101; claimed 0 2 100; claimed 1 1 200; claimed 1 0 200; claimed 2 1 300; claimed 3 2 300
handed_in 0 1; handed_in 0 2; handed_in 1 0; handed_in 1 1; handed_in 2 1; handed_in 3 2
# Artifacts of another game or attempt are left alone.
cp -r "$store/sprt-games-toy-1-2-1-1" "$store/sprt-games-toy-2-2-9-1"
cp -r "$store/sprt-games-toy-1-2-1-1" "$store/sprt-games-toyish-1-2-9-1"
coordinator
expect "copies: verdict" "$status $(verdict)" "0 0"
expect "copies: who counts" "$(for block in 0 1 2 3; do head -n 1 "$work/blocks/$block.jsonl" | jq -r .by; done | tr '\n' ' ')" "2 0 1 2 "

# ---- what fails ----
# A block whose first claim was never handed in: an error, not a verdict, even
# when another runner's copy and later blocks are there.
fresh missing
export STALL_SECONDS=1
claimed 0 0 100; claimed 1 1 100; claimed 1 2 101; claimed 2 0 100; claimed 3 0 100
handed_in 0 0; handed_in 1 2; handed_in 2 0; handed_in 3 0
coordinator
expect "missing: status" "$status $(verdict)" "0 2"
contains "missing: the report" "$(report)" "error: block 1 never came: the runner that claimed it failed (0 pairs counted)."
# No runner at all.
fresh nobody
START_SECONDS=1 coordinator
expect "nobody: status" "$status $(verdict)" "0 2"
contains "nobody: the report" "$(report)" "no runner claimed a block"
# A check that fails is an error too.
fresh bad
claimed 0 0 100; claimed 1 0 100; claimed 2 0 100; claimed 3 0 100
handed_in 0 0; handed_in 1 0; handed_in 2 0; handed_in 3 0
cp "$store/sprt-games-toy-1-0-0-1/0.jsonl" "$store/sprt-games-toy-1-3-0-1/3.jsonl"
coordinator
expect "bad block: status" "$status $(verdict)" "0 2"
contains "bad block: the report" "$(report)" "the check of 4 blocks failed (status 2)"
unset STALL_SECONDS
# A list that is full may hide blocks: an error at once, for the coordinator and
# for the runners.
fresh full
claimed 0 0 100; claimed 1 0 100
LISTED=2 coordinator
expect "full list: status" "$status $(verdict)" "0 2"
contains "full list: the report" "$(report)" "GitHub lists no more than that"
status=0
LISTED=2 player 0 1 || status=$?
expect "full list: the runner's status" "$status" 1
contains "full list: the runner" "$(cat "$tmp_dir/player-0.log")" "no more claims: this run has 2 artifacts or more"
# A request that is never answered is given up, and the list asked for again.
fresh silent
claimed 0 0 100; claimed 1 0 100; claimed 2 0 100; claimed 3 0 100
handed_in 0 0; handed_in 1 0; handed_in 2 0; handed_in 3 0
touch "$store/silent"
REQUEST_SECONDS=0.2 coordinator
expect "silent request: verdict" "$status $(verdict)" "0 0"
contains "silent request" "$output" "could not be listed (try 1 of 3): no answer in 0.2 seconds"
# Node ends with 0 when it has nothing left to wait for: not here.
status=0
output="$(node -e 'require(process.argv[1]).guarded(() => new Promise(() => {}))()' "$repo/scripts/lib/pair-queue.cjs" 2>&1)" || status=$?
expect "work that never ends" "$status" 1
status=0
output="$(node -e 'require(process.argv[1]).guarded(async () => {})()' "$repo/scripts/lib/pair-queue.cjs" 2>&1)" || status=$?
expect "work that is done" "$status" 0
# The verdict step: only an accepted result ends well.
for result_status in 0 1 2; do
  mkdir -p "$result"
  echo "$result_status" >"$result/status"
  run verdict
  expect "verdict step, result $result_status" "$status" "$result_status"
done
: >"$result/status"
run verdict
expect "verdict step, empty result" "$status" 2
rm -r "$result"
run verdict
expect "verdict step, no result" "$status" 2
contains "verdict step, no result" "$output" "::error title=SPRT::the test ended without a verdict"
# A failed smoke test is the result, without a look at the blocks.
fresh smoke
touch "$work/bin/smoke-fails"
run smoke toy "$candidate" "$baseline"
expect "failed smoke test: status" "$status" 0
expect "failed smoke test: result" "$(cat "$result/status")" 1
coordinator
expect "failed smoke test: verdict" "$status $(verdict)" "0 1"
contains "failed smoke test: the report" "$(report)" "Verdict: SMOKE TEST FAILED"
checks=$((checks + 1))
if [[ "$(report)" == *"SPRT against"* ]]; then fail "failed smoke test: the report speaks of an SPRT"; fi
# A verdict that is not taken at first is handed in again.
fresh verdict
echo 1 >"$store/refuse"
run smoke toy "$candidate" "$baseline"
coordinator
expect "the verdict, handed in again" "$status $(cat "$store/sprt-verdict-toy-1-2/status")" "0 1"
player 0 2
contains "a runner that comes after the verdict plays nothing" "$(cat "$tmp_dir/player-0.log")" "played 0 pairs, and the verdict is in"
# A smoke test that could not run is an error, and stops the runners as well.
fresh crash
rm "$work/bin/smoke-fails" "$work/smoke-status" "$work/head.txt"
coordinator
expect "crashed smoke test: verdict" "$status $(verdict)" "0 2"
contains "crashed smoke test: the report" "$(report)" "the smoke test could not run"

# A block that is not taken at first is handed in again; three times is a
# failure, and so is a claim that gets no answer.
fresh again
export BLOCKS=4
echo 2 >"$store/refuse"
status=0
player 0 1 || status=$?
expect "handed in again: status" "$status" 0
expect "handed in again: blocks" "$(find "$store" -maxdepth 1 -name 'sprt-games-*' -printf '%f\n' | cut -d- -f5 | sort -n | tr '\n' ' ')" "0 1 2 3 "
fresh lost
echo 9999 >"$store/refuse"
status=0
player 0 1 || status=$?
expect "never handed in: status" "$status" 1
contains "never handed in" "$(cat "$tmp_dir/player-0.log")" "is lost: refused, for the test"
fresh unclaimed
touch "$store/broken"
status=0
player 0 1 || status=$?
expect "no claim: status" "$status" 1
contains "no claim" "$(cat "$tmp_dir/player-0.log")" "no more claims: no answer, for the test"
# A claim that fails twice is asked for again, and one whose answer is lost
# holds: every block is played, once.
for case in "broken 2 could not claim block" "unheard 1 played 20 pairs."; do
  read -r file count said <<<"$case"
  fresh "$file"
  echo "$count" >"$store/$file"
  status=0
  player 0 1 || status=$?
  expect "$file claims: status" "$status" 0
  contains "$file claims: the log" "$(cat "$tmp_dir/player-0.log")" "$said"
  expect "$file claims: blocks" "$(find "$store" -maxdepth 1 -name 'sprt-games-*' -printf '%f\n' | cut -d- -f5 | sort -n | tr '\n' ' ')" "0 1 2 3 "
done
# An arena that finishes no game is stopped.
fresh hung
status=0
HUNG_SECONDS=0.3 player 0 60000 || status=$?
expect "hung arena: status" "$status" 1
contains "hung arena" "$(cat "$tmp_dir/player-0.log")" "the arena finished no game"

# ---- the workflow ----
workflow="$repo_root/.github/workflows/sprt-parallel.yml"
# The artifacts are named after the attempt: every job after the first refuses
# a partial re-run.
# The job must fail without a verdict, whatever happened before.
contains "the workflow always asks for the verdict" "$(cat "$workflow")" "        if: \${{ !cancelled() }}
        run: scripts/sprt-blocks.sh verdict"
expect "the workflow refuses partial re-runs" "$(grep -c 'name: Refuse a partial re-run' "$workflow")" 2

if ((failures > 0)); then
  echo "FAIL sprt-blocks: $failures of $checks checks failed" >&2
  exit 1
fi
echo "ok   sprt-blocks: $checks checks"
