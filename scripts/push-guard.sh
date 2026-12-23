#!/usr/bin/env bash
# PreToolUse hook of Claude's sessions for Bash: refuses a `git push` to a branch
# whose SPRT runs, since any push cancels it (CLAUDE.md, hard rules), unless
# SPRT_RESTART=1 stands directly before `git` (a fix to the bot under test).
# It first looks up the running SPRTs (runs of sprt.yml not completed whose head
# commit adds a release since its merge base with origin/main, or is not known
# locally); with none, everything passes. While one runs, on branch B:
# - a push that names literal destinations is refused only if B is one of them;
# - else (no refspec, HEAD, a variable, --all, --mirror) it is refused if the
#   command mentions B, B is the current branch of the directory (literal -C or
#   cd, else the hook's cwd), or the destination cannot be told.
# This is plain matching, not a shell parser: while an SPRT runs, text that
# merely mentions a push (an echo, a commit message, an API body) can be refused.
# Aliases, scripts, GitHub's API and runs queued after the lookup are not seen.
# Nor are `git checkout "$B" && git push`, `git switch -`, a bare `cd`,
# `heads/claude/x`, `--git-dir` and `GIT_DIR=`.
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
cd_re="(^|[;&|"$'\n'"({]|(^|[[:space:];])(do|then|else|if))[[:blank:]]*(cd|pushd)[[:blank:]]+($arg)"

# Moves `dir` to directory $1; sets `lost` if it is not literal or not there.
go() {
  local to="${1//[\"\']/}"
  if [[ $to == *[\$\`*?~]* ]]; then
    lost=1
    return 0
  fi
  if [[ $to == /* ]]; then lost=0; else to="$dir/$to"; fi
  if [[ -d $to ]]; then dir="$to"; else lost=1; fi
}

# One entry per push: its literal destinations, and what else it pushes.
dests=() heads=() vagues=() dirs=() losts=()
rest="$cmd" before=""
while [[ $rest =~ $push_re ]]; do
  match="${BASH_REMATCH[0]}" lead="${BASH_REMATCH[1]}" trail="${BASH_REMATCH[${#BASH_REMATCH[@]} - 1]}"
  prefix="${rest%%"$match"*}"
  match="${match%"$trail"}"
  head="$before$prefix$lead" # all the text before this `git`
  before+="$prefix$match"
  rest="${rest:${#prefix}+${#match}}"
  [[ ! $head =~ (^|[[:space:]\;\&\|\(])SPRT_RESTART=1[[:blank:]]+$ ]] || continue

  dir="$cwd" lost=0 text="$head"
  while [[ $text =~ $cd_re ]]; do
    found="${BASH_REMATCH[0]}"
    go "${BASH_REMATCH[5]}"
    text="${text#*"$found"}"
  done
  if [[ $match =~ -C[[:blank:]]+($arg) ]]; then go "${BASH_REMATCH[1]}"; fi

  named=" " current=0 vague=0 positional=0 skip=0 end=0
  read -ra words <<<"${rest%%[$'\n;&|']*}" || true
  for word in ${words[@]+"${words[@]}"}; do
    if [[ $word == *[\<\>]* ]]; then # a redirection ends the arguments
      word="${word%%[<>]*}" end=1
      [[ $word == *[!0-9]* ]] || break
    fi
    [[ $word != '#'* ]] || break
    if ((skip)); then skip=0 && continue; fi
    case $word in
      -o | --push-option) skip=1 ;;
      --all | --mirror) vague=1 ;;
      -*) ;;
      *)
        positional=$((positional + 1))
        dest="${word##*:}"
        dest="${dest//[\"\'()]/}"
        dest="${dest#+}"
        dest="${dest#refs/heads/}"
        if ((positional == 1)); then # the remote
          :
        elif [[ $dest == HEAD || $dest == @ ]]; then
          current=1
        elif [[ -z $dest || $dest == *[\$\`*\{]* ]]; then
          vague=1
        else
          named+="$dest "
        fi
        ;;
    esac
    ((!end)) || break
  done
  dests+=("$named") heads+=("$current") vagues+=("$vague") dirs+=("$dir") losts+=("$lost")
done
((${#dests[@]} > 0)) || exit 0

# The one lookup: every run of sprt.yml of the hook's repository.
repo=Arthur-Vat/codingame-bots
url="$(git -C "$cwd" remote get-url origin 2>/dev/null)" || url=""
url="${url%/}"
if [[ ${url%.git} =~ (://|@).*[/:]([^/:]+/[^/:]+)$ && $url != file:* ]]; then repo="${BASH_REMATCH[2]}"; fi
json="$(timeout -k 1 "$limit" "${PUSH_GUARD_GH:-gh}" api "repos/$repo/actions/workflows/sprt.yml/runs?per_page=100" 2>/dev/null)" || json=""
runs="$(jq -ser 'if length == 1 and (.[0].workflow_runs | type) == "array" then [.[0].workflow_runs[] | select(.status != "completed") | "\(.id) \(.head_sha) \(.head_branch)"] | join("\n") else error("no runs") end' <<<"$json" 2>/dev/null)" ||
  refuse "cannot look up the running SPRTs (no gh or network, an error, over $limit s). $way"

# Where the head commits are looked at: the project when cwd is in no repository.
tree="$cwd"
git -C "$cwd" rev-parse --git-dir >/dev/null 2>&1 || tree="${CLAUDE_PROJECT_DIR:-$cwd}"

while read -r id sha branch; do
  [[ -n $id ]] || continue
  # An SPRT unless git shows that the commit adds no release.
  if base="$(git -C "$tree" merge-base origin/main "$sha" 2>/dev/null)" &&
    added="$(git -C "$tree" diff --name-only --no-renames --diff-filter=A "$base" "$sha" -- 'games/*/releases/*.rs' 2>/dev/null)" &&
    [[ -z $added ]]; then
    continue
  fi
  why="an SPRT runs on branch $branch (run $id), and any push cancels the SPRT (CLAUDE.md, hard rules). A fix to the bot under test is the exception. $way"
  for i in "${!dests[@]}"; do
    if ((!heads[i] && !vagues[i])) && [[ ${dests[i]} != " " ]]; then
      [[ ${dests[i]} != *" $branch "* ]] || refuse "$why"
      continue
    fi
    current="$(git -C "${dirs[i]}" symbolic-ref --quiet --short HEAD 2>/dev/null)" || current=""
    if [[ $cmd == *"$branch"* || $current == "$branch" ]]; then refuse "$why"; fi
    if ((losts[i] || vagues[i])) || [[ -z $current ]]; then
      refuse "$why The destination of this push cannot be told: name it, as in git push origin HEAD:claude/<branch>."
    fi
  done
done <<<"$runs"
exit 0
