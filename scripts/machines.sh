#!/usr/bin/env bash
# Keeps machines free for pull requests while experiments run (ADR 0076, ADR
# 0078). The screenings (screen.yml) and the studies (study.yml) hold together
# at most MACHINES of the account's concurrent jobs. A run says how many it
# uses, and its plan refuses to start when they do not fit beside the runs in progress:
# start it again once they end, or with fewer.
#
# Usage:
#   scripts/machines.sh max          prints MACHINES
#   scripts/machines.sh check N      exits 0 when N more machines fit
#   scripts/machines.sh free [mine]  prints how many of MACHINES are free
#   scripts/machines.sh parts        prints this run's parts that are not over
#
# check counts every run of the two workflows that is not over and is older
# than this one, so that of two runs started together the older one wins; a run
# started again counts all of them. A run counts for the machines its title
# announces ("... on 8 machines"; MACHINES without it), or for its parts (the
# jobs named `Run (N)`, `Play (N)` or the like) that are not over when there are
# fewer, once GitHub lists them. The jobs that plan, compile and sum up are not
# counted. It reads GitHub with GH_TOKEN (permission actions: read),
# GITHUB_REPOSITORY, GITHUB_RUN_ID and GITHUB_RUN_ATTEMPT, and refuses the run
# when GitHub does not answer as expected.
#
# free prints one number, 0 or more, and says on stderr what it read. Without
# `mine` it is for a run that starts, and counts the runs as check does. With
# `mine` it is for a run that grows: it counts every other run that is not
# over, newer ones too, and this run's own parts that are not over (parts).
#
# Exit status: 0; 1 for a refused run; 2 for a usage error.
set -euo pipefail

# 20 jobs run at once on the account's plan; 4 are left free.
readonly MACHINES=16
readonly WORKFLOWS="screen.yml study.yml"

usage() {
  echo "usage: $0 max | check N | free [mine] | parts" >&2
  exit 2
}

# Where die writes the annotation: stderr when stdout is the answer.
exec 3>&1

die() {
  echo "::error title=Machines::$*" >&3
  echo "error: $*" >&2
  exit 1
}

# The runs that are not over and count for this one, as lines `ID ANNOUNCED`;
# with `true`, the newer ones too.
runs_before() {
  local workflow all="${1:-false}"
  for workflow in $WORKFLOWS; do
    # One jq for each answer: its exit status is that of the last one it reads.
    gh api "repos/$GITHUB_REPOSITORY/actions/workflows/$workflow/runs?per_page=100" |
      jq -r --argjson me "$GITHUB_RUN_ID" --argjson attempt "${GITHUB_RUN_ATTEMPT:-1}" --argjson max "$MACHINES" --argjson all "$all" '
        .workflow_runs[]
        | select(.status != "completed" and .id != $me and ($all or $attempt > 1 or .id < $me))
        | "\(.id) \((.display_title | capture(" on (?<n>[0-9]{1,2}) machines$").n | tonumber) // $max)"' ||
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

# Sets `used` to the machines that the other runs hold, saying what each does;
# with `true`, the newer runs count too.
count_others() {
  local runs id announced held_by
  used=0
  runs="$(runs_before "${1:-false}")" || die "GitHub did not list the experiments in progress: start the run again"
  while read -r id announced; do
    [[ -n $id ]] || continue
    held_by="$(held "$id" "$announced")" || die "GitHub did not list the jobs of run $id: start the run again"
    echo "run $id holds $held_by machines"
    used=$((used + held_by))
  done <<<"$runs"
}

# This run's parts, as a number that was read.
own_parts() {
  if ! own="$(parts)" || [[ ! $own =~ ^[0-9]+$ ]]; then
    die "GitHub did not list the jobs of this run: start the run again"
  fi
}

check() {
  local wanted="$1" used
  [[ $wanted =~ ^[1-9][0-9]?$ ]] || die "the machines must be a number from 1 to $MACHINES"
  ((wanted <= MACHINES)) || die "the machines must be a number from 1 to $MACHINES"
  in_a_workflow check
  count_others
  ((used + wanted <= MACHINES)) ||
    die "$wanted machines do not fit: the experiments in progress hold $used of $MACHINES. Start the run again once they end, or with at most $((used < MACHINES ? MACHINES - used : 0))"
  echo "$wanted machines, beside $used of $MACHINES"
}

free() {
  local mine="$1" used own=0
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
