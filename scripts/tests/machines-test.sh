#!/usr/bin/env bash
# Tests scripts/machines.sh with a stand-in for `gh`, which answers from files:
# which runs count, what each one holds, what fits and what is refused, and
# how many machines are free, for a run that starts or grows; and
# that the two workflows announce their machines the way the script reads them.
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
mkdir -p "$tmp_dir/bin"
cat >"$tmp_dir/bin/gh" <<'STUB'
#!/usr/bin/env bash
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

# ---- usage ----
for arguments in "" "max 1" "check" "check 1 2" "x" "free x" "free mine x" "parts x"; do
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
  grep -qE '^run-name: ".* on \$\{\{ [^}]* \}\} machines"$' "$file" || fail "$file: the title does not end with its machines"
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

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "machines: $checks checks passed"
