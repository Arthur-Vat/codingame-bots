#!/usr/bin/env bash
# The steps of the workflow of fixed-size runs (.github/workflows/screen.yml;
# ADR 0073): variants of one bot, each a git ref, each played a number of pairs
# against a release, the pairs shared out between runners in blocks. It writes
# nothing to GitHub except what the workflow's own steps do (artifacts,
# annotations, the step summary), so it has no dry-run mode.
#
# Usage:
#   scripts/screen.sh plan
#   scripts/screen.sh recount
#   scripts/screen.sh tools GAME BASELINE.rs
#   scripts/screen.sh bundle GAME BOT NAME REV
#   scripts/screen.sh calibrate GAME SEED RUNNER
#   scripts/screen.sh summary GAME DIR
#   scripts/screen.sh local GAME BOT NAME REV BASELINE.rs PAIRS SEED
#
# How the work is shared. The pairs of a variant are numbered from 0, and a
# pair's games depend on its number and the seed only, so a run plays the
# games of a plain `arena match --pairs PAIRS --seed SEED`, whichever runner
# plays which pair. `plan` cuts them into blocks of consecutive pairs, the
# same for every variant: large ones first, then smaller and smaller. A
# runner claims a block when it is about to run out of games
# (scripts/screen-queue.cjs), so that a fast runner plays more pairs than a
# slow one and all of them end together. Every pair counts, so who played it
# or finished first has no effect on the result. Two runners that claim a
# block at the same moment may both play it: `summary` counts one of them.
#
# How a run grows (RUNNERS `auto`). It starts on the machines free then and
# takes others as they come, in up to 6 waves (0 to 5). Wave k is its scout,
# runner 100*k, and its joiners, runners 100*k+1 and on. A scout claims for
# STINT_SECONDS only (the workflow gives the last one no limit); when it ends
# with pairs still free, `recount` sizes the next wave. Joiners, and the last
# scout, play until no block is free, but claim for 300 minutes at most
# (CLAIM_SECONDS), so that their jobs end, and keep their games, before
# GitHub's limit; the pairs left then are reported missing.
#
# plan: checks the dispatch inputs, which are untrusted text, given in the
# environment: GAME, BOT, VARIANTS (space separated NAME=REF, 1 to 8: NAME is
# letters, digits, `_` and `-` up to 40 characters, unique and not the
# baseline's name; REF is a commit SHA of 7 to 40 hexadecimal digits, a branch
# or a tag), BASELINE (a release name such as ice-and-fire-v014, empty for the
# newest release), PAIRS (2 to 8000 for each variant), RUNNERS (1 to 14 in
# all, at most 1,000 pairs a runner; empty for one per 250 pairs, up to 14;
# or `auto`: the first wave has as many as FREE, the machines free now
# (scripts/machines.sh free), up to 14, and none free is a bad input; blocks are
# cut as for 14 runners, none above 50 pairs, and they may number 800 in all;
# the pairs of all the variants may number 16,000),
# SEED (a decimal u64; empty for the workflow run's id, GITHUB_RUN_ID, so that
# the run plays maps of its own, ADR 0066; outside a run, the game's SEED in
# evaluation.env), ARENA (empty for whole games with the game's arena, or
# `early` for games cut at the early arena's turn with
# games/GAME/arena/src/bin/GAME-arena-early.rs) and RUNS_ON (ubuntu-latest or
# ubuntu-24.04-arm; empty for ubuntu-latest, ADR 0073 decision 6). A bad input
# is an `::error` annotation and exit status 1. It resolves each REF to a full SHA, checks that the bot exists there, and
# prints, also to $GITHUB_OUTPUT: variants (a JSON array of
# {"variant":NAME,"sha":SHA}), runners (a JSON array of numbers), blocks (a
# JSON array of [FIRST PAIR, PAIRS]), game, bot, baseline (the file),
# baseline_name, pairs, seed, arena and runs_on. With `auto`, runners are the
# first wave's joiners, and it also prints scout (0).
#
# recount: sizes wave WAVE (1 to 5) from LEFT, the pairs the scout of the wave
# before left free: as many runners as machines are free, as 14 less this
# run's parts that are not over, and as one per 100 pairs, whichever is least,
# and at least 1, since that scout gave its place back (1 when GitHub does not
# answer, so that the pairs left are always played). It prints, also to
# $GITHUB_OUTPUT: scout (100*WAVE) and joiners (a JSON array, maybe empty).
# It reads GitHub as scripts/machines.sh does.
#
# tools: compiles what every runner needs besides the variants, into
# target/screen/bin: the arena (the early arena when ARENA is `early`) as
# `arena`, BASELINE.rs (a file of the current tree) under its name, and the
# calibration's bot as `calibration`.
#
# bundle: makes a git worktree of REV in target/screen/src-NAME, builds that
# tree's own bundler there, bundles the bot with it, minified, into
# target/screen/NAME.rs, and compiles it into target/screen/bin/NAME (it must
# fit CodinGame's size limit).
#
# calibrate: measures this machine as sprt.sh does (ADR 0048; the game's
# evaluation.env, SPRT_TIME_SCALE and SPRT_TIME_TOLERANCE_MS included) with
# target/screen/bin/calibration. Writes the arena's options for the games to
# target/screen/options and the settings in one line to
# target/screen/results/RUNNER.settings.
#
# summary: the report opens with a short table, one row a variant: the
# experiment (EXPERIMENT, letters, digits, `.`, `_` and `-`, up to 40; empty
# for `-`), the variant and its Elo over the baseline; the details follow.
# DIR holds the results of the run's runners: RUNNER.settings, and NAME-RUNNER
# .jsonl and .txt for each variant a runner played. VARIANTS (the plan's),
# RUNNERS (the runners' numbers are below it: how many, or 600 for a run that
# grew) and PAIRS say what to expect. Adds each variant's games up
# with target/screen/bin/arena's `sum`, or with the arena it builds, and writes
# a table to $GITHUB_STEP_SUMMARY (and stdout), headed as games cut by the
# early arena when they are: per variant the Elo with its 95% interval, the
# score, the faults and the slowest answers; then, per variant and runner, the
# pairs played, the time scale and the answers after the first. One
# `::notice title=Screening NAME::` line per variant carries the result. A
# variant with fewer pairs than PAIRS (a runner failed) gets a `::warning`, and
# the exit status is 1.
#
# local: a variant played on this machine alone, with `bundle`, `tools` and
# `calibrate`: the same games as on GitHub for the same seed. A variant that
# loses is a result, not an error; an arena error is. For example, a look at
# the working tree's last commit:
#   scripts/screen.sh local ice-and-fire plan local HEAD \
#     games/ice-and-fire/releases/ice-and-fire-v013.rs 20 1
#
# Exit status: 0 on success; 1 for a bad input of `plan` or missing pairs in
# `summary`, and for a failed step; 2 for a usage error.
set -euo pipefail

cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/evaluation.sh
source scripts/lib/evaluation.sh

readonly NAME_RE='^[A-Za-z0-9][A-Za-z0-9_-]{0,39}$'
readonly WORD_RE='^[A-Za-z0-9][A-Za-z0-9_-]{0,59}$'
# An experiment's name for the report, such as E131.
readonly EXPERIMENT_RE='^[A-Za-z0-9._-]{1,40}$'
readonly MAX_VARIANTS=8
# The runners of one run (ADR 0078, decision 2). The experiments together may
# hold more (scripts/machines.sh).
readonly MAX_RUNNERS=14
readonly MAX_PAIRS=8000
readonly MAX_RUNNER_PAIRS=1000
# The pairs a runner gets when the inputs name no number of runners.
readonly RUNNER_PAIRS=250
# The smallest block, unless fewer pairs are left.
readonly MIN_BLOCK_PAIRS=5
# A run that grows: its largest block, the claims it may need (GitHub lists
# 1,000 artifacts of a run at most), and the pairs a runner added is worth.
readonly AUTO_BLOCK_PAIRS=50
readonly AUTO_MAX_BLOCKS=800
# The pairs of all its variants: two judgements. On one machine to the end, not
# all would be played in time.
readonly AUTO_MAX_PAIRS=16000
readonly AUTO_WAVE_PAIRS=100

usage() {
  sed -n '/^# Usage:/,/^# How the work/p' "$0" | sed '$d;s/^# \{0,1\}//' >&2
  exit 2
}

# Reports a bad input or a failed step. The message may hold text of whoever
# dispatched the run: line breaks are removed so that it cannot start another
# workflow command, and it is cut.
die() {
  local message="${*//[$'\r\n']/ }"
  message="${message:0:300}"
  echo "::error title=Screening::$message"
  echo "error: $message" >&2
  exit 1
}

emit() { # emit <name>=<value>: to stdout and to $GITHUB_OUTPUT
  echo "$1"
  if [[ -n ${GITHUB_OUTPUT:-} ]]; then
    echo "$1" >>"$GITHUB_OUTPUT"
  fi
}

# Prints the full SHA of the commit that REF names: a branch of origin, a local
# branch, a tag, or a commit given by 7 to 40 hexadecimal digits. Fails when
# there is none.
resolve_ref() {
  local ref="$1" candidate sha
  local candidates=("refs/remotes/origin/$ref" "refs/heads/$ref" "refs/tags/$ref")
  if [[ $ref =~ ^[0-9a-fA-F]{7,40}$ ]]; then
    candidates+=("$ref")
  fi
  for candidate in "${candidates[@]}"; do
    if sha="$(git rev-parse --verify --quiet "$candidate^{commit}")"; then
      echo "$sha"
      return 0
    fi
  done
  return 1
}

plan() {
  local game="${GAME:-}" bot="${BOT:-}" variants="${VARIANTS:-}" baseline="${BASELINE:-}"
  local pairs="${PAIRS:-}" runners="${RUNNERS:-}" seed="${SEED:-}" arena="${ARENA:-}"
  local runs_on="${RUNS_ON:-ubuntu-latest}"

  [[ $game =~ $WORD_RE ]] || die "game must be a folder of games/ (letters, digits, - and _)"
  [[ -f games/$game/evaluation.env ]] || die "games/$game/evaluation.env does not exist"
  [[ $bot =~ $WORD_RE ]] || die "bot must be a folder of games/$game/bots (letters, digits, - and _)"
  [[ -f games/$game/bots/$bot/Cargo.toml ]] || die "games/$game/bots/$bot/Cargo.toml does not exist"
  [[ -z $arena || $arena == early ]] || die "arena must be empty or early"
  # Checked again by summary, which reports it; a bad one is refused here,
  # before any game is played.
  [[ -z ${EXPERIMENT:-} || ${EXPERIMENT:-} =~ $EXPERIMENT_RE ]] || die "bad experiment name"
  if [[ $arena == early ]]; then
    [[ -f games/$game/arena/src/bin/$game-arena-early.rs ]] || die "games/$game has no early arena"
  fi

  if [[ -z $baseline ]]; then
    baseline="$(releases "$game" | tail -n 1)"
    [[ -n $baseline ]] || die "games/$game has no release to use as the baseline"
    baseline="$(basename "$baseline" .rs)"
  fi
  [[ $baseline =~ $NAME_RE ]] || die "baseline must be a release name such as $game-v001"
  [[ -f games/$game/releases/$baseline.rs ]] || die "games/$game/releases/$baseline.rs does not exist"

  [[ $pairs =~ ^[1-9][0-9]{0,3}$ ]] || die "pairs must be a number from 2 to $MAX_PAIRS"
  ((pairs >= 2 && pairs <= MAX_PAIRS)) || die "pairs must be a number from 2 to $MAX_PAIRS"
  local auto=""
  if [[ $runners == auto ]]; then
    auto=1
    [[ ${FREE:-} =~ ^(0|[1-9][0-9]?)$ ]] || die "FREE must be the number of free machines"
    ((FREE > 0)) || die "no machine is free for this run: start it again once experiments in progress end"
    runners=$((FREE < MAX_RUNNERS ? FREE : MAX_RUNNERS))
  elif [[ -n $runners ]]; then
    [[ $runners =~ ^[1-9][0-9]?$ ]] || die "runners must be a number from 1 to $MAX_RUNNERS"
    ((runners <= MAX_RUNNERS)) || die "runners must be a number from 1 to $MAX_RUNNERS"
  fi
  [[ $runs_on == ubuntu-latest || $runs_on == ubuntu-24.04-arm ]] ||
    die "runs_on must be ubuntu-latest or ubuntu-24.04-arm"

  if [[ -z $seed && ${GITHUB_RUN_ID:-} =~ ^[0-9]{1,18}$ ]]; then
    seed="$GITHUB_RUN_ID"
  fi
  if [[ -z $seed ]]; then
    seed="$(sed -n 's/^SEED=//p' "games/$game/evaluation.env" | head -n 1)"
  fi
  if [[ ! $seed =~ ^[0-9]{1,20}$ ]]; then
    die "seed must be a decimal number below 2^64"
  fi
  while ((${#seed} > 1)) && [[ $seed == 0* ]]; do
    seed="${seed#0}"
  done
  # Same length: the digits compare as text.
  # shellcheck disable=SC2071
  if ((${#seed} == 20)) && [[ $seed > 18446744073709551615 ]]; then
    die "seed must be a decimal number below 2^64"
  fi

  local items=() item name ref sha
  local names=" " rows=()
  read -r -d '' -a items <<<"$variants" || true
  ((${#items[@]} >= 1 && ${#items[@]} <= MAX_VARIANTS)) || die "give 1 to $MAX_VARIANTS variants as NAME=REF, separated by spaces"
  local all=$((${#items[@]} * pairs))
  if [[ -z $runners ]]; then
    runners=$(((all + RUNNER_PAIRS - 1) / RUNNER_PAIRS))
    ((runners <= MAX_RUNNERS)) || runners=$MAX_RUNNERS
  fi
  [[ -n $auto ]] || ((all <= runners * MAX_RUNNER_PAIRS)) ||
    die "at most $MAX_RUNNER_PAIRS pairs a runner: ${#items[@]} x $pairs pairs are too many for $runners runners"
  for item in "${items[@]}"; do
    [[ $item == *=* ]] || die "variant '$item' is not NAME=REF"
    name="${item%%=*}"
    ref="${item#*=}"
    [[ $name =~ $NAME_RE ]] || die "variant name '$name' must be letters, digits, _ - (1 to 40, starting with a letter or digit)"
    [[ $names != *" $name "* ]] || die "variant name '$name' is used twice"
    [[ $name != "$baseline" ]] || die "variant name '$name' is the baseline's name"
    # Its program sits beside these two.
    [[ $name != arena && $name != calibration ]] || die "variant name '$name' is the name of a tool"
    names+="$name "
    [[ $ref =~ ^[A-Za-z0-9][A-Za-z0-9_./-]{0,199}$ && $ref != *..* ]] || die "ref '$ref' of $name is not a commit, a branch or a tag"
    sha="$(resolve_ref "$ref")" || die "ref '$ref' of $name is not a commit, a branch or a tag of this repository"
    git cat-file -e "$sha:games/$game/bots/$bot/Cargo.toml" 2>/dev/null ||
      die "games/$game/bots/$bot/Cargo.toml does not exist at ref '$ref' of $name (${sha:0:7})"
    rows+=("$name $sha")
  done

  local cut first=0 largest="" list
  cut=$runners
  if [[ -n $auto ]]; then
    cut=$MAX_RUNNERS
    first=1
    largest=$AUTO_BLOCK_PAIRS
  fi
  list="$(blocks "$pairs" "$(((cut + ${#items[@]} - 1) / ${#items[@]}))" "$largest")"
  if [[ -n $auto ]] && (($(jq length <<<"$list") * ${#items[@]} > AUTO_MAX_BLOCKS)); then
    die "${#items[@]} x $pairs pairs need more than $AUTO_MAX_BLOCKS blocks: give fewer variants or pairs"
  fi
  if [[ -n $auto ]] && ((all > AUTO_MAX_PAIRS)); then
    die "auto plays at most $AUTO_MAX_PAIRS pairs in all: ${#items[@]} x $pairs are too many; give fewer variants or pairs"
  fi

  emit "variants=$(printf '%s\n' "${rows[@]}" | jq -Rnc '[inputs | split(" ") | {variant: .[0], sha: .[1]}]')"
  emit "runners=$(jq -nc --argjson first "$first" --argjson n "$runners" '[range($first; $n)]')"
  if [[ -n $auto ]]; then
    emit "scout=0"
  fi
  emit "blocks=$list"
  emit "game=$game"
  emit "bot=$bot"
  emit "baseline=games/$game/releases/$baseline.rs"
  emit "baseline_name=$baseline"
  emit "pairs=$pairs"
  emit "seed=$seed"
  emit "arena=$arena"
  emit "runs_on=$runs_on"
}

# Cuts $1 pairs into blocks for $2 runners, as the JSON array of [FIRST, PAIRS]:
# each block is half of a fair share of the pairs left, so that the first ones
# are large (few claims) and the last ones small (every runner ends at about
# the same time, however different their speeds). None has more than $3 pairs,
# if given.
blocks() {
  local left="$1" runners="$2" largest="${3:-}" first=0 size list=""
  while ((left > 0)); do
    size=$((left / (2 * runners)))
    ((size >= MIN_BLOCK_PAIRS)) || size=$MIN_BLOCK_PAIRS
    [[ -z $largest ]] || ((size <= largest)) || size=$largest
    ((size <= left)) || size=$left
    list+="${list:+,}[$first,$size]"
    first=$((first + size))
    left=$((left - size))
  done
  echo "[$list]"
}

recount() {
  local wave="${WAVE:-}" left="${LEFT:-}" free own size most log
  [[ $wave =~ ^[1-5]$ ]] || die "WAVE must be a wave from 1 to 5"
  [[ $left =~ ^[1-9][0-9]{0,5}$ ]] || die "LEFT must be the pairs still free"
  log="$(mktemp)"
  if ! free="$(scripts/machines.sh free mine 2>>"$log")" || ! own="$(scripts/machines.sh parts 2>>"$log")"; then
    echo "::warning title=Recount $wave::GitHub did not answer: this wave is its scout alone" >&2
    free=0 own=0
  fi
  # The run goes on: what machines.sh calls an error is not one here.
  sed 's/^::error title=Machines::/Machines: /' "$log" >&2
  rm -f "$log"
  size=$(((left + AUTO_WAVE_PAIRS - 1) / AUTO_WAVE_PAIRS))
  most=$((MAX_RUNNERS - own))
  ((size <= most)) || size=$most
  ((size <= free)) || size=$free
  ((size >= 1)) || size=1
  echo "Wave $wave: $size runners for $left pairs ($free machines free, $own parts of this run)."
  emit "scout=$((100 * wave))"
  emit "joiners=$(jq -nc --argjson scout "$((100 * wave))" --argjson n "$size" '[range($scout + 1; $scout + $n)]')"
}

readonly WORK="$PWD/target/screen"

# Checks a game folder and a baseline file given as arguments.
check_game() {
  [[ $1 =~ $WORD_RE && -f games/$1/evaluation.env ]] || die "bad game"
  check_arena
}
check_baseline() { # check_baseline GAME BASELINE.rs
  [[ $2 =~ ^games/$1/releases/[A-Za-z0-9][A-Za-z0-9_-]*\.rs$ && -f $2 ]] || die "bad baseline $2"
}

tools() {
  [[ $# -eq 2 ]] || usage
  local game="$1" baseline="$2"
  check_game "$game"
  check_baseline "$game" "$baseline"
  mkdir -p "$WORK/bin"
  load_settings "$game"
  build_tools "$game"
  cp "$(arena_binary "$game")" "$WORK/bin/arena"
  CG_BIN_DIR="$WORK/bin" scripts/cg-check.sh "$baseline" >&2 || die "the baseline $baseline does not compile"
  if [[ -n ${CALIBRATION_BOT:-} ]]; then
    compile_calibration "$game" "$WORK/calibration"
    cp "$WORK/calibration/bin/$game-$CALIBRATION_BOT" "$WORK/bin/calibration"
  fi
}

bundle() {
  [[ $# -eq 4 ]] || usage
  local game="$1" bot="$2" name="$3" rev="$4" sha src package
  check_game "$game"
  [[ $bot =~ $WORD_RE ]] || die "bad bot"
  [[ $name =~ $NAME_RE && $name != arena && $name != calibration ]] || die "bad variant name"
  [[ $rev =~ ^[A-Za-z0-9][A-Za-z0-9_./^~{}@-]*$ ]] || die "bad revision"
  sha="$(git rev-parse --verify --quiet "$rev^{commit}")" || die "no commit $rev"
  git cat-file -e "$sha:games/$game/bots/$bot/Cargo.toml" 2>/dev/null ||
    die "games/$game/bots/$bot/Cargo.toml does not exist at $rev (${sha:0:7})"
  src="$WORK/src-$name"
  mkdir -p "$WORK/bin"
  rm -rf "$src"
  git worktree prune
  git worktree add --detach "$src" "$sha" >&2

  # The variant is bundled by the bundler of its own tree, in that tree's own
  # target directory.
  echo "Variant $name: ${sha:0:7}, bot $bot."
  package="$(sed -n 's/^name = "\(.*\)"$/\1/p' "$src/games/$game/bots/$bot/Cargo.toml" | head -n 1)"
  (
    cd "$src"
    unset CARGO_TARGET_DIR
    cargo build --quiet --release --locked -p cg-bundler >&2
    target/release/cg-bundler "$package" --output "$WORK/$name.rs" >&2
  ) || die "could not bundle $bot at $rev (${sha:0:7})"
  CG_BIN_DIR="$WORK/bin" scripts/cg-check.sh "$WORK/$name.rs" >&2 ||
    die "$name (${sha:0:7}) does not compile or is over CodinGame's size limit"
}

calibrate() {
  [[ $# -eq 3 ]] || usage
  local game="$1" seed="$2" runner="$3" settings
  check_game "$game"
  [[ $seed =~ ^[0-9]{1,20}$ ]] || die "bad seed"
  [[ $runner =~ ^[0-9]{1,3}$ ]] || die "bad runner"
  mkdir -p "$WORK/results"
  # An artifact does not keep the programs' execution rights.
  chmod +x "$WORK"/bin/*
  export SEED="$seed"
  load_settings "$game"
  TIME_SCALE="${SPRT_TIME_SCALE:-$TIME_SCALE}"
  TIME_TOLERANCE_MS="${SPRT_TIME_TOLERANCE_MS:-$TIME_TOLERANCE_MS}"
  CALIBRATION_BIN="$WORK/bin/calibration" calibrate_settings "$game" "$WORK/calibration"
  TIME_TOLERANCE_MS=900 # a measure of the value of time: no bot is told
  arena_options >"$WORK/options"
  settings="$(describe_settings); machine speed ${MACHINE_SPEED:-none}"
  if [[ ${ARENA:-} == early ]]; then
    settings+="; games cut by the early arena"
  fi
  echo "Settings: $settings."
  echo "$settings" >"$WORK/results/$runner.settings"
}

local_run() {
  [[ $# -eq 7 ]] || usage
  local game="$1" bot="$2" name="$3" rev="$4" baseline="$5" pairs="$6" seed="$7"
  local base options status=0
  check_game "$game"
  check_baseline "$game" "$baseline"
  [[ $pairs =~ ^[1-9][0-9]{0,3}$ ]] || die "bad pairs"
  base="$(basename "$baseline" .rs)"
  [[ $name != "$base" ]] || die "variant name '$name' is the baseline's name"
  bundle "$game" "$bot" "$name" "$rev"
  tools "$game" "$baseline"
  calibrate "$game" "$seed" 0
  read -r -a options <"$WORK/options"
  # No --expect-* option: a variant that loses is a result. A status of 2 or
  # more is an arena error.
  "$WORK/bin/arena" match "${options[@]}" --bot "$name=$WORK/bin/$name" --bot "$base=$WORK/bin/$base" \
    --pairs "$pairs" --out "$WORK/results/$name-0.jsonl" | tee "$WORK/results/$name-0.txt" || status=$?
  ((status < 2)) || die "the arena could not play $name (status $status)"
}

# Checks ARENA (empty or `early`), with an annotation: `arena_binary` runs in
# a command substitution, where `die`'s annotation would be lost.
check_arena() {
  [[ -z ${ARENA:-} || ${ARENA:-} == early ]] || die "arena must be empty or early"
}

# The arena that plays the games of game $1: the game's own, or its early
# arena when ARENA is `early` (whole games when ARENA is empty).
arena_binary() {
  case "${ARENA:-}" in
    "") echo "target/release/$1-arena" ;;
    early) echo "target/release/$1-arena-early" ;;
    *) die "arena must be empty or early" ;;
  esac
}

# Prints "$1 $2 ..." joined by $1: join <separator> <items>...
join() {
  local separator="$1" out="" item
  shift
  for item in "$@"; do
    out+="${out:+$separator}$item"
  done
  echo "$out"
}

summary() {
  [[ $# -eq 2 ]] || usage
  local game="$1" dir="$2" arena="$WORK/bin/arena"
  [[ $game =~ $WORD_RE ]] || die "bad game"
  check_arena
  [[ -d $dir ]] || die "$dir is not a folder"
  [[ ${PAIRS:-} =~ ^[1-9][0-9]{0,3}$ ]] || die "PAIRS must be the pairs of each variant"
  [[ ${RUNNERS:-} =~ ^[1-9][0-9]{0,2}$ ]] || die "RUNNERS must be the number of runners"
  local experiment="${EXPERIMENT:-}"
  [[ -z $experiment || $experiment =~ $EXPERIMENT_RE ]] || die "bad experiment name"
  # The variants expected: "NAME SHA" lines.
  local expected
  expected="$(jq -r '.[] | "\(.variant) \(.sha)"' <<<"${VARIANTS:-[]}")" || die "VARIANTS is not the plan's"
  [[ -n $expected ]] || die "no variant to report on"
  if [[ -f $arena ]]; then
    chmod +x "$arena"
  else
    arena="$(arena_binary "$game")"
    cargo build --quiet --release --locked -p "$game-arena" >&2
  fi

  local merged twice doubles=""
  merged="$(mktemp)"
  local failed=0 short_rows="" runner_rows="" short_baseline="the baseline"
  local md="| Variant | Ref | Pairs | Elo over the baseline [95%] | Score | Faults of the variant | Faults of the baseline | Slowest answer, variant / baseline |
|---|---|---|---|---|---|---|---|
"
  local variant sha ref runner file files settings scale speed answers vcell bcell out
  local count baseline_name pairs_played elo score vfaults bfaults slow faults
  while read -r variant sha; do
    ref="${sha:0:7}"
    files=()
    : >"$merged"
    for ((runner = 0; runner < RUNNERS; runner++)); do
      file="$dir/$variant-$runner.jsonl"
      [[ -f $file ]] || continue
      files+=("$file")
      scale="?"
      speed="?"
      if [[ -f $dir/$runner.settings ]]; then
        settings="$(cat "$dir/$runner.settings")"
        scale="$(sed -n 's/^time scale \([0-9.]*\),.*/\1/p' <<<"$settings")"
        speed="$(sed -n 's/.*machine speed \([^;]*\).*$/\1/p' <<<"$settings")"
        scale="${scale:-?}"
        speed="${speed:-?}"
      fi
      # The answers after the first of this runner, from the arena's report
      # (the games' files do not hold them).
      vcell="n/a"
      bcell="n/a"
      if [[ -f $dir/$variant-$runner.txt ]]; then
        answers="$(sed -n 's/^  answers after the first (median, 99%, 99.9%): //p' "$dir/$variant-$runner.txt")"
        if [[ -n $answers ]]; then
          vcell="${answers%%; *}"
          bcell="${answers#*; }"
          vcell="${vcell#* }"
          bcell="${bcell#* }"
        fi
      fi
      runner_rows+="| $variant | $runner | $(($(wc -l <"$file") / 2)) | $scale | $speed | $vcell | $bcell |"$'\n'
    done

    if ((${#files[@]} == 0)); then
      echo "::warning title=Screening $variant::no pair of $variant has a result (its runners failed or were cancelled)"
      md+="| $variant | \`$ref\` | 0 | no result | | | | |"$'\n'
      short_rows+="| ${experiment:--} | $variant | no result |"$'\n'
      failed=$((failed + 1))
      continue
    fi
    # A block that two runners played counts once: the copy of the runner with
    # the lower number, a choice that does not look at the results.
    if ! twice="$(awk -v out="$merged" '
      FNR == 1 { file++ }
      !match($0, /^\{"pair":[0-9]+,/) { bad = 1; exit }
      { pair = substr($0, 9, RLENGTH - 9) }
      (pair in from) && from[pair] != file { again++; next }
      { from[pair] = file; print >out }
      END { if (bad) exit 1; print again / 2 }' "${files[@]}")"; then
      die "a line of $variant's games does not start with its pair"
    fi
    if ((twice > 0)); then
      echo "$twice pairs of $variant were played by two runners: the lower-numbered one's count."
      doubles+=" $twice pairs of $variant were played by two runners and count once."
    fi
    if ! out="$("$arena" sum "$merged" 2>&1)"; then
      echo "::error title=Screening $variant::the arena could not add up the runners' games: ${out//$'\n'/ }"
      md+="| $variant | \`$ref\` | | sum failed | | | | |"$'\n'
      short_rows+="| ${experiment:--} | $variant | sum failed |"$'\n'
      failed=$((failed + 1))
      continue
    fi
    echo "== $variant =="
    echo "$out"

    baseline_name="$(sed -n '1s/^[^ ]* vs \([^:]*\):.*/\1/p' <<<"$out")"
    pairs_played="$(sed -n '1s/.*, \([0-9]*\) complete pairs$/\1/p' <<<"$out")"
    elo="$(sed -n 's/^  Elo of .* over .*: \(.*\) (95%, from pairs)$/\1/p' <<<"$out")"
    elo="${elo:-n/a}"
    score="$(sed -n '2s/.*(score \(.*\))$/\1/p' <<<"$out")"
    mapfile -t faults < <(sed -n 's/^  .* faults: \([0-9]*\) timeouts, \([0-9]*\) crashes, \([0-9]*\) invalid answers$/\1\/\2\/\3/p' <<<"$out")
    vfaults="${faults[0]:-?}"
    bfaults="${faults[1]:-?}"
    slow="$(sed -n 's/^  slowest answer: .* \([0-9.]*\) ms, .* \([0-9.]*\) ms$/\1 \/ \2 ms/p' <<<"$out")"
    count=""
    if [[ $pairs_played != "$PAIRS" ]]; then
      count=" (${pairs_played:-?} of $PAIRS pairs)"
      echo "::warning title=Screening $variant::only ${pairs_played:-?} of $PAIRS pairs of $variant have a result (a runner failed or was cancelled)"
      failed=$((failed + 1))
    fi
    short_baseline="${baseline_name:-the baseline}"
    short_rows+="| ${experiment:--} | $variant$count | $elo |"$'\n'
    md+="| $variant | \`$ref\` | ${pairs_played:-?} of $PAIRS | $elo | ${score:-n/a} | $vfaults | $bfaults | ${slow:-n/a} |"$'\n'
    echo "::notice title=Screening $variant::Elo $elo over $baseline_name, $pairs_played pairs, faults (timeouts/crashes/invalid) $vfaults against the baseline's $bfaults, ${#files[@]} runner(s)"
  done <<<"$expected"
  rm -f "$merged"

  local text="## Screening of $game"
  if [[ ${ARENA:-} == early ]]; then
    text+=" (games cut by the early arena)"
  fi
  text+="
${SEED:+
Seed $SEED${RUNS_ON:+, on $RUNS_ON}.$doubles
}
| Experiment | Variant | Elo over $short_baseline [95%] |
|---|---|---|
$short_rows
### Details

$md"
  if [[ -n $runner_rows ]]; then
    text+="
Faults are timeouts/crashes/invalid answers. Per runner (answers after the first, in ms: median, 99%, 99.9%):

| Variant | Runner | Pairs | Time scale | Machine speed | Variant's answers | Baseline's answers |
|---|---|---|---|---|---|---|
$runner_rows"
  fi
  if ((failed > 0)); then
    text+="
**$failed variant(s) lack pairs.**
"
  fi
  printf '%s\n' "$text"
  if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
    printf '%s\n' "$text" >>"$GITHUB_STEP_SUMMARY"
  fi
  if ((failed > 0)); then
    exit 1
  fi
}

[[ $# -ge 1 ]] || usage
mode="$1"
shift
case "$mode" in
  plan) plan ;;
  recount) recount ;;
  tools) tools "$@" ;;
  bundle) bundle "$@" ;;
  calibrate) calibrate "$@" ;;
  summary) summary "$@" ;;
  local) local_run "$@" ;;
  *) usage ;;
esac
