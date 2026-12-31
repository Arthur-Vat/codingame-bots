#!/usr/bin/env bash
# The steps of the study workflow (.github/workflows/study.yml): a research
# computation on the repository's own code, too long for a session, split over
# runners, its results committed to a branch claude/study/<run id> since
# artifacts expire after a week. Only the studies listed below run, each
# with arguments checked by its own rules. It writes nothing to GitHub itself:
# the workflow's last step commits what `collect` wrote. It also runs locally.
#
# Usage:
#   scripts/study.sh plan
#   scripts/study.sh run STUDY SHA SHARD SHARDS ARGS
#   scripts/study.sh collect STUDY DIR OUT
#
# plan: checks the dispatch inputs, which are untrusted text, given in the
# environment: STUDY (a study below), REF (a commit SHA of 7 to 40 hexadecimal
# digits, a branch or a tag of this repository, whose tree holds the study's
# code), ARGS (the study's arguments, separated by spaces) and SHARDS (1 to
# 60); ARGS may hold only letters, digits, spaces and , / . _ = -. A bad input is an `::error` annotation and exit status 1. Prints, also
# to $GITHUB_OUTPUT: matrix (a JSON array of the shard numbers), study, sha
# (REF resolved), ref, args (as checked) and shards.
#
# run: shard SHARD of SHARDS. Makes a git worktree of SHA in
# target/study/src, builds the study there (its target directory is this
# checkout's target/, so that the workflow's cache serves it) and runs it with
# ARGS on its share, for at most STUDY_MINUTES minutes (default 300, within
# the workflow's 330), writing target/study/out/STUDY-SHARD.csv (its rows),
# STUDY-SHARD.md (its report), STUDY-SHARD.log (its progress) and, once the
# study has finished, STUDY-SHARD.done.
#
# collect: DIR holds the shards' files (as `run` names them). Writes to OUT:
# STUDY.csv (every shard's rows under one header), STUDY.plans.tsv (likewise,
# when the shards wrote plans), STUDY-SHARD.md for each shard, STUDY-SHARD.net
# for each that wrote a network, and README.md
# (the study, its inputs from the environment: REF, SHA,
# ARGS, SHARDS, RUN_ID, and the shards whole, partial and missing). A
# `::notice` gives the rows; a `::warning` names each partial shard (rows
# without the .done mark: it failed or ran out of time; its rows are kept) and
# each missing one (no rows), either of which is also exit status 1; the files
# found are still written. Shards whose columns differ are an error.
#
# Studies:
#   oracle  The exact early game of one side alone (E072,
#           games/ice-and-fire/opening/examples/oracle.rs). ARGS: --player NAME
#           (letters, digits, _ and -), --per-seat N (1 to 500), --turns
#           T[,T...] (each 1 to 12), --cap N and --limit N (each 1 to
#           10000000), --suite PATH (a .tsv of games/ice-and-fire/openings/ at
#           SHA; default suite-v1.tsv) and --from PATH (a .tsv under
#           games/ice-and-fire/ at SHA: plans of an earlier run to start from).
#           Each shard runs on all the runner's processors and, when the
#           solver at SHA can, also writes the best plans it found,
#           STUDY-SHARD.plans.tsv.
#   playouts  Positions of the plan bot's own games, for the training of its
#           networks (games/ice-and-fire/guides/training.md). ARGS: --seed N
#           (1 to 1000000: another for each run, or its games come again),
#           --minutes M (1 to 60 a shard), --tries N (1 to 10000) and --sure N
#           (1 to 10000), the last two as the mode's own defaults; --starts
#           FILE, a .bank.gz under games/ice-and-fire/ at SHA, with --share N
#           (1 to 100): N games in a hundred begin from its positions;
#           --leaves 1: instead, positions that the bot's searches asked the
#           score of, for `fit --leaves`. The
#           positions, too large to commit, go to target/study/data, which the
#           workflow keeps for 30 days as the artifacts data-SHARD.
#   fit     Trainings of networks, one a shard. ARGS: --batch FILE, a .txt
#           under games/ice-and-fire/ at SHA, whose line SHARD (from 0) says
#           what to train: `runs=ID[,ID...]`, the runs of `playouts` to learn
#           from, then flags of `ice-and-fire-trainer fit`: --units, --steps,
#           --batch, --rate, --last-rate, --mean, --decay, --seed, --both,
#           --squared, --no-cuts, --land, --thin, --init NET and --teach NET[,NET...], alone or
#           with --beside, --leaves and --apart, where NET is RUN/SHARD, a network of an
#           earlier `fit`, read from its branch claude/study/RUN, which exists
#           once all of that run's shards have ended. Writes the
#           network too, STUDY-SHARD.net. Needs GH_TOKEN (permission actions:
#           read) and GITHUB_REPOSITORY for the positions.
#
# Exit status: 0 on success; 1 for a bad input of `plan`, a failed `run` or a
# missing shard in `collect`; 2 for a usage error.
set -euo pipefail

cd "$(dirname "$0")/.."

readonly STUDIES="oracle playouts fit factors choices"
# More shards than machines: they run in turn, in parts of about 20 minutes
# (ADR 0076).
readonly MAX_SHARDS=60
readonly WORD_RE='^[A-Za-z0-9][A-Za-z0-9_-]{0,39}$'
# The most minutes a shard's study runs: the workflow's job allows 330, and
# the build and the upload need the rest. The environment may lower it.
STUDY_MINUTES="${STUDY_MINUTES:-300}"
[[ $STUDY_MINUTES =~ ^[1-9][0-9]{0,2}$ ]] || STUDY_MINUTES=300

usage() {
  echo "usage: $0 plan | run STUDY SHA SHARD SHARDS ARGS | collect STUDY DIR OUT" >&2
  exit 2
}

# Reports a bad input or a failed step. The message may hold text of whoever
# dispatched the run: line breaks are removed so that it cannot start another
# workflow command, and it is cut.
die() {
  local message="${*//[$'\r\n']/ }"
  message="${message:0:300}"
  echo "::error title=Study::$message"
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

# Checks the words of the oracle study's ARGS at SHA and sets CHECKED to
# them, the suite always given. It runs in the caller's shell (no
# subshell), so that `die` reports the error and exits.
CHECKED=()
oracle_args() {
  local sha="$1"
  shift
  local words=("$@") kept=() flag value suite="games/ice-and-fire/openings/suite-v1.tsv" seen=" " i t
  ((${#words[@]} % 2 == 0)) || die "oracle: arguments come as --flag value pairs"
  for ((i = 0; i < ${#words[@]}; i += 2)); do
    flag="${words[i]}"
    value="${words[i + 1]}"
    [[ $seen != *" $flag "* ]] || die "oracle: $flag is given twice"
    seen+="$flag "
    case "$flag" in
    --player)
      [[ $value =~ $WORD_RE ]] || die "oracle: --player must be letters, digits, _ and - (up to 40)"
      ;;
    --per-seat)
      if ! [[ $value =~ ^[1-9][0-9]{0,2}$ ]] || ((value > 500)); then
        die "oracle: --per-seat must be a number from 1 to 500"
      fi
      ;;
    --turns)
      [[ $value =~ ^[1-9][0-9]?(,[1-9][0-9]?){0,11}$ ]] || die "oracle: --turns must be game turns from 1 to 12, separated by commas"
      for t in ${value//,/ }; do
        ((t <= 12)) || die "oracle: --turns must be game turns from 1 to 12, separated by commas"
      done
      ;;
    --cap | --limit)
      if ! [[ $value =~ ^[1-9][0-9]{0,7}$ ]] || ((value > 10000000)); then
        die "oracle: $flag must be a number from 1 to 10000000"
      fi
      ;;
    --from)
      if ! [[ $value =~ ^games/ice-and-fire/[A-Za-z0-9][A-Za-z0-9_./-]{0,199}\.tsv$ ]] || [[ $value == *..* ]]; then
        die "oracle: --from must be a .tsv under games/ice-and-fire/"
      fi
      [[ "$(git cat-file -t "$sha:$value" 2>/dev/null)" == blob ]] || die "oracle: $value does not exist at ${sha:0:7}"
      ;;
    --suite)
      if ! [[ $value =~ ^games/ice-and-fire/openings/[A-Za-z0-9][A-Za-z0-9_.-]{0,59}\.tsv$ ]] || [[ $value == *..* ]]; then
        die "oracle: --suite must be a .tsv of games/ice-and-fire/openings/"
      fi
      suite="$value"
      continue
      ;;
    *)
      die "oracle: unknown argument '$flag' (allowed: --player, --per-seat, --turns, --cap, --limit, --suite, --from)"
      ;;
    esac
    kept+=("$flag" "$value")
  done
  [[ "$(git cat-file -t "$sha:$suite" 2>/dev/null)" == blob ]] || die "oracle: $suite does not exist at ${sha:0:7}"
  git cat-file -e "$sha:games/ice-and-fire/opening/examples/oracle.rs" 2>/dev/null ||
    die "oracle: games/ice-and-fire/opening/examples/oracle.rs does not exist at ${sha:0:7}"
  CHECKED=(--suite "$suite" "${kept[@]}")
}

# Checks that $2, the value of $1, is a whole number from 1 to $3.
in_range() { # in_range <flag> <value> <most>
  if ! [[ $2 =~ ^[1-9][0-9]{0,8}$ ]] || (($2 > $3)); then
    die "$1 must be a number from 1 to $3"
  fi
}

# As oracle_args, for the study `playouts`.
playouts_args() {
  local sha="$1"
  shift
  local words=("$@") seen=" " flag value i
  ((${#words[@]} % 2 == 0)) || die "playouts: arguments come as --flag value pairs"
  for ((i = 0; i < ${#words[@]}; i += 2)); do
    flag="${words[i]}"
    value="${words[i + 1]}"
    [[ $seen != *" $flag "* ]] || die "playouts: $flag is given twice"
    seen+="$flag "
    case "$flag" in
    --seed) in_range "playouts: $flag" "$value" 1000000 ;;
    --minutes) in_range "playouts: $flag" "$value" 60 ;;
    --tries | --sure) in_range "playouts: $flag" "$value" 10000 ;;
    --share) in_range "playouts: $flag" "$value" 100 ;;
    --leaves) in_range "playouts: $flag" "$value" 1 ;;
    --starts)
      if ! [[ $value =~ ^games/ice-and-fire/[A-Za-z0-9][A-Za-z0-9_./-]{0,199}\.bank\.gz$ ]] || [[ $value == *..* ]]; then
        die "playouts: --starts must be a .bank.gz file of games/ice-and-fire/"
      fi
      git cat-file -e "$sha:$value" 2>/dev/null || die "playouts: no $value at ${sha:0:7}"
      ;;
    *) die "playouts: unknown argument '$flag' (allowed: --seed, --minutes, --tries, --sure, --starts, --share, --leaves)" ;;
    esac
  done
  [[ $seen == *" --seed "* && $seen == *" --minutes "* ]] || die "playouts: --seed and --minutes are needed"
  git cat-file -e "$sha:games/ice-and-fire/bots/plan/src/search/playouts.rs" 2>/dev/null ||
    die "playouts: the plan bot has no playouts at ${sha:0:7}"
  CHECKED=("${words[@]}")
}

# As oracle_args, for the scratch study `factors`: --seed N --minutes M.
factors_args() {
  [[ $# -eq 5 && $2 == --seed && $4 == --minutes ]] || die "factors: --seed N --minutes M"
  in_range "factors: --seed" "$3" 1000000
  in_range "factors: --minutes" "$5" 60
  shift
  CHECKED=("$@")
}

# As oracle_args, for the scratch study `choices`: --seed N --minutes M.
choices_args() { factors_args "$@"; }

# As oracle_args, for the study `fit`: the batch and each of its lines.
fit_args() {
  local sha="$1" line count=0
  shift
  if [[ $# -ne 2 || $1 != --batch ]]; then die "fit: the arguments are --batch FILE"; fi
  if ! [[ $2 =~ ^games/ice-and-fire/[A-Za-z0-9][A-Za-z0-9_./-]{0,199}\.txt$ ]] || [[ $2 == *..* ]]; then
    die "fit: --batch must be a .txt under games/ice-and-fire/"
  fi
  [[ "$(git cat-file -t "$sha:$2" 2>/dev/null)" == blob ]] || die "fit: $2 does not exist at ${sha:0:7}"
  git cat-file -e "$sha:games/ice-and-fire/trainer/Cargo.toml" 2>/dev/null ||
    die "fit: games/ice-and-fire/trainer does not exist at ${sha:0:7}"
  while IFS= read -r line || [[ -n $line ]]; do
    count=$((count + 1))
    fit_line "$count" "$line"
  done < <(git show "$sha:$2")
  FIT_LINES=$count
  CHECKED=("$@")
}

# Checks line $1 (from 1) of a batch, $2, and sets FIT_RUNS to its runs, FIT_FLAGS
# to its flags without the networks, and FIT_INIT and FIT_TEACH to these.
FIT_LINES=0 FIT_RUNS=() FIT_FLAGS=() FIT_INIT="" FIT_TEACH=""
fit_line() {
  local at="fit: line $1 of the batch" words=() flag value i seen=" "
  local net='[1-9][0-9]{5,14}/[0-9]{1,2}'
  read -r -a words <<<"$2" || true
  [[ ${words[0]:-} =~ ^runs=[1-9][0-9]{5,14}(,[1-9][0-9]{5,14}){0,9}$ ]] ||
    die "$at must begin with runs=ID[,ID...]"
  read -r -a FIT_RUNS <<<"$(tr ',' ' ' <<<"${words[0]#runs=}")"
  words=("${words[@]:1}")
  ((${#words[@]} % 2 == 0)) || die "$at: flags come as --flag value pairs"
  FIT_FLAGS=() FIT_INIT="" FIT_TEACH=""
  for ((i = 0; i < ${#words[@]}; i += 2)); do
    flag="${words[i]}"
    value="${words[i + 1]}"
    [[ $seen != *" $flag "* ]] || die "$at: $flag is given twice"
    seen+="$flag "
    case "$flag" in
    --units) [[ $value =~ ^(32|64|128|256|512|1024)$ ]] || die "$at: --units must be 32, 64, 128, 256, 512 or 1024" ;;
    --steps | --batch | --seed) in_range "$at: $flag" "$value" 10000000 ;;
    --squared | --both | --no-cuts) [[ $value =~ ^(true|false)$ ]] || die "$at: $flag must be true or false" ;;
    --beside | --decay | --land | --leaves | --apart | --thin) [[ $value =~ ^[0-9](\.[0-9]{1,6})?$ ]] || die "$at: $flag must be a number from 0 to 9" ;;
    --rate | --last-rate | --mean) [[ $value =~ ^0(\.[0-9]{1,7})?$ ]] || die "$at: $flag must be a number from 0 to 1" ;;
    --init)
      [[ $value =~ ^$net$ ]] || die "$at: --init must be RUN/SHARD"
      FIT_INIT="$value"
      continue
      ;;
    --teach)
      [[ $value =~ ^$net(,$net){0,15}$ ]] || die "$at: --teach must be RUN/SHARD[,RUN/SHARD...]"
      FIT_TEACH="$value"
      continue
      ;;
    *) die "$at: unknown flag '$flag'" ;;
    esac
    FIT_FLAGS+=("$flag" "$value")
  done
  [[ -n $FIT_TEACH || $seen != *" --beside "* ]] || die "$at: --beside needs --teach"
  [[ -n $FIT_TEACH || $seen != *" --leaves "* ]] || die "$at: --leaves needs --teach"
  [[ $seen == *" --leaves "* || $seen != *" --apart "* ]] || die "$at: --apart needs --leaves"
  for flag in --units --squared --both; do
    [[ -z $FIT_INIT || $seen != *" $flag "* ]] || die "$at: $flag comes from the network of --init"
  done
}

# Writes the network NET (RUN/SHARD) of an earlier fit to FILE, from the branch
# where its collect job committed it.
fetch_net() { # fetch_net NET FILE
  local run="${1%/*}" shard="${1#*/}" ref
  for ref in "refs/remotes/origin/claude/study/$run" "refs/heads/claude/study/$run"; do
    if git cat-file -e "$ref:study/$run/fit-$shard.net" 2>/dev/null; then
      git show "$ref:study/$run/fit-$shard.net" >"$2"
      return 0
    fi
  done
  die "fit: no network $1 (study/$run/fit-$shard.net on the branch claude/study/$run)"
}

plan() {
  local study="${STUDY:-}" ref="${REF:-}" args="${ARGS:-}" shards="${SHARDS:-}" sha words=()
  [[ " $STUDIES " == *" $study "* ]] || die "study must be one of: $STUDIES"
  if ! [[ $ref =~ ^[A-Za-z0-9][A-Za-z0-9_./-]{0,199}$ ]] || [[ $ref == *..* ]]; then
    die "ref '$ref' is not a commit, a branch or a tag"
  fi
  sha="$(resolve_ref "$ref")" || die "ref '$ref' is not a commit, a branch or a tag of this repository"
  if ! [[ $shards =~ ^[1-9][0-9]?$ ]] || ((shards > MAX_SHARDS)); then
    die "shards must be a number from 1 to $MAX_SHARDS"
  fi
  [[ $args =~ ^[A-Za-z0-9\ ,/._=-]*$ ]] || die "args may hold only letters, digits, spaces and , / . _ = -"
  read -r -a words <<<"$args" || true
  "${study}_args" "$sha" "${words[@]}"
  if [[ $study == fit ]] && ((shards > FIT_LINES)); then
    die "fit: $shards shards for the $FIT_LINES trainings of the batch"
  fi
  emit "matrix=$(seq 0 $((shards - 1)) | jq -sc .)"
  emit "study=$study"
  emit "ref=$ref"
  emit "sha=$sha"
  emit "args=${CHECKED[*]}"
  emit "shards=$shards"
}

run() {
  [[ $# -eq 5 ]] || usage
  local study="$1" sha="$2" shard="$3" shards="$4" args="$5" words=()
  [[ " $STUDIES " == *" $study "* ]] || die "bad study"
  [[ $sha =~ ^[0-9a-f]{40}$ ]] || die "bad sha"
  if ! [[ $shards =~ ^[1-9][0-9]?$ && $shard =~ ^[0-9][0-9]?$ ]] || ((shard >= shards || shards > MAX_SHARDS)); then
    die "bad shard or shards"
  fi
  # Checked again here: `run` may be called on its own.
  [[ $args =~ ^[A-Za-z0-9\ ,/._=-]*$ ]] || die "bad arguments"
  read -r -a words <<<"$args" || true
  "${study}_args" "$sha" "${words[@]}"

  local target_dir="$PWD/target" work="$PWD/target/study"
  local src="$work/src" base="$work/out/$study-$shard"
  mkdir -p "$work/out"
  if [[ -d $src ]]; then
    git worktree remove --force "$src" 2>/dev/null || rm -rf "$src"
  fi
  git worktree add --detach --quiet "$src" "$sha"
  case "$study" in
  oracle)
    (cd "$src" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p ice-and-fire-opening --example oracle)
    rm -f "$base.csv" "$base.plans.tsv" "$base.done"
    # The suite and the plans to start from are read from the worktree.
    local argv=() i
    for ((i = 0; i < ${#CHECKED[@]}; i += 2)); do
      if [[ ${CHECKED[i]} == --suite || ${CHECKED[i]} == --from ]]; then
        argv+=("${CHECKED[i]}" "$src/${CHECKED[i + 1]}")
      else
        argv+=("${CHECKED[i]}" "${CHECKED[i + 1]}")
      fi
    done
    # Stopped before the job's limit, so that the rows written so far
    # (the oracle writes each start's rows as it finishes) are still kept.
    # The best plans too, when the solver at SHA writes them (since E072's
    # follow-up; an older one stops on an option it does not know).
    if git grep -q -e '"--plans"' "$sha" -- games/ice-and-fire/opening/examples/oracle.rs; then
      argv+=(--plans "$base.plans.tsv")
    fi
    if ! timeout "$STUDY_MINUTES"m "$target_dir/release/examples/oracle" "${argv[@]}" --jobs "$(nproc)" \
      --shard "$shard/$shards" --csv "$base.csv" >"$base.md" 2>"$base.log"; then
      tail -n 20 "$base.log" >&2
      die "the oracle failed or ran out of time on shard $shard; its rows so far are kept"
    fi
    ;;
  playouts)
    (cd "$src" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p ice-and-fire-bot-plan --features analysis)
    rm -f "$base.csv" "$base.done"
    mkdir -p "$work/data"
    # Each shard has a seed of its own, so that no two play the same games.
    local flags=() at
    for ((at = 0; at < ${#CHECKED[@]}; at += 2)); do
      if [[ ${CHECKED[at]} == --seed ]]; then
        flags+=(--seed "$((CHECKED[at + 1] * 100 + shard))")
      elif [[ ${CHECKED[at]} == --starts ]]; then
        git show "$sha:${CHECKED[at + 1]}" | gunzip >"$work/starts.bank"
        flags+=(--starts "$work/starts.bank")
      else
        flags+=("${CHECKED[at]}" "${CHECKED[at + 1]}")
      fi
    done
    # Scratch (E227): each shard's bot has other networks.
    local nets=(wide=3,small=0 wide=2,small=2 wide=3,small=3)
    export KNOBS="${nets[shard % 3]}"
    echo "networks $KNOBS"
    "$target_dir/release/ice-and-fire-bot-plan" playouts --out "$work/data/playouts-$shard.bin" \
      --threads "$(nproc)" "${flags[@]}" >"$base.md"
    # `N games, N playouts, N positions`
    { echo "shard,games,playouts,positions" && sed -E "s/^([0-9]+) games, ([0-9]+) playouts, ([0-9]+) positions$/$shard,\\1,\\2,\\3/" "$base.md"; } >"$base.csv"
    ;;
  factors)
    (cd "$src" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p ice-and-fire-bot-plan --features analysis)
    rm -f "$base.csv" "$base.done"
    local scale
    scale="$(scripts/calibrate.sh ice-and-fire "$(nproc)" | sed -n 's/^TIME_SCALE=//p')"
    [[ $scale =~ ^[0-9.]+$ ]] || die "no time scale"
    CG_TIME_SCALE="$scale" "$target_dir/release/ice-and-fire-bot-plan" factors --out "$work/games.csv" \
      --seed "$((CHECKED[1] * 100 + shard))" --minutes "${CHECKED[3]}" --threads "$(nproc)" >"$base.md"
    echo "time scale $scale" >>"$base.md"
    { echo "shard,game,red,turn,ours,theirs,first,second" && sed "s/^/$shard,/" "$work/games.csv"; } >"$base.csv"
    ;;
  choices)
    (cd "$src" && CARGO_TARGET_DIR="$target_dir" cargo build --release --locked -p ice-and-fire-bot-plan --features analysis)
    rm -f "$base.csv" "$base.done"
    KNOBS=played=5 "$target_dir/release/ice-and-fire-bot-plan" choices --out "$work/plans.csv" \
      --seed "$((CHECKED[1] * 100 + shard))" --minutes "${CHECKED[3]}" --threads "$(nproc)" --tries 600 >"$base.md"
    { echo "shard,position,turn,seat,played,commands,apart,replies,own,theirs,ours,theirs2,ours2,games,won,net,m_opp,m_us,xc_opp,xc_us,opp_cut_score,opp_cut_cells,opp_cut_units,opp_cut_buildings,opp_cut_cost,opp_cut_second,opp_cut15_score,opp_cut15_cells,opp_cut15_units,opp_cut15_buildings,opp_cut15_cost,opp_cut15_second,opp_gold,opp_income,opp_cells,opp_units,opp_l2,opp_l3,opp_towers,opp_mines,opp_joints,us_cut_score,us_cut_cells,us_cut_units,us_cut_buildings,us_cut_cost,us_cut_second,us_cut15_score,us_cut15_cells,us_cut15_units,us_cut15_buildings,us_cut15_cost,us_cut15_second,us_gold,us_income,us_cells,us_units,us_l2,us_l3,us_towers,us_mines,us_joints,won2,short,long" && sed "s/^/$shard,/" "$work/plans.csv"; } >"$base.csv"
    ;;
  fit)
    fit_line "$((shard + 1))" "$(git show "$sha:${CHECKED[1]}" | sed -n "$((shard + 1))p")"
    local from net teach=()
    rm -rf "$work/data" "$work/nets"
    mkdir -p "$work/nets"
    for from in "${FIT_RUNS[@]}"; do
      gh run download "$from" --repo "$GITHUB_REPOSITORY" --pattern 'data-*' --dir "$work/data/$from"
      [[ -n "$(find "$work/data/$from" -name '*.bin' -print -quit)" ]] || die "fit: no positions in run $from"
    done
    if [[ -n $FIT_INIT ]]; then
      fetch_net "$FIT_INIT" "$work/nets/init.net"
      FIT_FLAGS+=(--init "$work/nets/init.net")
    fi
    for net in ${FIT_TEACH//,/ }; do
      fetch_net "$net" "$work/nets/${net/\//-}.net"
      teach+=("$work/nets/${net/\//-}.net")
    done
    if ((${#teach[@]})); then
      FIT_FLAGS+=(--teach "$(IFS=, && echo "${teach[*]}")")
    fi
    # With all the instructions of the runner's processor, for the products:
    # built outside target/, whose cache may be read on another processor.
    local native="${RUNNER_TEMP:-/tmp}/ice-and-fire-trainer"
    (cd "$src" && CARGO_TARGET_DIR="$native" RUSTFLAGS="-C target-cpu=native" cargo build --release --locked -p ice-and-fire-trainer)
    rm -f "$base.csv" "$base.net" "$base.done"
    if ! timeout "$STUDY_MINUTES"m "$native/release/ice-and-fire-trainer" fit --data "$work/data" --out "$base.net" \
      --threads "$(nproc)" "${FIT_FLAGS[@]}" 2>&1 | tee "$base.md"; then
      die "the training failed or ran out of time on shard $shard"
    fi
    # The last line: `score S result R[ from the teachers T points], in N s`
    { echo "shard,score,result,teachers,seconds" &&
      tail -n 1 "$base.md" | sed -E "s/^score ([0-9.]+) result ([0-9.]+)( from the teachers ([0-9.]+) points)?, in ([0-9]+) s$/$shard,\\1,\\2,\\4,\\5/"; } >"$base.csv"
    ;;
  esac
  # The mark of a whole shard: `collect` reports a shard without it as
  # partial.
  touch "$base.done"
  echo "shard $shard of $shards: $(($(wc -l <"$base.csv") - 1)) rows in $base.csv"
}

collect() {
  [[ $# -eq 3 ]] || usage
  local study="$1" dir="$2" dest="$3"
  [[ " $STUDIES " == *" $study "* ]] || die "bad study"
  [[ -d $dir ]] || die "no directory $dir"
  local shards="${SHARDS:-0}" csv="$dest/$study.csv" header="" rows=0 found=() partial=() missing=() k file
  if ! [[ $shards =~ ^[1-9][0-9]?$ ]] || ((shards > MAX_SHARDS)); then
    die "SHARDS must be a number from 1 to $MAX_SHARDS"
  fi
  mkdir -p "$dest"
  : >"$csv"
  rm -f "$dest/$study.plans.tsv"
  for ((k = 0; k < shards; k++)); do
    file="$dir/$study-$k.csv"
    # Also of a shard that failed, for its error.
    if [[ -f $dir/$study-$k.md ]]; then
      cp "$dir/$study-$k.md" "$dest/$study-$k.md"
    fi
    if [[ ! -s $file ]]; then
      missing+=("$k")
      continue
    fi
    # Rows of a shard that failed or ran out of time are kept, the shard
    # reported as partial.
    if [[ -f $dir/$study-$k.done ]]; then
      found+=("$k")
    else
      partial+=("$k")
    fi
    if [[ -z $header ]]; then
      header="$(head -n 1 "$file")"
      echo "$header" >"$csv"
    elif [[ "$(head -n 1 "$file")" != "$header" ]]; then
      die "shard $k's columns differ from the first shard's"
    fi
    tail -n +2 "$file" >>"$csv"
    rows=$((rows + $(tail -n +2 "$file" | wc -l)))
    # The shard's other table, its best plans, under one header too.
    local plans="$dir/$study-$k.plans.tsv"
    if [[ -s $plans ]]; then
      if [[ ! -s $dest/$study.plans.tsv ]]; then
        head -n 1 "$plans" >"$dest/$study.plans.tsv"
      elif [[ "$(head -n 1 "$plans")" != "$(head -n 1 "$dest/$study.plans.tsv")" ]]; then
        die "shard $k's plan columns differ from the first shard's"
      fi
      tail -n +2 "$plans" >>"$dest/$study.plans.tsv"
    fi
    if [[ -f $dir/$study-$k.net ]]; then
      cp "$dir/$study-$k.net" "$dest/$study-$k.net"
    fi
  done
  {
    echo "# Study $study, run ${RUN_ID:-local}"
    echo
    echo "Written by \`scripts/study.sh collect\` (.github/workflows/study.yml)."
    echo
    echo "- Code: ${REF:-?} at ${SHA:-?}"
    echo "- Arguments: ${ARGS:-?}"
    echo "- Shards: $shards; whole: ${found[*]:-none}; partial (failed or out of time, rows kept): ${partial[*]:-none}; missing: ${missing[*]:-none}"
    echo "- Rows: $rows in $study.csv; each shard's report in $study-K.md"
    if [[ -s $dest/$study.plans.tsv ]]; then
      echo "- Plans: $(($(wc -l <"$dest/$study.plans.tsv") - 1)) in $study.plans.tsv"
    fi
  } >"$dest/README.md"
  echo "::notice title=Study $study::$rows rows; ${#found[@]} of $shards shards whole"
  for k in "${partial[@]}"; do
    echo "::warning title=Study $study::shard $k is partial (it failed or ran out of time); its rows are kept"
  done
  for k in "${missing[@]}"; do
    echo "::warning title=Study $study::shard $k has no results (its job failed)"
  done
  ((${#partial[@]} == 0 && ${#missing[@]} == 0))
}

case "${1:-}" in
plan)
  [[ $# -eq 1 ]] || usage
  plan
  ;;
run)
  shift
  run "$@"
  ;;
collect)
  shift
  collect "$@"
  ;;
*) usage ;;
esac
