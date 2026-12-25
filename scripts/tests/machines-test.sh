#!/usr/bin/env bash
# Tests scripts/machines.sh with a stand-in for `gh`, which answers from files:
# which runs count, what each one holds, what fits and what is refused, and
# how many machines are free, for a run that starts or grows; which
# background runs are cancelled; and that the two workflows announce their machines the way the script reads them.
# Usage: scripts/tests/machines-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
unset GH_TOKEN GITHUB_REPOSITORY GITHUB_RUN_ID GITHUB_RUN_ATTEMPT
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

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

# The stand-in: screen.yml's and study.yml's runs in $STUB/<workflow>.json, a
# run's jobs in $STUB/<id>.json; a file that is not there is a failed request.
# A POST is recorded in $STUB/posts, and refused when $STUB/refused exists.
mkdir -p "$tmp_dir/bin"
cat >"$tmp_dir/bin/gh" <<'STUB'
#!/usr/bin/env bash
if [[ $2 == -X ]]; then
  echo "$3 $4" >>"$STUB/posts"
  [[ ! -f $STUB/refused ]] || { echo "HTTP 409: Cannot cancel a workflow run that is completed" >&2; exit 1; }
  exit 0
fi
path="${2%%\?*}"
case "$path" in
*/runs) name="$(basename "$(dirname "$path")")" ;;
*/jobs) name="$(basename "$(dirname "$path")")" ;;
esac
[[ -f $STUB/$name.json ]] || { echo "HTTP 500" >&2; exit 1; }
cat "$STUB/$name.json"
STUB
chmod +x "$tmp_dir/bin/gh"

run_json() { # run_json <id> <status> <title>
  jq -nc --argjson id "$1" --arg status "$2" --arg title "$3" '{id: $id, status: $status, display_title: $title}'
}
runs() { # runs <workflow> [<run json>...]
  local workflow="$1"
  shift
  printf '%s\n' "$@" | jq -sc '{workflow_runs: .}' >"$STUB/$workflow.json"
}
jobs() { # jobs <run id> [<name>=<status>...]
  local id="$1"
  shift
  jq -nc '{jobs: [$ARGS.positional[] | split("=") | {name: .[0], status: .[1]}]}' --args "$@" >"$STUB/$id.json"
}
check() { # check <machines> [KEY=value]...: sets output, status
  local machines="$1"
  shift
  status=0
  output="$(env PATH="$tmp_dir/bin:$PATH" STUB="$STUB" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 "$@" \
    scripts/machines.sh check "$machines" 2>&1)" || status=$?
}
fresh() { # a new empty stand-in, without any run
  STUB="$(mktemp -d "$tmp_dir/stub.XXXX")"
  runs screen.yml
  runs study.yml
}

max="$(scripts/machines.sh max)"
expect "max" "$max" 16

# ---- nothing in progress ----
fresh
check 16
expect "alone: status" "$status" 0
contains "alone" "$output" "16 machines, beside 0 of 16"
check 17
expect "too many: status" "$status" 1
contains "too many" "$output" "from 1 to 16"
for bad in 0 +2 x "" "1 2" 016; do
  check "$bad"
  expect "machines '$bad': status" "$status" 1
  contains "machines '$bad'" "$output" "::error title=Machines::"
done

# ---- runs in progress ----
fresh
runs screen.yml "$(run_json 400 in_progress "Screening E221 on 6 machines")" "$(run_json 300 completed "Screening E220 on 14 machines")"
jobs 400 "Plan=completed" "Tools=in_progress"
check 10
expect "beside a run being compiled: status" "$status" 0
contains "it counts what it announced" "$output" "beside 6 of 16"
check 11
expect "one too many: status" "$status" 1
contains "one too many: what is left" "$output" "with at most 10"

runs study.yml "$(run_json 410 queued "Study oracle on 10 machines")"
jobs 410 "Plan=queued"
check 1
expect "none left: status" "$status" 1
contains "none left" "$output" "hold 16 of 16"

# A study with more parts than machines holds its machines; at its end, the
# parts that are left.
jobs 410 "Plan=completed" "Run (0)=completed" "Run (1)=in_progress" "Run (2)=queued" "Run (3)=queued" "Run (4)=queued" \
  "Run (5)=queued" "Run (6)=queued" "Run (7)=queued" "Run (8)=queued" "Run (9)=queued" \
  "Run (10)=queued" "Run (11)=queued"
check 1
contains "more parts than machines" "$output" "hold 16 of 16"
jobs 410 "Run (0)=completed" "Run (1)=completed" "Run (2)=in_progress" "Run (3)=in_progress" "Collect=queued"
check 8
expect "a study that ends: status" "$status" 0
contains "a study that ends" "$output" "beside 8 of 16"
# Parts of any name count, and a run whose parts were skipped holds none.
jobs 410 "Run (0)=completed" "Train (0)=in_progress" "Train (1)=in_progress" "Train (2)=queued" "Collect=queued"
check 7
contains "parts of another name" "$output" "beside 9 of 16"
# shellcheck disable=SC2016 # the workflow's own expression
jobs 410 'Run (${{ matrix.shard }})=completed' "Collect=queued"
check 10
contains "skipped parts" "$output" "beside 6 of 16"
# Parts that GitHub lists as one job until their number is known.
# shellcheck disable=SC2016
jobs 410 "Plan=in_progress" 'Run (${{ matrix.shard }})=queued'
check 1
contains "parts not listed one by one yet" "$output" "hold 16 of 16"
jobs 410 "Run (0)=completed" "Run (1)=completed" "Run (2)=in_progress" "Run (3)=in_progress" "Collect=queued"
# A screening that only sums up holds none.
jobs 400 "Play (0)=completed" "Play (1)=completed" "Summary=in_progress"
check 14
expect "only sums up: status" "$status" 0

# ---- which runs count ----
fresh
runs study.yml "$(run_json 600 in_progress "Study oracle on 16 machines")" "$(run_json 500 in_progress "Study oracle on 16 machines")"
jobs 600 "Plan=in_progress"
check 16
expect "a newer run and this one: status" "$status" 0
check 16 GITHUB_RUN_ATTEMPT=2
expect "started again, beside a newer run: status" "$status" 1
# Titles without the number, or with text that only looks like it.
for title in "Study" "Screening on 2 machines on x" "Screening on 200 machines"; do
  runs study.yml "$(run_json 100 in_progress "$title")"
  jobs 100 "Plan=in_progress"
  check 1
  expect "title '$title' counts for all: status" "$status" 1
done
runs study.yml "$(run_json 100 in_progress "Study")"
jobs 100 "Run (0)=in_progress" "Run (1)=in_progress"
check 14
expect "no number, two parts: status" "$status" 0

# ---- GitHub does not answer ----
rm "$STUB/100.json"
check 1
expect "no jobs: status" "$status" 1
contains "no jobs" "$output" "did not list the jobs of run 100"
# An answer that is not a list of runs, before one that is.
runs study.yml
echo '{"message": "x"}' >"$STUB/screen.yml.json"
check 1
expect "not a list of runs: status" "$status" 1
contains "not a list of runs" "$output" "did not list the experiments"
rm "$STUB/screen.yml.json"
check 1
expect "no runs: status" "$status" 1
contains "no runs" "$output" "did not list the experiments"

# ---- free machines ----
free() { # free [mine] [KEY=value]...: sets output (stdout), errors, status
  local mine=()
  if [[ ${1:-} == mine ]]; then
    mine=(mine)
    shift
  fi
  status=0
  output="$(env PATH="$tmp_dir/bin:$PATH" STUB="$STUB" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 "$@" \
    scripts/machines.sh free "${mine[@]}" 2>"$tmp_dir/errors")" || status=$?
  errors="$(cat "$tmp_dir/errors")"
}
fresh
free
expect "free, alone" "$output/$status" "16/0"
runs screen.yml "$(run_json 400 in_progress "Screening E221 on 6 machines")" "$(run_json 600 in_progress "Screening E222 on 5 machines")" \
  "$(run_json 500 in_progress "Screening E223 on 14 machines")"
jobs 400 "Plan=in_progress"
jobs 600 "Plan=in_progress"
# This run: a scout that ended, parts that play or wait, waves not listed one
# by one yet, and jobs that are no parts.
# shellcheck disable=SC2016
jobs 500 "Plan=completed" "Play (0)=completed" "Play (1)=in_progress" "Play (2)=queued" "Play (3)=in_progress" \
  "Recount 1=in_progress" 'Play (${{ matrix.runner }})=queued' '${{ format(0) }}=queued' "Summary=queued"
free
expect "free, older runs only" "$output" 10
contains "free, what it read goes to stderr" "$errors" "run 400 holds 6 machines"
free GITHUB_RUN_ATTEMPT=2
expect "free, started again" "$output" 5
free mine
expect "free, mine: the newer run and this one's parts" "$output/$status" "2/0"
contains "free, mine" "$errors" "run 600 holds 5 machines"
contains "free, mine" "$errors" "this run holds 3 machines"
status=0
output="$(env PATH="$tmp_dir/bin:$PATH" STUB="$STUB" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 scripts/machines.sh parts)" || status=$?
expect "parts" "$output/$status" "3/0"
runs study.yml "$(run_json 100 in_progress "Study on 16 machines")"
jobs 100 "Plan=in_progress"
free mine
expect "free: never below 0" "$output/$status" "0/0"
# An answer that is not JSON, or not there: refused, and nothing on stdout.
for name in screen.yml 400 500; do
  for answer in "<html>502</html>" '{"message": "x"}' ""; do
    fresh
    runs screen.yml "$(run_json 400 in_progress "Screening E221 on 6 machines")"
    jobs 400 "Plan=in_progress"
    jobs 500 "Play (1)=in_progress"
    if [[ -n $answer ]]; then echo "$answer" >"$STUB/$name.json"; else rm "$STUB/$name.json"; fi
    free mine
    expect "free, answer '$answer' for $name" "$output/$status" "/1"
    contains "free, answer '$answer' for $name" "$errors" "::error title=Machines::"
  done
done

# ---- background runs ----
ask() { # ask <command> <machines>: sets output, status; forgets the earlier POSTs
  rm -f "$STUB/posts"
  status=0
  output="$(env PATH="$tmp_dir/bin:$PATH" STUB="$STUB" GH_TOKEN=t GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=500 \
    scripts/machines.sh "$1" "$2" 2>&1)" || status=$?
}
posts() { # the ids of the runs cancelled, in order
  [[ -f $STUB/posts ]] || return 0
  sed -E 's|^POST repos/o/r/actions/runs/([0-9]+)/cancel$|\1|' "$STUB/posts" | tr '\n' ' ' | sed 's/ $//'
}
# 10 ordinary machines, and three background runs of one machine each, older
# and newer than this one.
background_runs() {
  fresh
  runs screen.yml "$(run_json 400 in_progress "Screening E221 on 10 machines")"
  runs study.yml "$(run_json 300 in_progress "Study playouts on 1 machine, background")" \
    "$(run_json 700 queued "Study playouts on 1 machines, background")" \
    "$(run_json 450 in_progress "Study playouts on 1 machines, background")"
  for id in 400 300 700 450; do jobs "$id" "Run (0)=in_progress" "Run (1)=queued"; done
  jobs 400 "Plan=in_progress"
  jobs 500 "Plan=in_progress"
}
background_runs
ask check 3
expect "room enough: status" "$status" 0
contains "room enough: they hold nothing" "$output" "beside 10 of 16"
contains "room enough: listed" "$output" "run 700 gives its machine back if needed"
expect "room enough: no cancel" "$(posts)" ""
ask check 4
expect "one too many: the newest" "$status/$(posts)" "0/700"
ask check 5
expect "two too many: newest first" "$status/$(posts)" "0/700 450"
ask check 6
expect "all of them" "$status/$(posts)" "0/700 450 300"
ask check 7
expect "ordinary runs alone leave no room: refused, nothing cancelled" "$status/$(posts)" "1/"
free
expect "free: background runs hold nothing" "$output" 6
contains "free: listed" "$errors" "run 450 gives its machine back if needed"
# A refused cancel is a warning, and counts as the run's end.
touch "$STUB/refused"
ask check 4
expect "refused cancel: status, one try" "$status/$(posts)" "0/700"
contains "refused cancel: warning" "$output" "::warning title=Machines::run 700 was not cancelled"
rm "$STUB/refused"
# A run whose parts are over holds nothing to give back.
jobs 700 "Run (0)=completed" "Collect=in_progress"
ask check 5
expect "a background run that ends is left alone" "$status/$(posts)" "0/450"
# A background run's jobs that GitHub does not list: refused, nothing cancelled.
rm "$STUB/450.json"
ask check 6
expect "no jobs of a background run: status" "$status/$(posts)" "1/"

background_runs
ask check-background 3
expect "background, fits: status" "$status" 0
contains "background, fits: counts them all" "$output" "beside 13 of 16"
ask check-background 4
expect "background, full: refused, nothing cancelled" "$status/$(posts)" "1/"
runs screen.yml "$(run_json 600 in_progress "Screening E222 on 13 machines")"
jobs 600 "Plan=in_progress"
ask check-background 1
expect "background beside a newer run: refused" "$status/$(posts)" "1/"
for bad in 0 17 x; do
  ask check-background "$bad"
  expect "check-background '$bad': status" "$status" 1
  ask room "$bad"
  expect "room '$bad': status" "$status" 1
done

# A run that grows: its parts that are not over count, and newer runs.
background_runs
jobs 500 "Play (0)=completed" "Play (1)=in_progress" "Play (2)=in_progress"
ask room 1
expect "room, enough" "$status/$(posts)" "0/"
ask room 2
expect "room, own parts counted" "$status/$(posts)" "0/700"
runs screen.yml "$(run_json 400 in_progress "Screening E221 on 10 machines")" "$(run_json 600 in_progress "Screening E222 on 2 machines")"
jobs 600 "Plan=in_progress"
ask room 2
expect "room, a newer run counted" "$status/$(posts)" "0/700 450 300"
ask room 16
expect "room, more than can fit: every background run" "$status/$(posts)" "0/700 450 300"
rm "$STUB/500.json"
ask room 1
expect "room, own jobs not listed: status" "$status/$(posts)" "1/"

# Only study.yml's runs can be background, and only with this exact ending.
fresh
runs screen.yml "$(run_json 400 in_progress "Screening E221 on 16 machines, background")"
jobs 400 "Plan=in_progress"
ask check 1
expect "a screening titled background: counted" "$status/$(posts)" "1/"
contains "a screening titled background" "$output" "run 400 holds 16 machines"
runs screen.yml
for title in "Study on 1 machines, background x" "Study on 1 machines,background" "Study, background"; do
  runs study.yml "$(run_json 100 in_progress "$title")"
  jobs 100 "Plan=in_progress"
  ask check 16
  expect "title '$title' is ordinary" "$status/$(posts)" "1/"
done
runs study.yml "$(run_json 100 completed "Study on 1 machines, background")"
ask check 16
expect "a background run that is over" "$status/$(posts)" "0/"

# ---- usage ----
for arguments in "" "max 1" "check" "check 1 2" "room" "check-background" "x" "free x" "free mine x" "parts x"; do
  status=0
  # shellcheck disable=SC2086 # split on purpose
  scripts/machines.sh $arguments >/dev/null 2>&1 || status=$?
  expect "usage '$arguments'" "$status" 2
done

# ---- the workflows ----
for workflow in screen study; do
  file=".github/workflows/$workflow.yml"
  # shellcheck disable=SC2016 # the workflow's own expression
  checks=$((checks + 1))
  ending=""
  # shellcheck disable=SC2016
  [[ $workflow != study ]] || ending='\$\{\{ inputs\.background == '\''true'\'' && '\'', background'\'' \|\| '\'''\'' \}\}'
  grep -qE '^run-name: ".* on \$\{\{ [^}]* \}\} machines'"$ending"'"$' "$file" || fail "$file: the title does not end with its machines"
  checks=$((checks + 1))
  grep -q 'scripts/machines.sh check' "$file" || fail "$file: the plan does not check its machines"
  checks=$((checks + 1))
  # shellcheck disable=SC2016
  grep -qF 'max-parallel: ${{ fromJSON(needs.plan.outputs.machines) }}' "$file" || fail "$file: no max-parallel"
  checks=$((checks + 1))
  grep -q 'name: Refuse a partial re-run' "$file" || fail "$file: a partial re-run would skip the check"
  checks=$((checks + 1))
  grep -qE '^    name: "(Run|Play) \(\$\{\{ matrix\.[a-z]+ \}\}\)"$' "$file" || fail "$file: the long jobs' names changed"
done

# The title of a background study, read back by machines.sh.
file=.github/workflows/study.yml
title="$(sed -n 's/^run-name: "\(.*\)"$/\1/p' "$file")"
title="$(sed -E 's/\$\{\{ inputs\.study \}\}/playouts/; s/\$\{\{ inputs\.machines \}\}/1/' <<<"$title")"
# What the last expression gives when true: the text between `&& '` and `'`.
suffix="$(sed -n "s/.*&& '\([^']*\)' ||.*/\1/p" <<<"$title")"
fresh
runs study.yml "$(run_json 100 in_progress "${title%%\$\{\{*}$suffix")"
jobs 100 "Run (0)=in_progress"
ask check 16
expect "the workflow's background title is read back" "$status/$(posts)" "0/100"

job_text() { # job_text <job>: its lines in study.yml
  awk -v job="  $1:" '$0 == job { on = 1; next } /^  [^ #]/ { on = 0 } on' "$file"
}
contains "the study's plan cancels" "$(job_text plan)" "actions: write"
expect "no other job does" "$(grep -c 'actions: write' "$file")" 1
# shellcheck disable=SC2016 # the workflow's own variable
contains "a background plan checks without cancelling" "$(job_text plan)" 'scripts/machines.sh check-background "$MACHINES"'
# shellcheck disable=SC2016 # the workflow's own expressions
contains "the positions are kept when cancelled" "$(job_text run)" "if: \${{ always() && env.STUDY == 'playouts' }}"
# shellcheck disable=SC2016
contains "no collection of a cancelled background run" "$(job_text collect)" "!(cancelled() && inputs.background == 'true')"

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "machines: $checks checks passed"
