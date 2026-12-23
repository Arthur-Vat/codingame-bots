#!/usr/bin/env bash
# PreToolUse hook of Claude's sessions for Bash: refuses a `git push` to a branch
# whose SPRT runs, since any push cancels it (CLAUDE.md, hard rules), unless
# SPRT_RESTART=1 stands directly before `git` (a fix to the bot under test).
# Plain matching, not a shell parser; pull request branches are claude/...:
# - a push's arguments run up to a newline, `;`, `&` or `|`; the claude/
#   branches they name are checked (for X:claude/B, the destination);
# - if they name no branch (or HEAD, a variable): the current branch of the
#   directory (literal -C, else the last literal cd, else the hook's cwd) and the
#   claude/ names of an earlier `git checkout` or `git switch`;
# - text that merely mentions a push may cost a lookup; --all, --mirror, aliases,
#   scripts, GitHub's API and runs queued after the lookup are not seen.
# A run of sprt.yml not completed counts if its head commit adds a release since
# its merge base with origin/main, or is not known locally.
# Exits 0 to allow, 2 (reason on stderr) to refuse, also when it cannot tell (bad
# input, failed lookup, over 15 s). For tests: PUSH_GUARD_GH, PUSH_GUARD_SECONDS.
set -euo pipefail

way="To push anyway (a fix to the bot under test), put SPRT_RESTART=1 directly before git push."
refuse() {
  echo "Push refused: $1" >&2
  exit 2
}
# shellcheck disable=SC2154 # rc is assigned inside the trap
trap 'rc=$?; if ((rc != 0 && rc != 2)); then echo "Push refused: the push guard failed (status $rc). $way" >&2; exit 2; fi' EXIT

command -v jq >/dev/null || refuse "jq is missing"
input="$(cat)"
cmd="$(jq -r '.tool_input.command | if type == "string" then . else error("none") end' <<<"$input" 2>/dev/null)" ||
  refuse "the hook input is unreadable"
cwd="$(jq -r '.cwd // "" | tostring' <<<"$input" 2>/dev/null)" || refuse "the hook input is unreadable"
cmd="${cmd//\\$'\n'/ }" # continued lines
[[ $cmd == *git*push* ]] || exit 0
[[ -n $cwd ]] || cwd="$PWD"
export LC_ALL=C
limit="${PUSH_GUARD_SECONDS:-15}"

arg="([^[:space:];&|\"']|\"[^\"]*\"|'[^']*')+"
options="([[:blank:]]+(-[Cc][[:blank:]]+$arg|-$arg))*"
push_re="(^|[^A-Za-z0-9_.-])git${options}[[:blank:]]+push([^A-Za-z0-9_.-]|$)"
cd_re="(^|[[:space:];&|(])cd[[:blank:]]+($arg)"
switch_re="git${options}[[:blank:]]+(checkout|switch)[[:blank:]]+(-[bBcC][[:blank:]]+)?[\"']?(claude/[A-Za-z0-9._/-]+)"
# Moves `dir` to directory $1 if it is literal and exists.
go() {
  local to="${1//[\"\']/}"
  [[ -n $to && $to != *[\$\`*?~]* ]] || return 0
  [[ $to == /* ]] || to="$dir/$to"
  if [[ -d $to ]]; then dir="$to"; fi
}
# Refuses if an SPRT runs on branch $1, seen from directory `dir`.
check() {
  local url repo=Arthur-Vat/codingame-bots json runs id sha base added left=$((limit - SECONDS))
  url="$(git -C "$dir" remote get-url origin 2>/dev/null)" || url=""
  url="${url%/}"
  if [[ ${url%.git} =~ (://|@).*[/:]([^/:]+/[^/:]+)$ && $url != file:* ]]; then repo="${BASH_REMATCH[2]}"; fi
  ((left > 0)) || refuse "the SPRT lookup took over $limit s. $way"
  json="$(timeout -k 1 "$left" "${PUSH_GUARD_GH:-gh}" api "repos/$repo/actions/workflows/sprt.yml/runs?branch=$(jq -rn --arg b "$1" '$b | @uri')&per_page=10" 2>/dev/null)" || json=""
  runs="$(jq -ser 'if length == 1 and (.[0].workflow_runs | type) == "array" then [.[0].workflow_runs[] | select(.status != "completed") | "\(.id) \(.head_sha)"] | join("\n") else error("no runs") end' <<<"$json" 2>/dev/null)" ||
    refuse "cannot look up the SPRT runs of branch $1 (no gh or network, an error, over $limit s). $way"
  while read -r id sha; do
    [[ -n $id ]] || continue
    # An SPRT unless git shows that the commit adds no release.
    if base="$(git -C "$dir" merge-base origin/main "$sha" 2>/dev/null)" &&
      added="$(git -C "$dir" diff --name-only --no-renames --diff-filter=A "$base" "$sha" -- 'games/*/releases/*.rs' 2>/dev/null)" &&
      [[ -z $added ]]; then
      continue
    fi
    refuse "an SPRT runs on branch $1 (run $id), and any push cancels the SPRT (CLAUDE.md, hard rules). A fix to the bot under test is the exception. $way"
  done <<<"$runs"
}

rest="$cmd" before=""
while [[ $rest =~ $push_re ]]; do
  match="${BASH_REMATCH[0]}" lead="${BASH_REMATCH[1]}" trail="${BASH_REMATCH[${#BASH_REMATCH[@]} - 1]}"
  prefix="${rest%%"$match"*}"
  match="${match%"$trail"}"
  head="$before$prefix$lead" # all the text before this `git`
  before+="$prefix$match"
  rest="${rest:${#prefix}+${#match}}"
  [[ ! $head =~ (^|[[:space:]\;\&\|\(])SPRT_RESTART=1[[:blank:]]+$ ]] || continue

  dir="$cwd" text="$head"
  while [[ $text =~ $cd_re ]]; do
    found="${BASH_REMATCH[0]}"
    go "${BASH_REMATCH[2]}"
    text="${text#*"$found"}"
  done
  if [[ $match =~ -C[[:blank:]]+($arg) ]]; then go "${BASH_REMATCH[1]}"; fi

  branches=() positional=0 explicit=0 unknown=0 skip=0
  read -ra words <<<"${rest%%[$'\n;&|']*}" || true
  for word in ${words[@]+"${words[@]}"}; do
    [[ $word != *[\<\>]* && $word != '#'* ]] || break # redirection, comment
    if ((skip)); then skip=0 && continue; fi
    case $word in
      -o | --push-option) skip=1 ;;
      -*) ;;
      *)
        positional=$((positional + 1))
        dest="${word##*:}"
        dest="${dest//[\"\'()]/}"
        dest="${dest#+}"
        dest="${dest#refs/heads/}"
        if [[ $dest =~ ^claude/[A-Za-z0-9._/-]+$ ]]; then
          branches+=("$dest")
        elif ((positional > 1)); then # the first names the remote
          if [[ $dest == HEAD || $dest == @ || $word == *[\$\`]* ]]; then unknown=1; else explicit=1; fi
        fi
        ;;
    esac
  done
  if ((${#branches[@]} == 0 && (unknown || !explicit))); then
    current="$(git -C "$dir" symbolic-ref --quiet --short HEAD 2>/dev/null)" || {
      (($? == 1)) || refuse "cannot tell the current branch of $dir. $way" # 1: detached
    }
    [[ -z $current ]] || branches+=("$current")
    text="$head"
    while [[ $text =~ $switch_re ]]; do
      found="${BASH_REMATCH[0]}"
      branches+=("${BASH_REMATCH[${#BASH_REMATCH[@]} - 1]}")
      text="${text#*"$found"}"
    done
  fi
  for branch in ${branches[@]+"${branches[@]}"}; do
    check "$branch"
  done
done
exit 0
