#!/usr/bin/env bash
# Compares a game's speed at this commit (the working tree) and at BASE, on one
# machine and in one run, so that the machine's noise mostly cancels. A report:
# it never fails because something is slow.
#
# Usage: scripts/speed-compare.sh [--rounds N] GAME [BASE]
#   GAME        ice-and-fire or uttt
#   BASE        a commit; by default the merge base of HEAD and origin/main
#   --rounds N  runs of each program at each commit (default 15, 6 to 999)
#
# BASE is checked out in a temporary worktree, removed on exit. The same timing
# programs are built at both commits, with the same toolchain (this commit's)
# and the release profile, in target/speed-compare/{base,head}:
#   ice-and-fire  the plan bot's search alone (`speed`, feature "analysis", 600
#                 tries a position, on this commit's speed-bank.txt: a round's
#                 figure is the total time), and the engine's speed example
#   uttt          the engine's speed example
#
# Method: the programs run one at a time, in rounds that take BASE then this
# commit, then this commit then BASE, and so on, so that a drift of the machine
# cancels. Each round gives each figure a ratio of times, this commit over BASE
# (for a rate, BASE's rate over this commit's): below 1.00 is faster. The result
# is the median of the round ratios, with the interval between the k-th and the
# (N+1-k)-th of them sorted, k being the largest rank for which the binomial
# (N, 1/2) puts the true median inside with at least 95% probability (the 4th
# and 12th of 15 rounds: 96.5%). It assumes independent rounds.
#
# Each commit runs its own copy of the engine's example: a change that edits the
# example compares different work, and its figures say nothing about speed.
#
# A position of the bank that one commit leaves out and the other times makes
# the search's total times cover different work: the search is then not compared.
#
# For ice-and-fire it also says whether both commits answer every position
# alike: a bot that chooses otherwise may rightly take another time.
#
# Prints a Markdown table (also to GITHUB_STEP_SUMMARY when set) and one
# annotation per figure: `::warning` when the whole interval is slower than BASE
# by more than 3%, else `::notice`. Exit status: 1 when something cannot be
# built or run, 2 on wrong usage, else 0.
set -euo pipefail

export LC_ALL=C

usage() {
  sed -n '/^# Usage:/,/^#   --rounds/p' "$0" | sed 's/^# \{0,1\}//' >&2
  exit 2
}

die() {
  echo "speed-compare: $*" >&2
  echo "::error title=Speed comparison::$*"
  exit 1
}

# Seconds each measure of the engines' speed examples lasts: short runs, since
# the rounds repeat them.
example_seconds=0.2
rounds=15
args=()
while (($# > 0)); do
  case $1 in
    --rounds)
      (($# >= 2)) || usage
      rounds=$2
      shift
      ;;
    -*) usage ;;
    *) args+=("$1") ;;
  esac
  shift
done
((${#args[@]} >= 1 && ${#args[@]} <= 2)) || usage
[[ $rounds =~ ^[1-9][0-9]{0,2}$ ]] || usage
((rounds >= 6)) || usage
game=${args[0]}
case $game in
  ice-and-fire) programs=(search engine) ;;
  uttt) programs=(engine) ;;
  *) usage ;;
esac

cd "$(dirname "$0")/.."
root=$PWD

if ((${#args[@]} == 2)); then
  base_ref=${args[1]}
else
  base_ref="$(git merge-base HEAD origin/main 2>/dev/null)" ||
    die "no merge base with origin/main (fetch it, or name BASE)"
fi
base="$(git rev-parse --verify --quiet "$base_ref^{commit}")" || die "$base_ref is not a commit"
head_name="$(git rev-parse --short HEAD)"
[[ -z $(git status --porcelain --untracked-files=no) ]] || head_name+=" with uncommitted changes"

# One toolchain for both, whatever BASE's rust-toolchain.toml says.
if [[ -z ${RUSTUP_TOOLCHAIN:-} && -f rust-toolchain.toml ]]; then
  channel="$(sed -n 's/^channel *= *"\([^"]*\)".*/\1/p' rust-toolchain.toml)"
  [[ -z $channel ]] || export RUSTUP_TOOLCHAIN=$channel
fi

targets=${CARGO_TARGET_DIR:-$root/target}
[[ $targets == /* ]] || targets=$root/$targets
targets=$targets/speed-compare

tmp="$(mktemp -d)"
cleanup() {
  if [[ -e $tmp/base ]]; then
    git -C "$root" worktree remove --force "$tmp/base" >/dev/null 2>&1 || true
  fi
  rm -rf "$tmp"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

git worktree add --quiet --detach "$tmp/base" "$base" >&2 || die "cannot check out $base_ref"
mkdir -p "$tmp/bin" "$tmp/figures" "$tmp/answers"

# Builds the programs of one side and copies them to $tmp/bin/<side>-<program>.
build() { # build <side> <source folder>
  local side=$1 source=$2 program built
  for program in "${programs[@]}"; do
    local -a what
    case $program in
      search)
        what=(-p "$game-bot-plan" --features analysis)
        built=$game-bot-plan
        ;;
      engine)
        what=(-p "$game-engine" --example speed)
        built=examples/speed
        ;;
    esac
    echo "speed-compare: building $program of $side" >&2
    (cd "$source" && CARGO_TARGET_DIR="$targets/$side" cargo build --release --locked "${what[@]}") >&2 ||
      die "cannot build the $program program of $side"
    cp "$targets/$side/release/$built" "$tmp/bin/$side-$program" ||
      die "the $program program of $side was not built"
  done
}
build base "$tmp/base"
build head "$root"

# Runs one program of one side and appends "figure<TAB>round<TAB>side<TAB>time
# or rate<TAB>kind" lines for the figures it reports.
run() { # run <side> <program> <round>
  local side=$1 program=$2 round=$3 out=$tmp/out
  local -a command=("$tmp/bin/$side-$program")
  case $program in
    search)
      command+=(speed --positions "$root/games/$game/bots/plan/speed-bank.txt" --tries 600 --reps 1)
      ((round > 1)) || command+=(--answers "$tmp/answers/$side")
      ;;
    engine) command+=("$example_seconds") ;;
  esac
  "${command[@]}" >"$out" || die "the $program program of $side failed"
  awk -F'|' -v program="$program" -v round="$round" -v side="$side" '
    function trim(s) { gsub(/^[ \t]+|[ \t]+$/, "", s); return s }
    NF < 3 { next }
    { name = trim($2); value = trim($3) }
    program == "search" && name == "All positions, ms" {
      printf "Plan search, 600 tries\t%s\t%s\t%s\tms\n", round, side, value; found++
    }
    program == "engine" && match(value, /[0-9][0-9,]*( iterations)? per second/) {
      rate = substr(value, RSTART, RLENGTH)
      sub(/[^0-9,].*/, "", rate); gsub(/,/, "", rate)
      printf "Engine: %s\t%s\t%s\t%s\t/s\n", name, round, side, rate; found++
    }
    END { exit !found }
  ' "$out" >>"$tmp/figures/all" || die "the $program program of $side reported no figure"
}

for ((round = 1; round <= rounds; round++)); do
  echo "speed-compare: round $round of $rounds" >&2
  if ((round % 2)); then order=(base head); else order=(head base); fi
  for program in "${programs[@]}"; do
    for side in "${order[@]}"; do
      run "$side" "$program" "$round"
    done
  done
done

choices=""
# Why the search's times cannot be compared, when they cannot.
unlike=""
if [[ $game == ice-and-fire ]]; then
  [[ -s $tmp/answers/base && -s $tmp/answers/head ]] || die "the search wrote no answers"
  choices="$(awk '
    /^#/ { next }
    FNR == NR { base[++n] = $0; next }
    { m++; if ($0 != base[m]) other++ }
    END {
      if (m < n) other += n - m
      total = m > n ? m : n
      if (other) printf "Choices: other choices on %d of %d positions.", other, total
      else printf "Choices: same choices on all %d positions.", total
    }
  ' "$tmp/answers/base" "$tmp/answers/head")"
  # The positions a commit left out: lines ending in "left out".
  for side in base head; do
    { grep $'\tleft out$' "$tmp/answers/$side" || true; } | sort >"$tmp/left-$side"
  done
  left="$(comm -3 "$tmp/left-base" "$tmp/left-head" | wc -l)"
  if ((left > 0)); then
    unlike="$left position(s) left out at one commit only"
  fi
fi

# The table on stdout, the annotations in $tmp/notes.
report="$(awk -F'\t' -v rounds="$rounds" -v notes="$tmp/notes" -v game="$game" -v unlike="$unlike" '
  function sort(a, n,    i, j, v) {
    for (i = 2; i <= n; i++) {
      v = a[i]
      for (j = i - 1; j >= 1 && a[j] > v; j--) a[j + 1] = a[j]
      a[j + 1] = v
    }
  }
  function median(a, n) { return n % 2 ? a[(n + 1) / 2] : (a[n / 2] + a[n / 2 + 1]) / 2 }
  function figure(v, kind) { return kind == "ms" ? sprintf("%.1f ms", v) : sprintf("%.0f /s", v) }
  BEGIN {
    # The largest k with 2 P(Bin(rounds, 1/2) < k) <= 0.05.
    p = 0.5 ^ rounds; below = 0; k = 0
    for (i = 0; 2 * (below + p) <= 0.05; i++) {
      below += p; k = i + 1
      p *= (rounds - i) / (i + 1)
    }
    coverage = 100 * (1 - 2 * below)
  }
  {
    if (!($1 in kind)) { names[++count] = $1; kind[$1] = $5 }
    value[$1, $3, $2] = $4
  }
  END {
    printf "Time ratios of this commit over the base, median of %d rounds; interval from ranks %d and %d of the sorted ratios (%.1f%%).\n\n", rounds, k, rounds + 1 - k, coverage
    print "| Figure | Base | This commit | Time ratio | Interval |"
    print "| --- | ---: | ---: | ---: | ---: |"
    for (f = 1; f <= count; f++) {
      name = names[f]
      n = 0
      for (r = 1; r <= rounds; r++) {
        if (!((name, "base", r) in value) || !((name, "head", r) in value)) continue
        b = value[name, "base", r] + 0; h = value[name, "head", r] + 0
        if (b <= 0 || h <= 0) continue
        n++
        bs[n] = b; hs[n] = h
        ratio[n] = kind[name] == "ms" ? h / b : b / h
      }
      if (kind[name] == "ms" && unlike != "") {
        printf "| %s | - | - | not compared | - |\n", name
        printf "::notice title=Speed %s::%s: not compared (%s)\n", game, name, unlike > notes
        continue
      }
      if (n != rounds) {
        printf "| %s | - | - | not compared | - |\n", name
        printf "::notice title=Speed %s::%s: not compared (not reported by both commits in every round)\n", game, name > notes
        continue
      }
      sort(bs, n); sort(hs, n); sort(ratio, n)
      mid = median(ratio, n); low = ratio[k]; high = ratio[n + 1 - k]
      printf "| %s | %s | %s | %.3f | %.3f to %.3f |\n", name, figure(median(bs, n), kind[name]), figure(median(hs, n), kind[name]), mid, low, high
      level = low > 1.03 ? "warning" : "notice"
      printf "::%s title=Speed %s::%s: time ratio %.3f (%.3f to %.3f) against the base\n", level, game, name, mid, low, high > notes
    }
  }
' "$tmp/figures/all")"

text="$(
  echo "## Speed of $game: $head_name against $(git rev-parse --short "$base")"
  echo
  echo "$report"
  if [[ -n $unlike ]]; then
    echo
    echo "Search not compared: $unlike, so the total times cover different work."
  fi
  if [[ -n $choices ]]; then
    echo
    echo "$choices"
  fi
)"
echo "$text"
cat "$tmp/notes"
if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
  echo "$text" >>"$GITHUB_STEP_SUMMARY"
fi
