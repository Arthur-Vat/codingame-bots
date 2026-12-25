#!/usr/bin/env bash
# Tests scripts/screen.sh and scripts/screen-queue.cjs without a build: the
# validation of the dispatch inputs by `plan` (names, refs, baseline, pairs,
# runners, seed, limits) and its blocks, in a stand-in repository with branches
# and a tag; runners sharing the blocks, with a stand-in arena and files for
# the claims; and the table of `summary`. For a run that grows (`auto`): its
# plan, runners that stop at their time, `recount` and the workflow's shape.
# Needs git, jq and node.
# Usage: scripts/tests/screen-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset GITHUB_OUTPUT GITHUB_STEP_SUMMARY GITHUB_RUN_ID EXPERIMENT ARENA
export SETTLE_MS=0
unset GAME BOT VARIANTS BASELINE PAIRS RUNNERS SEED RUNS_ON BLOCKS FREE STINT_SECONDS CLAIM_SECONDS WAVE LEFT SCOUT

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
mkdir -p "$repo/scripts/lib" "$repo/games/toy/bots/plan" "$repo/games/toy/releases" "$repo/games/other/bots/x"
cp "$repo_root/scripts/screen.sh" "$repo_root/scripts/machines.sh" "$repo/scripts/"
cp "$repo_root/scripts/lib/evaluation.sh" "$repo/scripts/lib/"
printf 'SEED=7\nTIME_SCALE=1\n' >"$repo/games/toy/evaluation.env"
touch "$repo/games/other/evaluation.env" "$repo/games/other/bots/x/Cargo.toml"
printf '[package]\nname = "toy-plan"\n' >"$repo/games/toy/bots/plan/Cargo.toml"
touch "$repo/games/toy/releases/toy-v001.rs" "$repo/games/toy/releases/toy-v002.rs"
git_in() { git -C "$repo" -c user.name=t -c user.email=t@example.com "$@"; }
git_in init -q
git_in add -A
git_in commit -q -m first
first="$(git_in rev-parse HEAD)"
# A branch without the bot, one with a slash in its name, and a tag.
git_in checkout -q -b nobot
git_in rm -q -r games/toy/bots
git_in commit -q -m "no bot"
nobot="$(git_in rev-parse HEAD)"
git_in checkout -q -b claude/work "$first"
git_in commit -q --allow-empty -m work
work="$(git_in rev-parse HEAD)"
git_in tag v1 "$first"
git_in update-ref refs/remotes/origin/remote-only "$work"
git_in checkout -q -b main-line "$first"

run() { # run <variants> [KEY=value]...: plan with defaults; sets output, status
  local variants="$1"
  shift
  status=0
  output="$(
    cd "$repo"
    env GAME=toy BOT=plan VARIANTS="$variants" BASELINE= PAIRS=400 RUNNERS= SEED= "$@" \
      scripts/screen.sh plan 2>&1
  )" || status=$?
}
bad() { # bad <description> <needle> <variants> [KEY=value]...
  local description="$1" needle="$2"
  shift 2
  run "$@"
  expect "$description: status" "$status" 1
  contains "$description" "$output" "::error title=Screening::"
  contains "$description" "$output" "$needle"
}

plan_value() { sed -n "s/^$1=//p" <<<"$output"; } # plan_value <name>

# ---- a good input ----
run "a=$first b=claude/work c=v1 d=remote-only" RUNNERS=8 PAIRS=800
expect "good: status" "$status" 0
variants="$(plan_value variants)"
expect "good: variants" "$variants" "[{\"variant\":\"a\",\"sha\":\"$first\"},{\"variant\":\"b\",\"sha\":\"$work\"},{\"variant\":\"c\",\"sha\":\"$first\"},{\"variant\":\"d\",\"sha\":\"$work\"}]"
expect "good: runners" "$(plan_value runners)" "[0,1,2,3,4,5,6,7]"
expect "good: machines" "$(plan_value runs_on)" "ubuntu-latest"
contains "good" "$output" "baseline=games/toy/releases/toy-v002.rs"
contains "good" "$output" "baseline_name=toy-v002"
contains "good" "$output" "seed=7"
contains "good" "$output" "pairs=800"
expect "good: whole games" "$(sed -n 's/^arena=//p' <<<"$output")" ""
run "short=${first:0:7}" BASELINE=toy-v001 SEED=00012
expect "short sha: status" "$status" 0
contains "short sha" "$output" "\"sha\":\"$first\""
contains "named baseline" "$output" "baseline=games/toy/releases/toy-v001.rs"
contains "seed without leading zeros" "$output" "seed=12"
run "$(printf 'a=%s\nb=%s' "$first" "$work")" SEED=18446744073709551615
expect "variants on two lines, the largest seed" "$status" 0

# ---- the blocks: every pair once, in order, large ones first ----
blocks_ok() { # blocks_ok <pairs>: checks the plan's blocks
  jq -e --argjson pairs "$1" '
    (reduce .[] as [$first, $size] (0; if . == $first and $size > 0 then . + $size else -1 end)) == $pairs
    and ([.[][1]] | . == (sort | reverse))' <<<"$(plan_value blocks)" >/dev/null
}
for case in "2 1" "2 2" "3 1" "400 1" "401 2" "1000 14" "8000 8" "7999 14"; do
  run "a=$first" PAIRS="${case% *}" RUNNERS="${case#* }"
  expect "blocks of $case: status" "$status" 0
  checks=$((checks + 1))
  blocks_ok "${case% *}" || fail "blocks of $case: $(plan_value blocks)"
done
run "a=$first" PAIRS=8000 RUNNERS=14
expect "blocks: the first" "$(jq -c '.[0]' <<<"$(plan_value blocks)")" "[0,285]"
expect "blocks: the smallest but the last" "$(jq -c '.[-2][1]' <<<"$(plan_value blocks)")" 5
checks=$((checks + 1))
(($(jq length <<<"$(plan_value blocks)") < 200)) || fail "blocks: too many claims"
# Two variants share the runners: each one's blocks are cut for half of them.
run "a=$first b=$work" PAIRS=7000 RUNNERS=14
expect "blocks of two variants" "$(jq -c '.[0]' <<<"$(plan_value blocks)")" "[0,500]"

# ---- a run that grows: the plan ----
run "a=$first" PAIRS=8000 RUNNERS=auto FREE=0
expect "auto, none free: status" "$status" 1
contains "auto, none free" "$output" "::error title=Screening::no machine is free"
for case in "1 []" "5 [1,2,3,4]" "16 [1,2,3,4,5,6,7,8,9,10,11,12,13]"; do
  run "a=$first" PAIRS=8000 RUNNERS=auto FREE="${case%% *}"
  expect "auto, ${case%% *} free: status" "$status" 0
  expect "auto, ${case%% *} free: joiners" "$(plan_value runners)" "${case#* }"
  expect "auto, ${case%% *} free: scout" "$(plan_value scout)" 0
done
expect "auto: blocks of at most 50 pairs" "$(jq '[.[][1]] | max' <<<"$(plan_value blocks)")" 50
checks=$((checks + 1))
blocks_ok 8000 || fail "auto: blocks $(plan_value blocks)"
# However many are free, the same blocks; no limit of pairs a runner.
auto_blocks="$(plan_value blocks)"
run "a=$first" PAIRS=8000 RUNNERS=auto FREE=1
expect "auto: blocks whatever is free" "$(plan_value blocks)" "$auto_blocks"
run "a=$first b=$work" PAIRS=8000 RUNNERS=auto FREE=2
expect "auto, 16000 pairs on 2 runners: status" "$status" 0
bad "auto, too many claims" "more than 800 blocks" "a=$first b=$first c=$first d=$first e=$first" PAIRS=8000 RUNNERS=auto FREE=14
bad "auto, above 16000 pairs" "at most 16000 pairs in all" "a=$first b=$work c=v1" PAIRS=5334 RUNNERS=auto FREE=14
bad "auto without the count" "FREE must be" "a=$first" RUNNERS=auto
bad "auto, a bad count" "FREE must be" "a=$first" RUNNERS=auto FREE=x
bad "another word" "runners must be" "a=$first" RUNNERS=AUTO FREE=3
# Other values: the same lines as before, whatever FREE says, and no scout.
run "a=$first b=$work" PAIRS=40 RUNNERS=3 FREE=1
expect "not auto: the plan's output" "$output" "variants=[{\"variant\":\"a\",\"sha\":\"$first\"},{\"variant\":\"b\",\"sha\":\"$work\"}]
runners=[0,1,2]
blocks=[[0,10],[10,7],[17,5],[22,5],[27,5],[32,5],[37,3]]
game=toy
bot=plan
baseline=games/toy/releases/toy-v002.rs
baseline_name=toy-v002
pairs=40
seed=7
arena=
runs_on=ubuntu-latest"

# ---- the runners by default, and the machines ----
run "a=$first" PAIRS=250
expect "250 pairs" "$(plan_value runners)" "[0]"
run "a=$first b=$work" PAIRS=400
expect "2 x 400 pairs" "$(plan_value runners | jq length)" 4
run "a=$first" PAIRS=8000
expect "8000 pairs" "$(plan_value runners | jq length)" 14
run "a=$first" RUNS_ON=ubuntu-24.04-arm
expect "the machines asked for" "$(plan_value runs_on)" "ubuntu-24.04-arm"
bad "unknown machines" "runs_on must be" "a=$first" RUNS_ON=self-hosted
out_file="$tmp_dir/output"
(
  cd "$repo"
  GITHUB_OUTPUT="$out_file" GAME=toy BOT=plan VARIANTS="a=$first" BASELINE="" PAIRS=10 RUNNERS=1 SEED="" scripts/screen.sh plan >/dev/null
)
contains "GITHUB_OUTPUT" "$(cat "$out_file")" "baseline_name=toy-v002"

# ---- the seed (ADR 0066) ----
seed_out() { # seed_out <env assignment>...: the seed the plan emits
  : >"$out_file"
  (
    cd "$repo"
    env GITHUB_OUTPUT="$out_file" GAME=toy BOT=plan VARIANTS="a=$first" BASELINE="" PAIRS=10 RUNNERS=1 "$@" scripts/screen.sh plan >/dev/null
  )
  sed -n 's/^seed=//p' "$out_file"
}
expect "empty seed, run id" "$(seed_out SEED= GITHUB_RUN_ID=123456)" 123456
expect "empty seed, no run id" "$(seed_out SEED= GITHUB_RUN_ID=)" 7
expect "empty seed, bad run id" "$(seed_out SEED= GITHUB_RUN_ID=abc)" 7
expect "explicit seed wins" "$(seed_out SEED=99 GITHUB_RUN_ID=123456)" 99

# ---- bad inputs ----
bad "unknown arena" "arena must be empty or early" "a=$first" ARENA=late
bad "no early arena" "has no early arena" "a=$first" ARENA=early
mkdir -p "$repo/games/toy/arena/src/bin"
touch "$repo/games/toy/arena/src/bin/toy-arena-early.rs"
run "a=$first" ARENA=early
expect "early arena: status" "$status" 0
expect "early arena: output" "$(sed -n 's/^arena=//p' <<<"$output")" "early"
rm -r "$repo/games/toy/arena"
bad "bad name" "variant name" "-a=$first"
bad "name with a dot" "variant name" "x.y=$first"
bad "name with a slash" "variant name" "a/b=$first"
bad "name too long" "variant name" "$(printf 'n%.0s' {1..41})=$first"
bad "no equal sign" "not NAME=REF" "$first"
bad "the arena's name" "is the name of a tool" "arena=$first"
bad "the calibration bot's name" "is the name of a tool" "calibration=$first"
bad "duplicate names" "used twice" "a=$first a=$work"
bad "name of the baseline" "baseline's name" "toy-v002=$first"
bad "no variant" "1 to 8 variants" ""
bad "nine variants" "1 to 8 variants" "a=$first b=$first c=$first d=$first e=$first f=$first g=$first h=$first i=$first"
bad "pairs too few" "pairs must be" "a=$first" PAIRS=1
bad "pairs too many" "pairs must be" "a=$first" PAIRS=8001
bad "too many pairs a runner" "too many for 1 runners" "a=$first" PAIRS=2000 RUNNERS=1
bad "too many pairs in all" "too many for 14 runners" "a=$first b=$first c=$first" PAIRS=8000
bad "pairs not a number" "pairs must be" "a=$first" PAIRS=4e2
bad "no runner" "runners must be" "a=$first" RUNNERS=0
bad "15 runners" "runners must be" "a=$first" RUNNERS=15
bad "runners with a sign" "runners must be" "a=$first" RUNNERS=+2
bad "seed not a number" "seed must be" "a=$first" SEED=-1
bad "seed too large" "seed must be" "a=$first" SEED=18446744073709551616
bad "seed too long" "seed must be" "a=$first" SEED=123456789012345678901
bad "unknown baseline" "does not exist" "a=$first" BASELINE=toy-v009
bad "baseline with a path" "release name" "a=$first" BASELINE=../toy-v001
bad "unknown ref" "not a commit, a branch or a tag" "a=nosuchbranch"
bad "unknown hex ref" "not a commit, a branch or a tag" "a=deadbeefdeadbeef"
bad "ref with dots" "not a commit, a branch or a tag" "a=main..work"
bad "ref starting with a dash" "not a commit, a branch or a tag" "a=--upload-pack=x"
bad "ref without the bot" "does not exist at ref" "a=$nobot"
bad "unknown game" "evaluation.env" "a=$first" GAME=nope
bad "game with a slash" "game must be" "a=$first" GAME=../toy
bad "unknown bot" "does not exist" "a=$first" BOT=nope
bad "bot with a slash" "bot must be" "a=$first" BOT=../plan
# Text with a line break cannot start another workflow command.
run "a=$first
::set-output name=x::y" RUNNERS=1
expect "line break: status" "$status" 1
checks=$((checks + 1))
if grep -q '^::set-output' <<<"$output"; then fail "line break: a workflow command got through"; fi
status=0
output="$(cd "$repo" && env GAME=toy BOT=plan VARIANTS="a=$first" BASELINE=$'toy-v001\n::warning::x' PAIRS=10 RUNNERS=1 SEED= scripts/screen.sh plan 2>&1)" || status=$?
expect "baseline with a line break" "$status" 1
checks=$((checks + 1))
if grep -q '^::warning::x' <<<"$output"; then fail "baseline with a line break: a workflow command got through"; fi

# ---- usage ----
status=0
(cd "$repo" && scripts/screen.sh nothing >/dev/null 2>&1) || status=$?
expect "unknown mode" "$status" 2
status=0
(cd "$repo" && scripts/screen.sh bundle toy >/dev/null 2>&1) || status=$?
expect "bundle without arguments" "$status" 2

# The experiment's name is checked by plan, before any game is played.
run "a=$first" EXPERIMENT=E131
expect "plan: experiment" "$status" 0
run "a=$first" EXPERIMENT='E1; rm'
expect "plan: bad experiment name" "$status" 1
contains "plan: bad experiment name" "$output" "bad experiment name"

# ---- a stand-in arena for the summary ----
mkdir -p "$repo/target/screen/bin" "$tmp_dir/results"
cat >"$repo/target/screen/bin/arena" <<'ARENA'
#!/usr/bin/env bash
# Stand-in: `sum FILE...` prints a summary of as many games as the lines.
[[ $1 == sum ]] || exit 2
shift
games="$(cat "$@" | wc -l)"
echo "a vs toy-v002: $games games, $((games / 2)) complete pairs"
echo "  a: 12 wins, 0 draws, 8 losses (score 60.0%)"
echo "  Elo of a over toy-v002: +30.2 [-5.0, +65.4] (95%, from pairs)"
echo "  pairs by a's points (0, 1/2, 1, 3/2, 2): [1, 2, 3, 2, 2]"
echo "  a faults: 1 timeouts, 0 crashes, 0 invalid answers"
echo "  toy-v002 faults: 0 timeouts, 0 crashes, 0 invalid answers"
echo "  slowest answer: a 48.5 ms, toy-v002 40.0 ms"
echo "$(cat "$@" | sort -u | wc -l) different games"
echo "copies of runner 2: $(cat "$@" | grep -c '"from":2')"
ARENA

# ---- runners sharing the blocks ----
# The stand-in arena plays a pair of its standard input every $TOY_MS and
# writes its two games; `die-NAME` in its folder makes it fail on NAME.
share="$tmp_dir/share"
mkdir -p "$share/bin"
echo "--seed 7 --time-scale 1" >"$share/options"
cat >"$share/bin/arena" <<'ARENA'
#!/usr/bin/env node
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const out = args[args.indexOf('--out') + 1];
const name = args[args.indexOf('--bot') + 1].split('=')[0];
fs.writeFileSync(out, '');
if (fs.existsSync(path.join(__dirname, `die-${name}`))) process.exit(2);
const queue = [];
let ended = false;
require('node:readline').createInterface({ input: process.stdin })
  .on('line', (line) => {
    const [first, count] = line.split(' ').map(Number);
    for (let i = 0; i < count; i++) queue.push(first + i);
  })
  .on('close', () => (ended = true));
const play = () => {
  if (queue.length > 0) {
    const pair = queue.shift();
    fs.appendFileSync(out, `{"pair":${pair},"swapped":false}\n{"pair":${pair},"swapped":true}\n`);
  } else if (ended) {
    console.log(`${name} done with ${args.slice(1, 5).join(' ')}`);
    console.log(`tokens: ${Object.values(process.env).filter((value) => /^secret\d$/.test(value)).length}`);
    process.exit(0);
  }
  setTimeout(play, Number(process.env.TOY_MS));
};
play();
ARENA
chmod +x "$share/bin/arena"
queue() { # queue <runner> <ms a pair>: one runner, in the background
  RUNNER="$1" TOY_MS="$2" VARIANTS="$variants" BLOCKS="$blocks" BASELINE_NAME=toy-v002 RUN_ATTEMPT=1 \
    SCREEN_WORK="$share" DRY_DIR="$claims" DRY_DELAY="${delay:-0}" POLL_MS=5 \
    timeout 30 node "$repo_root/scripts/screen-queue.cjs" >"$tmp_dir/queue-$1.log" 2>&1
}
fresh() { # fresh <claims folder>: no claim and no result yet
  claims="$tmp_dir/$1"
  rm -rf "$claims" "$share/results"
  mkdir -p "$claims"
}
played() { # played <variant>: its pairs, each as often as it was played
  cat "$share/results/$1"-*.jsonl | jq -r 'select(.swapped) | .pair' | sort -n
}
# Every pair is played, some twice (how many depends on the machine's load:
# two claims at the same moment), and the summary counts each of them once.
all_played() { # all_played <description>
  local name
  for name in a b; do
    expect "$1: every pair of $name" "$(played "$name" | uniq | tr '\n' ' ')" "$(seq 0 299 | tr '\n' ' ')"
  done
  status=0
  output="$(cd "$repo" && VARIANTS="$variants" RUNNERS=6 PAIRS=300 SEED=7 scripts/screen.sh summary toy "$share/results" 2>&1)" || status=$?
  expect "$1: the summary's status" "$status" 0
  expect "$1: 300 pairs counted, twice" "$(grep -c '| 300 of 300 |' <<<"$output")" 2
  expect "$1: 600 different games, twice" "$(grep -c '^600 different games$' <<<"$output")" 2
}
run "a=$first b=$work" PAIRS=300 RUNNERS=3
variants="$(plan_value variants)"
blocks="$(plan_value blocks)"

# Which block a runner asks for: one of about the largest size, by its rank.
asks() { # asks <free block numbers> <block sizes>: what ranks 0 to 3 ask for
  node -e '
    const { nextBlock } = require(process.argv[1]);
    const free = JSON.parse(process.argv[2]);
    const blocks = JSON.parse(process.argv[3]).map((size) => [0, size]);
    console.log([0, 1, 2, 3].map((rank) => nextBlock(free, blocks, rank)).join(" "));
  ' "$repo_root/scripts/screen-queue.cjs" "$1" "$2"
}
expect "next block: spread over the large ones" "$(asks '[0,1,2,3]' '[100,90,75,74]')" "0 1 2 0"
expect "next block: a large one left behind goes first" "$(asks '[1,5,6,7]' '[100,90,80,70,60,50,50,50]')" "1 1 1 1"
expect "next block: spread over the small ones" "$(asks '[4,5,6,7]' '[9,8,7,6,5,5,5,5]')" "4 5 6 7"
expect "next block: the last one" "$(asks '[7]' '[9,8,7,6,5,5,5,5]')" "7 7 7 7"

# Three runners, one 10 times slower than the others.
fresh shared
pids=()
for runner in "0 2" "1 2" "2 20"; do
  # shellcheck disable=SC2086
  queue $runner &
  pids+=("$!")
done
for pid in "${pids[@]}"; do
  status=0
  wait "$pid" || status=$?
  expect "shared: a runner's status" "$status" 0
done
all_played "shared"
contains "shared: the arena's report is kept" "$(cat "$share/results/a-0.txt")" "a done with --seed 7 --time-scale 1"
count_of() { cat "$share/results/"*-"$1".jsonl | jq -r 'select(.swapped) | .pair' | wc -l; }
checks=$((checks + 1))
if (($(count_of 2) * 2 >= $(count_of 0))); then
  fail "shared: the slow runner played $(count_of 2) pairs, a fast one $(count_of 0)"
fi

# Another runner's claim of the same block shows while ours is being made: the
# one created first keeps the block, at the same time the lower-numbered one.
rival() { # rival <description> <our runner> <rival> <its time> <pairs we play>
  fresh rival
  [[ -z ${behind:-} ]] || touch "$claims/behind"
  local variants='[{"variant":"a"}]' blocks='[[0,5],[5,3]]' delay=400 pid now
  queue "$2" 1 &
  pid=$!
  for _ in {1..500}; do
    [[ ! -s $claims/hidden-screen-claim-1-0-0-$2/.at ]] || break
    sleep 0.01
  done
  now="$(cat "$claims/hidden-screen-claim-1-0-0-$2/.at")"
  mkdir "$claims/hidden-rival"
  echo "$((now + $4))" >"$claims/hidden-rival/.at"
  if [[ -n ${after:-} ]]; then
    until [[ -d $claims/screen-claim-1-0-0-$2 ]]; do sleep 0.01; done
  fi
  mv "$claims/hidden-rival" "$claims/screen-claim-1-0-0-$3"
  status=0
  wait "$pid" || status=$?
  expect "$1: status" "$status" 0
  expect "$1" "$(played a | tr '\n' ' ')" "$5"
  # A claim that lost is deleted, and one that holds stays.
  expect "$1: our claim" "$(find "$claims" -name "screen-claim-1-0-0-$2" | wc -l)" "$([[ $5 == 0* ]] && echo 1 || echo 0)"
}
rival "an earlier claim" 0 1 -1000 "5 6 7 "
rival "a later claim" 0 1 1000 "0 1 2 3 4 5 6 7 "
rival "at the same time, higher" 0 1 0 "0 1 2 3 4 5 6 7 "
rival "at the same time, lower" 1 0 0 "5 6 7 "
# It may show a little after ours: the runner waits before it looks.
after=1 SETTLE_MS=1500 rival "an earlier claim that shows late" 0 1 -1000 "5 6 7 "
# A list may be behind, without our own claim: the runner lists again.
behind=1 rival "a list that is behind" 0 1 -1000 "5 6 7 "

# The list of the claims fails after ours is made: its block is played, and the
# runner goes on. The arena gets none of the action's tokens.
fresh mute
echo 3 >"$claims/mute"
export ACTIONS_RUNTIME_TOKEN=secret1 GITHUB_TOKEN=secret2
status=0
env 'INPUT_GITHUB-TOKEN=secret3' bash -c 'exec "$@"' _ env RUNNER=0 TOY_MS=1 VARIANTS='[{"variant":"a"}]' \
  BLOCKS='[[0,5],[5,3]]' BASELINE_NAME=toy-v002 RUN_ATTEMPT=1 SCREEN_WORK="$share" DRY_DIR="$claims" POLL_MS=5 \
  timeout 30 node "$repo_root/scripts/screen-queue.cjs" >"$tmp_dir/queue-0.log" 2>&1 || status=$?
unset ACTIONS_RUNTIME_TOKEN GITHUB_TOKEN
expect "no list after a claim: status" "$status" 0
contains "no list after a claim" "$(cat "$tmp_dir/queue-0.log")" "keeps its block without having read the claims: no list, for the test"
expect "no list after a claim: every pair" "$(played a | tr '\n' ' ')" "0 1 2 3 4 5 6 7 "
contains "the arena's environment" "$(cat "$share/results/a-0.txt")" "a done with"
contains "the arena's environment" "$(cat "$share/results/a-0.txt")" "tokens: 0"

# Claims that show late: a block can be played twice, but every pair is played.
fresh late
delay=40
pids=()
for runner in 0 1 2 3 4 5; do
  queue "$runner" 2 &
  pids+=("$!")
done
for pid in "${pids[@]}"; do
  status=0
  wait "$pid" || status=$?
  expect "late claims: a runner's status" "$status" 0
done
delay=0
all_played "late claims"

# A runner that starts when every block is taken has nothing to do.
status=0
queue 6 2 || status=$?
expect "late runner: status" "$status" 0
contains "late runner" "$(cat "$tmp_dir/queue-6.log")" "every block is taken"
checks=$((checks + 1))
if compgen -G "$share/results/*-6.jsonl" >/dev/null; then fail "late runner: it wrote results"; fi

# An arena that fails: its games are not kept, and the runner fails.
fresh dead
touch "$share/bin/die-a"
status=0
queue 0 1 || status=$?
expect "dead arena: status" "$status" 1
contains "dead arena" "$(cat "$tmp_dir/queue-0.log")" "the arena could not play a (status 2)"
checks=$((checks + 1))
if compgen -G "$share/results/a-0.*" >/dev/null; then fail "dead arena: something was kept"; fi
rm "$share/bin/die-a"

# A claim without an answer: the runner finishes its blocks, keeps them, and
# fails.
fresh unanswered
queue 0 5 &
pid=$!
for _ in {1..500}; do
  [[ ! -s $share/results/a-0.jsonl.part ]] || break
  sleep 0.02
done
touch "$claims/broken"
status=0
wait "$pid" || status=$?
expect "no answer: status" "$status" 1
contains "no answer" "$(cat "$tmp_dir/queue-0.log")" "no more claims: no answer, for the test"
claimed=0
while read -r block; do
  claimed=$((claimed + $(jq ".[$block][1]" <<<"$blocks")))
done < <(find "$claims" -name 'screen-claim-1-0-*' | sed 's/.*-0-\([0-9]*\)-0$/\1/')
expect "no answer: what was claimed is played and kept" "$(played a | wc -l)" "$claimed"

# ---- a scout stops at its time, and another runner finishes ----
fresh scout
run "a=$first b=$work" PAIRS=300 RUNNERS=auto FREE=2
variants="$(plan_value variants)"
blocks="$(plan_value blocks)"
: >"$tmp_dir/scout-output"
status=0
GITHUB_OUTPUT="$tmp_dir/scout-output" STINT_SECONDS=1 queue 100 20 || status=$?
expect "scout: status" "$status" 0
scouted="$(cat "$share/results/"*-100.jsonl | jq -r 'select(.swapped) | .pair' | wc -l)"
left="$(sed -n 's/^left=//p' "$tmp_dir/scout-output")"
checks=$((checks + 1))
((scouted > 0 && scouted < 600)) || fail "scout: played $scouted pairs"
expect "scout: the pairs left" "$left" "$((600 - scouted))"
contains "scout: it says why it ended" "$(cat "$tmp_dir/queue-100.log")" "stops claiming, $left pairs are free"
# The smallest free block first: the last one of the plan.
checks=$((checks + 1))
[[ -d $claims/screen-claim-1-0-$(($(jq length <<<"$blocks") - 1))-100 ]] || fail "scout: not the smallest block first"
status=0
queue 101 1 || status=$?
expect "after the scout: status" "$status" 0
for name in a b; do
  expect "after the scout: every pair of $name once" "$(played "$name" | tr '\n' ' ')" "$(seq 0 299 | tr '\n' ' ')"
done
status=0
output="$(cd "$repo" && VARIANTS="$variants" RUNNERS=600 PAIRS=300 SEED=7 scripts/screen.sh summary toy "$share/results" 2>&1)" || status=$?
expect "after the scout: the summary's status" "$status" 0
expect "after the scout: 300 pairs counted, twice" "$(grep -c '| 300 of 300 |' <<<"$output")" 2
contains "runners of 3 digits" "$output" "| a | 101 |"
# ---- a runner of a run that grows stops claiming at its time ----
fresh limited
run "a=$first b=$work" PAIRS=300 RUNNERS=auto FREE=2
: >"$tmp_dir/limited-output"
status=0
GITHUB_OUTPUT="$tmp_dir/limited-output" CLAIM_SECONDS=1 queue 101 20 || status=$?
expect "time to claim: status" "$status" 0
limited="$(cat "$share/results/"*-101.jsonl | jq -r 'select(.swapped) | .pair' | wc -l)"
checks=$((checks + 1))
((limited > 0 && limited < 600)) || fail "time to claim: played $limited pairs"
contains "time to claim: it says why it ended" "$(cat "$tmp_dir/queue-101.log")" "its time to claim is over"
expect "time to claim: not a scout, no output" "$(cat "$tmp_dir/limited-output")" ""
# The usual choice of blocks, not the scout's smallest one.
checks=$((checks + 1))
[[ ! -d $claims/screen-claim-1-1-$(($(jq length <<<"$blocks") - 1))-101 ]] || fail "time to claim: took the smallest block"
claimed=0
while read -r block; do
  claimed=$((claimed + $(jq ".[$block][1]" <<<"$blocks")))
done < <(find "$claims" -name 'screen-claim-1-*-101' | sed 's/.*-\([0-9]*\)-101$/\1/')
expect "time to claim: what was claimed is played and kept" "$limited" "$claimed"

# The copy of the lower number counts, 99 before 100 before 101.
mkdir -p "$tmp_dir/digits"
for runner in 101 99; do
  printf '{"pair":0,"swapped":%s,"from":%d}\n' false "$((runner == 101 ? 2 : 1))" true "$((runner == 101 ? 2 : 1))" >"$tmp_dir/digits/a-$runner.jsonl"
done
output="$(cd "$repo" && VARIANTS="[{\"variant\":\"a\",\"sha\":\"$first\"}]" RUNNERS=600 PAIRS=1 scripts/screen.sh summary toy "$tmp_dir/digits" 2>&1)" || true
contains "lower number first" "$output" "copies of runner 2: 0"

# ---- recount: the size of a wave ----
mkdir -p "$tmp_dir/bin"
cat >"$tmp_dir/bin/gh" <<'STUB'
#!/usr/bin/env bash
case "${2%%\?*}" in
*/screen.yml/runs) cat "$STUB/runs.json" ;;
*/study.yml/runs) echo '{"workflow_runs": []}' ;;
*/runs/500/jobs) cat "$STUB/own.json" ;;
*/jobs) echo '{"jobs": []}' ;;
*) exit 1 ;;
esac
STUB
chmod +x "$tmp_dir/bin/gh"
recount() { # recount <wave> <left> <others' machines> <own parts>: sets output, status
  local others='[]'
  (($3 == 0)) || others="[{\"id\":600,\"status\":\"in_progress\",\"display_title\":\"S on $3 machines\"}]"
  echo "{\"workflow_runs\":$others}" >"$tmp_dir/runs.json"
  jq -nc --argjson n "$4" '{jobs: [range($n) | {name: "Play (\(.))", status: "in_progress"}]}' >"$tmp_dir/own.json"
  status=0
  output="$(cd "$repo" && env PATH="$tmp_dir/bin:$PATH" STUB="$tmp_dir" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 \
    WAVE="$1" LEFT="$2" scripts/screen.sh recount 2>/dev/null)" || status=$?
}
size() { # size: the runners of the wave that recount decided, its scout included
  echo "$(($(plan_value joiners | jq length) + 1))"
}
recount 1 8000 0 0
expect "recount, all free" "$(plan_value scout) $(plan_value joiners)" "100 [101,102,103,104,105,106,107,108,109,110,111,112,113]"
recount 2 8000 11 0
expect "recount, 5 free" "$(plan_value scout) $(plan_value joiners)" "200 [201,202,203,204]"
recount 3 8000 0 10
expect "recount, 10 parts of its own" "$(size)" 4
recount 3 8000 8 5
expect "recount, others and its own" "$(size)" 3
recount 4 201 0 0
expect "recount, 201 pairs left" "$(size)" 3
recount 5 1 0 0
expect "recount, one pair left" "$(plan_value scout) $(plan_value joiners)" "500 []"
recount 1 8000 16 0
expect "recount, nothing free: the scout's place" "$(plan_value scout) $(plan_value joiners)" "100 []"
recount 1 8000 0 14
expect "recount, 14 parts: at least one" "$(size)" 1
for bad in "0 10" "6 10" "1 0" "1 x" "x 10"; do
  recount "${bad% *}" "${bad#* }" 0 0
  expect "recount '$bad': status" "$status" 1
done
echo '<html>' >"$tmp_dir/runs.json"
status=0
output="$(cd "$repo" && env PATH="$tmp_dir/bin:$PATH" STUB="$tmp_dir" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 \
  WAVE=1 LEFT=8000 scripts/screen.sh recount 2>&1)" || status=$?
expect "recount without GitHub's answer: status" "$status" 0
expect "recount without GitHub's answer: the scout alone" "$(plan_value scout) $(plan_value joiners)" "100 []"
contains "recount without GitHub's answer: said" "$output" "::warning title=Recount 1::"
contains "recount without GitHub's answer: why" "$output" "Machines: GitHub did not list"
checks=$((checks + 1))
[[ $output != *::error* ]] || fail "recount without GitHub's answer: an error annotation: $output"

# ---- the workflow's shape ----
workflow="$repo_root/.github/workflows/screen.yml"
job_text() { # job_text <job>: its lines
  awk -v job="  $1:" '$0 == job { on = 1; next } /^  [^ #]/ { on = 0 } on' "$workflow"
}
jobs="$(sed -n '/^jobs:$/,$ s/^  \([a-z][a-z0-9-]*\):$/\1/p' "$workflow")"
needs=" $(job_text summary | sed -n 's/^    needs: \[\(.*\)\]$/\1/p' | tr -d ','  ) "
playing=0
for job in $jobs; do
  text="$(job_text "$job")"
  if [[ $text == *'play_steps'* ]]; then
    playing=$((playing + 1))
    contains "summary needs $job" "$needs" " $job "
  fi
  if [[ $job == recount-* ]]; then
    contains "$job's name is not a part's" "$text" "name: Recount ${job#*-}"
  fi
  if [[ $job == plan || $job == recount-* ]]; then
    contains "$job reads the runs" "$text" "actions: read"
  else
    checks=$((checks + 1))
    [[ $text != *permissions:* ]] || fail "$job: has permissions of its own"
  fi
  # The scouts but the last stop at their time.
  stint=""
  [[ $job != scout-[0-4] ]] || stint="      STINT_SECONDS: 300"
  expect "$job: stint" "$(grep STINT_SECONDS <<<"$text" || true)" "$stint"
  # Every other runner of a run that grows stops claiming before its job's end.
  claim=""
  case $job in
  play) claim="      CLAIM_SECONDS: \${{ inputs.runners == 'auto' && '18000' || '' }}" ;;
  joiners-* | scout-5) claim="      CLAIM_SECONDS: 18000" ;;
  esac
  expect "$job: time to claim" "$(grep CLAIM_SECONDS <<<"$text" || true)" "$claim"
  # A recount that fails does not stop the growth: what depends on it says for
  # itself when it runs, or GitHub skips it after any failed job before it.
  if [[ $job =~ ^(scout|joiners)-[1-5]$ || $job =~ ^recount-[2-5]$ ]]; then
    contains "$job runs after a failed recount" "$text" "    if: \${{ !cancelled() && "
  fi
  if [[ $job =~ ^scout-([1-5])$ ]]; then
    k="${BASH_REMATCH[1]}"
    contains "$job without its recount's answer" "$text" "RUNNER: \${{ needs.recount-$k.outputs.scout || '${k}00' }}"
    contains "$job after a failed recount" "$text" "needs.recount-$k.result != 'skipped'"
  fi
  if [[ $job =~ ^joiners-([1-5])$ ]]; then
    contains "$job only with its recount's answer" "$text" "needs.recount-${BASH_REMATCH[1]}.result == 'success'"
  fi
done
expect "playing jobs" "$playing" 12
expect "permissions in all" "$(grep -c 'actions: read' "$workflow")" 6
expect "no write permission" "$(grep -cE ': write$' "$workflow")" 0
expect "one refusal of a partial re-run, shared" "$(grep -c 'name: Refuse a partial re-run' "$workflow")" 1

# ---- summary, with a stand-in arena ----
for runner in 0 1; do
  for ((pair = runner * 10; pair < runner * 10 + 10; pair++)); do
    printf '{"pair":%d,"swapped":%s}\n' "$pair" false "$pair" true
  done >"$tmp_dir/results/a-$runner.jsonl"
  echo "time scale 1.5$runner, tolerance 20 ms, opening plies 0, seed 7, timeouts allowed in up to 1% of games; machine speed 9.$runner" >"$tmp_dir/results/$runner.settings"
  echo "  answers after the first (median, 99%, 99.9%): a 1.0, 20.0, 30.0 ms; toy-v002 2.0, 21.0, 31.0 ms" >"$tmp_dir/results/a-$runner.txt"
done
one="[{\"variant\":\"a\",\"sha\":\"$first\"}]"
summary() { # summary [KEY=value]...: sets output, status
  status=0
  output="$(cd "$repo" && env GITHUB_STEP_SUMMARY="$tmp_dir/step-summary" VARIANTS="$one" RUNNERS=3 PAIRS=20 SEED=7 "$@" scripts/screen.sh summary toy "$tmp_dir/results" 2>&1)" || status=$?
}
rm -f "$tmp_dir/step-summary"
summary
expect "summary: status" "$status" 0
contains "summary" "$output" "::notice title=Screening a::Elo +30.2 [-5.0, +65.4] over toy-v002, 20 pairs"
contains "summary" "$output" "| a | \`${first:0:7}\` | 20 of 20 | +30.2 [-5.0, +65.4] | 60.0% | 1/0/0 | 0/0/0 | 48.5 / 40.0 ms |"
contains "summary" "$(cat "$tmp_dir/step-summary")" "| a | 1 | 10 | 1.51 | 9.1 | 1.0, 20.0, 30.0 ms | 2.0, 21.0, 31.0 ms |"
contains "summary" "$output" "Seed 7."
# The short table first: the experiment, each variant, its Elo over the baseline.
contains "summary" "$output" "| Experiment | Variant | Elo over toy-v002 [95%] |"
contains "summary" "$output" "| - | a | +30.2 [-5.0, +65.4] |"
summary EXPERIMENT=E131
contains "summary: experiment" "$output" "| E131 | a | +30.2 [-5.0, +65.4] |"
# The short table comes before the details.
short_at="$(grep -n '^| Experiment |' <<<"$output" | head -n 1 | cut -d: -f1)"
details_at="$(grep -n '^### Details' <<<"$output" | head -n 1 | cut -d: -f1)"
checks=$((checks + 1))
if [[ -z $short_at || -z $details_at ]] || ((short_at >= details_at)); then
  fail "summary: the short table comes before the details ($short_at, $details_at)"
fi
for bad in 'E1; rm' $'E1\n::warning::x' 'E1|x' "$(printf 'E%.0s' {1..41})" ''; do
  [[ -n $bad ]] || continue
  summary EXPERIMENT="$bad"
  expect "summary: bad experiment name ${bad:0:12}" "$status" 1
  contains "summary: bad experiment name ${bad:0:12}" "$output" "bad experiment name"
done
# A block that two runners played counts once, from the lower-numbered one.
printf '{"pair":%d,"swapped":%s,"from":2}\n' 9 false 9 true 5 false 5 true >"$tmp_dir/results/a-2.jsonl"
summary
expect "played twice: status" "$status" 0
contains "played twice" "$output" "2 pairs of a were played by two runners"
contains "played twice" "$output" "| 20 of 20 |"
contains "played twice: the other copy" "$output" "copies of runner 2: 0"
echo '{"swapped":false}' >"$tmp_dir/results/a-2.jsonl"
summary
expect "a game without its pair: status" "$status" 1
contains "a game without its pair" "$output" "does not start with its pair"
rm "$tmp_dir/results/a-2.jsonl"

rm "$tmp_dir/results/a-1.jsonl"
summary
expect "missing pairs: status" "$status" 1
contains "missing pairs" "$output" "::warning title=Screening a::only 10 of 20 pairs of a have a result"
contains "missing pairs" "$output" "::notice title=Screening a::"
contains "missing pairs" "$output" "| 10 of 20 |"
contains "missing pairs: short table" "$output" "| - | a (10 of 20 pairs) | +30.2 [-5.0, +65.4] |"
summary PAIRS=10 VARIANTS="${one%]},{\"variant\":\"b\",\"sha\":\"$first\"}]"
expect "no result: status" "$status" 1
contains "no result" "$output" "::warning title=Screening b::no pair of b has a result"
contains "no result: short table" "$output" "| - | b | no result |"
summary PAIRS=10
expect "a runner that played nothing: status" "$status" 0
summary PAIRS=
expect "summary without the pairs: status" "$status" 1

if ((failures > 0)); then
  echo "FAIL screen: $failures of $checks checks failed" >&2
  exit 1
fi
echo "ok   screen: $checks checks"
