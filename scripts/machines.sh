#!/usr/bin/env bash
# Keeps machines free for pull requests while experiments run (ADR 0076). The
# screenings (screen.yml) and the studies (study.yml) hold together at most
# MACHINES of the account's concurrent jobs. A run says how many it uses, and
# its plan refuses to start when they do not fit beside the runs in progress:
# start it again once they end, or with fewer.
#
# Usage:
#   scripts/machines.sh max         prints MACHINES
#   scripts/machines.sh check N     exits 0 when N more machines fit
#
# check counts every run of the two workflows that is not over and is older
# than this one, so that of two runs started together the older one wins; a run
# started again counts all of them. A run counts for the machines its title
# announces ("... on 8 machines"; MACHINES without it), or for its jobs `Run
# (N)` or `Play (N)` that are not over when there are fewer. It reads them from
# GitHub with GH_TOKEN (permission actions: read), GITHUB_REPOSITORY,
# GITHUB_RUN_ID and GITHUB_RUN_ATTEMPT, and refuses the run when GitHub does
# not answer.
#
# Exit status: 0; 1 for a refused run; 2 for a usage error.
set -euo pipefail

# 20 jobs run at once on the account's plan; 6 are left free.
readonly MACHINES=14
readonly WORKFLOWS="screen.yml study.yml"

usage() {
  echo "usage: $0 max | check N" >&2
  exit 2
}

die() {
  echo "::error title=Machines::$*"
  echo "error: $*" >&2
  exit 1
}

# The runs that are not over and count for this one, as lines `ID ANNOUNCED`.
runs_before() {
  local workflow
  for workflow in $WORKFLOWS; do
    gh api "repos/$GITHUB_REPOSITORY/actions/workflows/$workflow/runs?per_page=100" || return 1
  done | jq -r --argjson me "$GITHUB_RUN_ID" --argjson attempt "${GITHUB_RUN_ATTEMPT:-1}" --argjson max "$MACHINES" '
    .workflow_runs[]
    | select(.status != "completed" and .id != $me and ($attempt > 1 or .id < $me))
    | "\(.id) \((.display_title | capture(" on (?<n>[0-9]{1,2}) machines$").n | tonumber) // $max)"'
}

# The machines a run holds: its long jobs that are not over, at most the number
# it announced; that number while they are not listed yet.
held() {
  local id="$1" announced="$2"
  gh api "repos/$GITHUB_REPOSITORY/actions/runs/$id/jobs?per_page=100" |
    jq --argjson announced "$announced" '
      [.jobs[] | select(.name | test("^(Run|Play) \\([0-9]+\\)$"))]
      | if length == 0 then $announced
        else [$announced, (map(select(.status != "completed")) | length)] | min end'
}

check() {
  local wanted="$1" runs id announced used=0 mine
  [[ $wanted =~ ^[1-9][0-9]?$ ]] || die "the machines must be a number from 1 to $MACHINES"
  ((wanted <= MACHINES)) || die "the machines must be a number from 1 to $MACHINES"
  [[ ${GITHUB_REPOSITORY:-} == */* && ${GITHUB_RUN_ID:-} =~ ^[0-9]+$ ]] || die "check runs in a workflow"
  runs="$(runs_before)" || die "GitHub did not list the experiments in progress: start the run again"
  while read -r id announced; do
    [[ -n $id ]] || continue
    mine="$(held "$id" "$announced")" || die "GitHub did not list the jobs of run $id: start the run again"
    echo "run $id holds $mine machines"
    used=$((used + mine))
  done <<<"$runs"
  ((used + wanted <= MACHINES)) ||
    die "$wanted machines do not fit: the experiments in progress hold $used of $MACHINES. Start the run again once they end, or with at most $((used < MACHINES ? MACHINES - used : 0))"
  echo "$wanted machines, beside $used of $MACHINES"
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
*) usage ;;
esac
