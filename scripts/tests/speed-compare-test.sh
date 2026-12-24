#!/usr/bin/env bash
# Tests scripts/speed-compare.sh in a stand-in repository, with a fake cargo
# whose "programs" print the figures their commit holds: the arithmetic, the
# messages, the errors and the removal of the temporary worktree. Needs git.
# Usage: scripts/tests/speed-compare-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
script="$PWD/scripts/speed-compare.sh"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset CARGO_TARGET_DIR GITHUB_STEP_SUMMARY RUSTUP_TOOLCHAIN
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=test GIT_AUTHOR_EMAIL=test@invalid
export GIT_COMMITTER_NAME=test GIT_COMMITTER_EMAIL=test@invalid
# Where the script makes its temporary folder, to see that nothing stays.
mkdir -p "$tmp_dir/bin" "$tmp_dir/tmp"

# A fake cargo: `build` writes programs that print, on each run, the next line
# of their commit's figures (times.txt or rates.txt, the last line again when
# they run out) and the commit's choices.
cat >"$tmp_dir/bin/cargo" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "$(basename "$CARGO_TARGET_DIR") ${RUSTUP_TOOLCHAIN:-none}" >>"$BUILD_LOG"
[[ ! -e fail-build ]] || { echo "error: broken" >&2; exit 101; }
out=$CARGO_TARGET_DIR/release
mkdir -p "$out/examples"
rm -f "$CARGO_TARGET_DIR"/*.n
case " $* " in
  *" --example speed "*) program=$out/examples/speed; data=rates.txt ;;
  *) program=$out/ice-and-fire-bot-plan; data=times.txt ;;
esac
cp "$data" "$program.data"
cp choices.txt "$program.choices"
cp extra.txt "$program.extra"
cat >"$program" <<'RUN'
#!/usr/bin/env bash
set -eu
echo "$(basename "$0") $*" >>"$RUN_LOG"
[[ $(head -n1 "$DATA") != crash ]] || exit 3
n=$(($(cat "$COUNT" 2>/dev/null || echo 0) + 1))
echo "$n" >"$COUNT"
value=$(sed -n "${n}p" "$DATA")
[[ -n $value ]] || value=$(tail -n1 "$DATA")
if [[ ${1:-} == speed ]]; then
  printf '| Measure | Value |\n| --- | ---: |\n| All positions, ms | %s |\n| Tries a ms | 50.0 |\n' "$value"
  while (($#)); do
    if [[ $1 == --answers ]]; then { echo "# tries 600"; cat "$CHOICES"; } >"$2"; fi
    shift
  done
else
  printf '| Engine benchmark | Result |\n| --- | --- |\n| Playouts | %s per second |\n| Moves per playout | 59.0 |\n' "$value"
  cat "$EXTRA"
fi
RUN
# The copies the script makes run from another folder: the paths are fixed here.
sed -i "2i DATA=$program.data CHOICES=$program.choices EXTRA=$program.extra COUNT=$CARGO_TARGET_DIR/$(basename "$program").n" "$program"
chmod +x "$program"
EOF
chmod +x "$tmp_dir/bin/cargo"

repo="$tmp_dir/repo"
mkdir -p "$repo/scripts" "$repo/games/ice-and-fire/bots/plan"
cp "$script" "$repo/scripts/"
git init --quiet "$repo"
echo target/ >"$repo/.gitignore"
export BUILD_LOG="$tmp_dir/builds" RUN_LOG="$tmp_dir/runs"

# Commits figures: the search's times and the engine's rates (one line a run,
# separated by spaces here), the choices (":" for a tab, "_" for a space), an
# extra row of the engine's table and the toolchain; prints the commit.
commit() { # commit <times> <rates> [<choices>] [<extra row>] [<toolchain>]
  tr ' ' '\n' <<<"$1" >"$repo/times.txt"
  tr ' ' '\n' <<<"$2" >"$repo/rates.txt"
  tr ' ' '\n' <<<"${3:-a b c}" | tr ':_' '\t ' >"$repo/choices.txt"
  echo "${4:-}" >"$repo/extra.txt"
  echo "channel = \"${5:-1.2.3}\"" >"$repo/rust-toolchain.toml"
  git -C "$repo" add -A
  git -C "$repo" commit --quiet --allow-empty -m figures
  git -C "$repo" rev-parse HEAD
}

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

# Runs the script in the stand-in repository: `output` and `status`.
compare() { # compare <arguments>...
  status=0
  : >"$BUILD_LOG"
  : >"$RUN_LOG"
  output="$(PATH="$tmp_dir/bin:$PATH" TMPDIR="$tmp_dir/tmp" "$repo/scripts/speed-compare.sh" "$@" 2>&1)" || status=$?
}

status_is() { # status_is <status> <what>
  checks=$((checks + 1))
  if ((status != $1)); then fail "$2: expected status $1, got $status: $output"; fi
}
has() { # has <what> <text>
  checks=$((checks + 1))
  if [[ $output != *"$2"* ]]; then fail "$1: the output lacks '$2': $output"; fi
}
lacks() { # lacks <what> <text>
  checks=$((checks + 1))
  if [[ $output == *"$2"* ]]; then fail "$1: the output holds '$2': $output"; fi
}
nothing_left() { # nothing_left <what>
  checks=$((checks + 1))
  if [[ $(git -C "$repo" worktree list | wc -l) != 1 || -n $(ls -A "$tmp_dir/tmp") ]]; then
    fail "$1: a worktree or a temporary folder is left: $(git -C "$repo" worktree list; ls -A "$tmp_dir/tmp")"
  fi
}

# ---- the arithmetic ----

# The base: 100 ms and 1,000 per second. This commit: times 80 to 94 ms, one a
# round in this order, so that the 4th, 8th and 12th of the ratios are 0.83,
# 0.87 and 0.91; the rate 800, so the time ratio is 1.25.
base="$(commit 100.0 1,000)"
commit "94 80 93 81 92 82 91 83 90 84 89 85 88 86 87" 800 >/dev/null
export GITHUB_STEP_SUMMARY="$tmp_dir/summary"
compare ice-and-fire "$base"
unset GITHUB_STEP_SUMMARY
status_is 0 "a comparison"
has "a comparison" "ranks 4 and 12 of the sorted ratios (96.5%)"
has "the search" "| Plan search, 600 tries | 100.0 ms | 87.0 ms | 0.870 | 0.830 to 0.910 |"
has "the engine" "| Engine: Playouts | 1000 /s | 800 /s | 1.250 | 1.250 to 1.250 |"
has "faster" "::notice title=Speed ice-and-fire::Plan search, 600 tries: time ratio 0.870 (0.830 to 0.910)"
has "slower" "::warning title=Speed ice-and-fire::Engine: Playouts: time ratio 1.250 (1.250 to 1.250)"
lacks "a figure that is no rate" "Moves per playout"
has "same choices" "Choices: same choices on all 3 positions."
checks=$((checks + 1))
if ! grep -qF '| Plan search, 600 tries |' "$tmp_dir/summary" || grep -q '^::' "$tmp_dir/summary"; then
  fail "the step summary: $(cat "$tmp_dir/summary")"
fi
nothing_left "a comparison"

# Slower by less than 3% somewhere in the interval: a notice. Other choices.
base="$(commit 100 1,000)"
commit "102 102 102 110 110 110 110 110" 1,000 "a x y" >/dev/null
compare --rounds 8 ice-and-fire "$base"
status_is 0 "eight rounds"
has "eight rounds" "ranks 1 and 8 of the sorted ratios (99.2%)"
has "an interval that reaches below 3%" "::notice title=Speed ice-and-fire::Plan search, 600 tries: time ratio 1.100 (1.020 to 1.100)"
has "other choices" "Choices: other choices on 2 of 3 positions."

# The base defaults to the merge base of HEAD and origin/main.
git -C "$repo" update-ref refs/remotes/origin/main "$base"
compare --rounds 6 ice-and-fire
status_is 0 "the default base"
has "the default base" "against $(git -C "$repo" rev-parse --short "$base")"

# A figure only one commit reports is not compared.
compare --rounds 6 uttt "$base"
status_is 0 "uttt"
has "uttt" "| Engine: Playouts | 1000 /s | 1000 /s | 1.000 | 1.000 to 1.000 |"
lacks "uttt has no choices" "Choices:"
lacks "uttt has no search" "Plan search"

# ---- the order, the arguments and the toolchain ----

base="$(commit 100 1,000 "a b c" "" 9.9.9)"
commit 100 1,000 >/dev/null
compare --rounds 6 ice-and-fire "$base"
status_is 0 "the runs"
order=""
for _ in 1 2 3; do
  order+="base-search head-search base-engine head-engine "
  order+="head-search base-search head-engine base-engine "
done
checks=$((checks + 1))
ran="$(cut -d' ' -f1 "$RUN_LOG" | tr '\n' ' ')"
if [[ $ran != "$order" ]]; then fail "the order of the runs: $ran"; fi
searched="speed --positions $(cd "$repo" && pwd -P)/games/ice-and-fire/bots/plan/speed-bank.txt --tries 600 --reps 1"
checks=$((checks + 1))
if [[ $(grep -c -- "^base-search $searched --answers " "$RUN_LOG") != 1 ||
  $(grep -c -x -- "head-search $searched" "$RUN_LOG") != 5 ||
  $(grep -c -x -- "head-engine 0.2" "$RUN_LOG") != 6 ]]; then
  fail "the arguments of the runs: $(cat "$RUN_LOG")"
fi
checks=$((checks + 1))
built="$(tr '\n' ' ' <"$BUILD_LOG")"
if [[ $built != "base 1.2.3 base 1.2.3 head 1.2.3 head 1.2.3 " ]]; then
  fail "the toolchain of the builds (this commit's, for both): $built"
fi

# ---- what is not compared ----

# Fewer answers than the base: other choices.
base="$(commit 100 1,000 "a b c")"
commit 100 1,000 "a b" >/dev/null
compare --rounds 6 ice-and-fire "$base"
has "fewer answers" "Choices: other choices on 1 of 3 positions."

# A figure only the base reports.
base="$(commit 100 1,000 "a b c" "| Gone | 5 per second |")"
commit 100 1,000 >/dev/null
compare --rounds 6 uttt "$base"
status_is 0 "a figure of one commit"
has "a figure of one commit" "| Engine: Gone | - | - | not compared | - |"
has "a figure of one commit" "Engine: Gone: not compared (not reported by both commits in every round)"

# A position left out at one commit only: the total times do not compare.
base="$(commit 100 1,000 "p:1:MOVE q:2:left_out")"
commit 50 1,000 "p:1:left_out q:2:left_out" >/dev/null
compare --rounds 6 ice-and-fire "$base"
status_is 0 "a position left out"
has "a position left out" "| Plan search, 600 tries | - | - | not compared | - |"
has "a position left out" "Search not compared: 1 position(s) left out at one commit only"
has "a position left out" "| Engine: Playouts | 1000 /s | 1000 /s | 1.000 |"
# Left out by both: compared.
base="$(commit 100 1,000 "p:1:MOVE q:2:left_out")"
commit 50 1,000 "p:1:MOVE q:2:left_out" >/dev/null
compare --rounds 6 ice-and-fire "$base"
has "left out by both" "| Plan search, 600 tries | 100.0 ms | 50.0 ms | 0.500 |"
lacks "left out by both" "not compared"

# ---- the errors ----

git -C "$repo" update-ref -d refs/remotes/origin/main
compare ice-and-fire
status_is 1 "no origin/main"
has "no origin/main" "no merge base with origin/main"

compare ice-and-fire 0123456789
status_is 1 "an unknown base"
has "an unknown base" "0123456789 is not a commit"

base="$(commit 100 1,000)"
touch "$repo/fail-build"
commit 100 1,000 >/dev/null
compare ice-and-fire "$base"
status_is 1 "a build that fails"
has "a build that fails" "cannot build the search program of head"
nothing_left "a build that fails"
rm "$repo/fail-build"

base="$(commit crash 1,000)"
commit 100 1,000 >/dev/null
compare ice-and-fire "$base"
status_is 1 "a program that fails"
has "a program that fails" "the search program of base failed"
nothing_left "a program that fails"

base="$(commit 100 none)"
compare uttt "$base"
status_is 1 "no figure"
has "no figure" "the engine program of base reported no figure"

for wrong in "" "chess" "--rounds 5 uttt" "--rounds x uttt" "--what uttt" "uttt a b"; do
  read -ra arguments <<<"$wrong"
  compare "${arguments[@]}"
  status_is 2 "usage: $wrong"
done

if ((failures > 0)); then
  echo "FAIL speed-compare: $failures of $checks checks failed" >&2
  exit 1
fi
echo "ok   speed-compare: $checks checks"
