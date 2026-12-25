#!/usr/bin/env bash
# Keeps machines free for pull requests while experiments run (ADR 0076, ADR
# 0078). The screenings (screen.yml) and the studies (study.yml) hold together
# at most MACHINES of the account's concurrent jobs. A run says how many it
# uses, and its plan refuses to start when they do not fit beside the runs in progress:
# start it again once they end, or with fewer.
#
# A run of study.yml whose title ends in `, background` fills machines that
# nothing else uses: an ordinary run that needs one cancels it.
#
# Usage:
#   scripts/machines.sh max          prints MACHINES
#   scripts/machines.sh check N      exits 0 when N more machines fit, and
#                                    makes room for them
#   scripts/machines.sh room N       makes room for N machines of a run that
#                                    grows
#   scripts/machines.sh check-background N
#                                    exits 0 when N machines of a background
#                                    run fit
#   scripts/machines.sh free [mine]  prints how many of MACHINES are free
#   scripts/machines.sh parts        prints this run's parts that are not over
#
# check counts every run of the two workflows that is not over and is older
# than this one, so that of two runs started together the older one wins; a run
# started again counts all of them. A run counts for the machines its title
# announces ("... on 8 machines"; MACHINES without it), or for its parts (the
# jobs named `Run (N)`, `Play (N)` or the like) that are not over when there are
# fewer, once GitHub lists them. The jobs that plan, compile and sum up are not
# counted. It reads GitHub with GH_TOKEN (permission actions: read; write to
# cancel),
# GITHUB_REPOSITORY, GITHUB_RUN_ID and GITHUB_RUN_ATTEMPT, and refuses the run
# when GitHub does not answer as expected.
#
# free prints one number, 0 or more, and says on stderr what it read. Without
# `mine` it is for a run that starts, and counts the runs as check does. With
# `mine` it is for a run that grows: it counts every other run that is not
# over, newer ones too, and this run's own parts that are not over (parts).
#
# Background runs hold nothing for check and free, which are called by an
# ordinary run. When the ordinary machines in use, N and the machines of the
# background runs exceed MACHINES, check then cancels background runs, the
# newest first, until it fits, without waiting for them to stop. A cancel that
# GitHub refuses (the run has just ended) is a warning. room does only that
# last step, this run's parts that are not over counted among the machines in
# use, and newer runs too. check-background is for a background run's own
# plan: it counts every run that is not over, background ones too, older or
# newer, and never cancels.
#
# Exit status: 0; 1 for a refused run; 2 for a usage error.
set -euo pipefail

# 20 jobs run at once on the account's plan; 4 are left free.
readonly MACHINES=16
readonly WORKFLOWS="screen.yml study.yml"

usage() {
  echo "usage: $0 max | check N | room N | check-background N | free [mine] | parts" >&2
  exit 2
}

# Where die writes the annotation: stderr when stdout is the answer.
exec 3>&1

die() {
  echo "::error title=Machines::$*" >&3
  echo "error: $*" >&2
  exit 1
}

# The runs that are not over and count for this one, as lines `ID ANNOUNCED
# BACKGROUND`; with `true`, the newer ones too. Background runs always count,
# and only those of study.yml can be.
runs_before() {
  local workflow all="${1:-false}"
  for workflow in $WORKFLOWS; do
    # One jq for each answer: its exit status is that of the last one it reads.
    gh api "repos/$GITHUB_REPOSITORY/actions/workflows/$workflow/runs?per_page=100" |
      jq -r --argjson me "$GITHUB_RUN_ID" --argjson attempt "${GITHUB_RUN_ATTEMPT:-1}" --argjson max "$MACHINES" --argjson all "$all" --arg workflow "$workflow" '
        .workflow_runs[]
        | select(.status != "completed" and .id != $me)
        | ((.display_title | capture(" on (?<n>[0-9]{1,2}) machines?(?<bg>, background)?$")) // {}) as $title
        | ($workflow == "study.yml" and $title.bg == ", background") as $background
        | select($background or $all or $attempt > 1 or .id < $me)
        | "\(.id) \(($title.n | if . then tonumber else null end) // $max) \($background)"' ||
      return 1
  done
}

# The machines a run holds: its parts that are not over, at most the number it
# announced; that number while the parts are not listed yet, or only as one job
# whose name still holds `${{`.
held() {
  local id="$1" announced="$2"
  gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" |
    jq --argjson announced "$announced" '
      [.jobs[] | select(.name | test("^[A-Za-z]+ \\(.+\\)$"))]
      | if length == 0 or any(.status != "completed" and (.name | contains("${{"))) then $announced
        else [$announced, (map(select(.status != "completed")) | length)] | min end'
}

# This run's parts that are not over. A job whose name still holds `${{` is not
# one yet.
parts() {
  gh api "repos/$GITHUB_REPOSITORY/actions/runs/$GITHUB_RUN_ID/jobs?per_page=100" |
    jq '[.jobs[] | select((.name | test("^[A-Za-z]+ \\(.+\\)$")) and .status != "completed"
      and (.name | contains("${{") | not))] | length'
}

in_a_workflow() {
  [[ ${GITHUB_REPOSITORY:-} == */* && ${GITHUB_RUN_ID:-} =~ ^[0-9]+$ ]] || die "$1 runs in a workflow"
}

# Sets `used` to the machines that the other ordinary runs hold, saying what
# each does, and `background` to the background runs, as `ID ANNOUNCED`, the
# newest first; with `true`, the newer ordinary runs count too.
count_others() {
  local runs id announced is_background held_by
  used=0
  background=()
  runs="$(runs_before "${1:-false}")" || die "GitHub did not list the experiments in progress: start the run again"
  runs="$(sort -rn <<<"$runs")"
  while read -r id announced is_background; do
    [[ -n $id ]] || continue
    [[ $id =~ ^[0-9]+$ ]] || die "GitHub listed a run without a number: start the run again"
    if [[ $is_background == true ]]; then
      echo "run $id gives its machine back if needed"
      background+=("$id $announced")
      continue
    fi
    held_by="$(held "$id" "$announced")" || die "GitHub did not list the jobs of run $id: start the run again"
    echo "run $id holds $held_by machines"
    used=$((used + held_by))
  done <<<"$runs"
}

# Sets `lent` to the machines that the background runs hold, and `loans` to
# them as `ID HELD`, the newest first.
count_background() {
  local run id announced held_by
  lent=0
  loans=()
  for run in "${background[@]}"; do
    read -r id announced <<<"$run"
    held_by="$(held "$id" "$announced")" || die "GitHub did not list the jobs of run $id: start the run again"
    lent=$((lent + held_by))
    loans+=("$id $held_by")
  done
}

# Cancels background runs, the newest first, until $1 machines fit beside
# `used` and those that are left.
make_room() {
  local wanted="$1" lent loans=() run id held_by answer
  count_background
  for run in "${loans[@]}"; do
    ((used + wanted + lent > MACHINES)) || break
    read -r id held_by <<<"$run"
    # One that only sums up holds no machine.
    ((held_by > 0)) || continue
    if answer="$(gh api -X POST "repos/$GITHUB_REPOSITORY/actions/runs/$id/cancel" 2>&1)"; then
      echo "run $id is cancelled: it gives $held_by machines back"
    else
      echo "::warning title=Machines::run $id was not cancelled (it may have just ended): ${answer//[$'\r\n']/ }"
    fi
    lent=$((lent - held_by))
  done
}

# This run's parts, as a number that was read.
own_parts() {
  if ! own="$(parts)" || [[ ! $own =~ ^[0-9]+$ ]]; then
    die "GitHub did not list the jobs of this run: start the run again"
  fi
}

valid_machines() {
  if ! [[ $1 =~ ^[1-9][0-9]?$ ]] || (($1 > MACHINES)); then
    die "the machines must be a number from 1 to $MACHINES"
  fi
}

# Refuses the run when $1 machines do not fit beside `used`.
must_fit() {
  ((used + $1 <= MACHINES)) ||
    die "$1 machines do not fit: the experiments in progress hold $used of $MACHINES. Start the run again once they end, or with at most $((used < MACHINES ? MACHINES - used : 0))"
  echo "$1 machines, beside $used of $MACHINES"
}

check() {
  local wanted="$1" used background=()
  valid_machines "$wanted"
  in_a_workflow check
  count_others
  must_fit "$wanted"
  make_room "$wanted"
}

check_background() {
  local wanted="$1" used background=() lent loans=()
  valid_machines "$wanted"
  in_a_workflow check-background
  count_others true
  count_background
  used=$((used + lent))
  must_fit "$wanted"
}

room() {
  local wanted="$1" used background=() own
  valid_machines "$wanted"
  in_a_workflow room
  count_others true
  own_parts
  used=$((used + own))
  make_room "$wanted"
}

free() {
  local mine="$1" used background=() own=0
  in_a_workflow free
  count_others "$mine" >&2
  if [[ $mine == true ]]; then
    own_parts
    echo "this run holds $own machines" >&2
  fi
  echo $((used + own < MACHINES ? MACHINES - used - own : 0))
}

case "${1:-}" in
max)
  [[ $# -eq 1 ]] || usage
  echo "$MACHINES"
  ;;
check)
  [[ $# -eq 2 ]] || usage
  check "$2"
  ;;
check-background)
  [[ $# -eq 2 ]] || usage
  check_background "$2"
  ;;
room)
  [[ $# -eq 2 ]] || usage
  room "$2"
  ;;
free)
  [[ $# -eq 1 || ($# -eq 2 && $2 == mine) ]] || usage
  exec 3>&2
  free "$([[ $# -eq 2 ]] && echo true || echo false)"
  ;;
parts)
  [[ $# -eq 1 ]] || usage
  exec 3>&2
  in_a_workflow parts
  own_parts
  echo "$own"
  ;;
*) usage ;;
esac
