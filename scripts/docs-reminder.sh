#!/usr/bin/env bash
# PostToolUse hook of Claude's sessions (.claude/settings.json) that keeps the
# documents in mind (ADR 0075). It never refuses anything: CI's docs check
# decides. It tells the session, and says nothing when there is nothing to say:
# - after an edit of a Markdown file (Edit, Write): the problems that
#   scripts/check-docs.sh finds in that file, or in another's links to it;
# - after a `git commit` (Bash): the documents that mention a file the commit
#   changed and that the commit leaves as they were, at most MAX_DOCUMENTS.
#   Guides, READMEs and the like count, not records of the past (the journal,
#   decision records, research notes, reviews, releases, roadmaps). A document
#   mentions a file by its path from the repository's root, or, in the same
#   game's folder or studio/, by its path from there; a script by its name too.
#   Instructions (CLAUDE.md, .claude/, .github/) mostly say to run or read a
#   file, so they count only when it is gone.
#
# The commit is the newest one among the repository's worktrees, if it is less
# than RECENT seconds old: the folder a command commits in cannot always be read
# from its text. Edits made through Bash are not seen.
#
# Reads the hook's JSON (.tool_name, .tool_input, .cwd) from stdin; writes
# hookSpecificOutput.additionalContext. Always exits 0, whatever fails.
# Usage: scripts/docs-reminder.sh < hook-input.json
set -uo pipefail
trap 'exit 0' EXIT

MAX_DOCUMENTS=8
RECENT="${DOCS_REMINDER_RECENT:-60}"

say() {
  jq -cn --arg text "$1" '{hookSpecificOutput: {hookEventName: "PostToolUse", additionalContext: $text}}'
}

input="$(cat)"
tool="$(jq -r '.tool_name // ""' <<<"$input" 2>/dev/null)" || exit 0
cwd="$(jq -r '.cwd // ""' <<<"$input" 2>/dev/null)"
[[ -n $cwd ]] || cwd="$PWD"

if [[ $tool == Edit || $tool == Write ]]; then
  path="$(jq -r '.tool_input.file_path // ""' <<<"$input" 2>/dev/null)"
  [[ $path == *.md ]] || exit 0
  [[ $path == /* ]] || path="$cwd/$path"
  path="$(realpath -m -- "$path")"
  root="$(git -C "${path%/*}" rev-parse --show-toplevel 2>/dev/null)" || exit 0
  [[ -x $root/scripts/check-docs.sh ]] || exit 0
  file="${path#"$root"/}"
  found="$("$root/scripts/check-docs.sh" 2>/dev/null | awk -v a="FAIL $file:" -v b=" $file)" 'index($0, a) == 1 || index($0, b) > 0')"
  [[ -z $found ]] || say "The docs check finds about $file:"$'\n'"$found"
  exit 0
fi

[[ $tool == Bash ]] || exit 0
command="$(jq -r '.tool_input.command // ""' <<<"$input" 2>/dev/null)"
[[ $command == *git*commit* ]] || exit 0

# The worktree whose last commit is the newest.
declare -A trees=()
tree=""
while IFS= read -r line; do
  case $line in
    'worktree '*) tree="${line#worktree }" ;;
    # A branch without a commit has a HEAD of zeros.
    'HEAD '*) [[ $line =~ ^HEAD\ 0+$ ]] || trees["${line#HEAD }"]="$tree" ;;
  esac
done < <(git -C "$cwd" worktree list --porcelain 2>/dev/null)
((${#trees[@]} > 0)) || exit 0
read -r time head < <(git -C "$cwd" log --no-walk --format='%ct %H' "${!trees[@]}" 2>/dev/null | sort -rn | head -n 1)
[[ -n ${head:-} ]] && (($(date +%s) - time <= RECENT)) || exit 0
cd "${trees[$head]}" 2>/dev/null || exit 0
# A merge brings in work that was already looked at.
git rev-parse --verify --quiet 'HEAD^2' >/dev/null && exit 0

living=(':(glob)**/*.md' ':!docs/adr' ':(exclude,glob)**/ROADMAP.md' ':(exclude,glob)**/RELEASES.md' ':(exclude,glob)**/LEADERBOARD.md'
  ':(exclude,glob)games/*/journal/**' ':(exclude,glob)games/*/releases/**' ':(exclude,glob)games/*/readable/**'
  ':(exclude,glob)games/*/reviews/**' ':(exclude,glob)games/*/training/**' ':(exclude,glob)**/research/**')
instructions=(':!.claude' ':!.github' ':(exclude,glob)**/CLAUDE.md')
declare -A changed=() mentions=()
mapfile -d '' -t files < <(git show --format= --name-only --no-renames -z HEAD 2>/dev/null)
for file in "${files[@]}"; do changed["$file"]=1; done
for file in "${files[@]}"; do
  [[ $file != *.md ]] || continue
  names=("$file") folder=. skip=()
  [[ ! -e $file ]] || skip=("${instructions[@]}")
  case $file in
    scripts/*.sh) names+=("${file##*/}") ;;
    games/*/*) folder="games/$(cut -d/ -f2 <<<"$file")" ;;
    studio/*) folder=studio ;;
  esac
  # Not "Cargo.toml" alone, which names no file in particular.
  short="${file#"$folder"/}"
  while IFS=: read -r document match; do
    # The marker lines of a generated table name the script that writes it.
    [[ $match != *'<!--'* ]] || continue
    [[ -n $document && -z ${changed[$document]:-} ]] || continue
    [[ " ${mentions[$document]:-} " == *" $file "* ]] || mentions["$document"]+="${mentions[$document]:+ }$file"
  done < <(
    for name in "${names[@]}"; do
      # Whole names only: `ci.sh` is not in `mci.sh`.
      git grep -E -e "(^|[^A-Za-z0-9_./-])${name//./\\.}($|[^A-Za-z0-9_-])" -- "${living[@]}" "${skip[@]}" 2>/dev/null
    done
    if [[ $folder != . && $short == */* ]]; then
      git grep -E -e "(^|[^A-Za-z0-9_./-])${short//./\\.}($|[^A-Za-z0-9_-])" -- ":(glob)$folder/**/*.md" "${living[@]:1}" "${skip[@]}" 2>/dev/null
    fi
  )
done
((${#mentions[@]} > 0)) || exit 0
commit="$(git log -1 --format='%h (%s)')"
text="Documents that mention files of commit $commit, and that it does not change. Correct in the same pull request what is no longer true; else nothing to do."
count=0
while IFS= read -r document; do
  count=$((count + 1))
  if ((count > MAX_DOCUMENTS)); then
    text+=$'\n'"- and $((${#mentions[@]} - MAX_DOCUMENTS)) more"
    break
  fi
  text+=$'\n'"- $document: ${mentions[$document]// /, }"
done < <(printf '%s\n' "${!mentions[@]}" | sort)
say "$text"
