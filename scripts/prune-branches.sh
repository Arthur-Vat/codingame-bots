#!/usr/bin/env bash
# Deletes the repository's finished claude/ branches (ADR 0021, amended by
# ADR 0065), archiving some first:
#
# - claude/train/<run>, once games/<game>/training/runs/<run>/report.md is
#   in this checkout of main: deleted;
# - any other claude/ branch, once every pull request from it is closed and
#   it still points at the last one's head: deleted, with no archive, since
#   GitHub keeps a closed pull request's commits (refs/pull/<number>/head),
#   merged or not;
# - any other claude/ branch with no open pull request that is named in
#   ARCHIVE_BRANCHES, or whose head commit is older than ARCHIVE_IDLE_DAYS
#   days: merged into claude/archive by a merge that changes no files
#   (`-s ours`, so that the commits stay reachable), then deleted. The
#   archive branch is pushed once, by a plain fast-forward push, and a branch
#   is deleted only after the push succeeded and holds its head.
#
# Every other branch stays: main, branches outside claude/, the standing
# branches (claude/handoff, claude/codingame-games, claude/archive), claude/
# train branches whose report is not on main, branches with an open pull
# request, and the others unless archived. Merged branches are normally gone
# already: the repository deletes them on merge.
#
# Usage: REPO=owner/name [DRY_RUN=false] [ARCHIVE_BRANCHES="claude/a claude/b"]
#        [ARCHIVE_IDLE_DAYS=N] scripts/prune-branches.sh
# Needs the gh CLI, logged in or with GH_TOKEN, and a checkout with the full
# history and an origin that git can push to. DRY_RUN defaults to true: only
# list what would be deleted or archived; nothing is pushed. The merges are
# made in a temporary worktree, never in this checkout. Exits 2 if
# ARCHIVE_IDLE_DAYS is not a whole number.
set -euo pipefail

cd "$(dirname "$0")/.."
: "${REPO:?set REPO to owner/name}"
dry_run="${DRY_RUN:-true}"
archive_names="${ARCHIVE_BRANCHES:-}"
idle_days="${ARCHIVE_IDLE_DAYS:-}"
owner="${REPO%%/*}"
archive_branch="claude/archive"

if [[ -n $idle_days && ! $idle_days =~ ^[0-9]+$ ]]; then
  echo "ARCHIVE_IDLE_DAYS must be a whole number, got '$idle_days'" >&2
  exit 2
fi

is_standing() {
  [[ $1 == claude/handoff || $1 == claude/codingame-games || $1 == "$archive_branch" ]]
}

deleted=()
archived=()
kept=()
requested=()
# Branches to archive: name, listed sha, reason.
arch_branch=()
arch_sha=()
arch_reason=()

# A worktree of this checkout, to fetch into and merge in; it shares the
# repository's origin and credentials. Made only when archiving is asked for.
work=""
if [[ -n $archive_names || -n $idle_days ]]; then
  tmp_dir="$(mktemp -d)"
  work="$tmp_dir/worktree"
  cleanup() {
    git worktree remove --force "$work" >/dev/null 2>&1 || true
    rm -rf "$tmp_dir"
    git worktree prune
  }
  trap cleanup EXIT
  git worktree add -q --detach "$work" HEAD
  if [[ -z "$(git config user.email || true)" ]]; then
    export GIT_AUTHOR_NAME="github-actions[bot]" GIT_COMMITTER_NAME="github-actions[bot]"
    export GIT_AUTHOR_EMAIL="41898282+github-actions[bot]@users.noreply.github.com"
    export GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
  fi
  for name in $archive_names; do
    if [[ $name != claude/* ]]; then
      kept+=("$name: not a claude/ branch")
    elif is_standing "$name"; then
      kept+=("$name: standing branch")
    elif [[ $name == claude/train/* ]]; then
      kept+=("$name: a training branch is deleted once its report is on main, not archived")
    else
      requested+=("$name")
    fi
  done
fi

# Fetches a branch into the worktree and prints its head.
fetch_head() {
  git -C "$work" fetch -q origin "refs/heads/$1" </dev/null
  git -C "$work" rev-parse FETCH_HEAD
}

now="$(date +%s)"
seen=" "
while IFS=$'\t' read -r branch sha; do
  [[ $branch == claude/* ]] || continue
  seen+="$branch "
  if is_standing "$branch"; then
    kept+=("$branch: standing branch")
    continue
  fi
  if [[ $branch == claude/train/* ]]; then
    run="${branch#claude/train/}"
    if ! compgen -G "games/*/training/runs/$run/report.md" >/dev/null; then
      kept+=("$branch: its report is not on main yet")
      continue
    fi
    reason="its report is on main"
  else
    # Count, open ones, and the last one's number and head.
    read -r count open number head < <(gh api "repos/$REPO/pulls?state=all&head=$owner:$branch&per_page=100" \
      --jq 'sort_by(.number) | [length, (map(select(.state == "open")) | length), (last.number // 0), (last.head.sha // "-")] | @tsv')
    if ((open > 0)); then
      kept+=("$branch: open pull request")
      continue
    fi
    if ((count > 0)) && [[ $head == "$sha" ]]; then
      reason="#$number is closed; its commits stay in the pull request"
    else
      if ((count == 0)); then
        why="no pull request yet"
      else
        why="commits after #$number closed"
      fi
      explicit=false
      for name in "${requested[@]+"${requested[@]}"}"; do
        [[ $name == "$branch" ]] && explicit=true
      done
      if [[ $explicit == true ]]; then
        arch_branch+=("$branch")
        arch_sha+=("$sha")
        arch_reason+=("named in ARCHIVE_BRANCHES; $why")
      elif [[ -n $idle_days ]]; then
        fetched="$(fetch_head "$branch")"
        stamp="$(git -C "$work" log -1 --format=%ct "$fetched")"
        age_days=$(((now - stamp) / 86400))
        if [[ $fetched == "$sha" ]] && ((age_days > idle_days)); then
          arch_branch+=("$branch")
          arch_sha+=("$sha")
          arch_reason+=("idle for $age_days days; $why")
        else
          kept+=("$branch: $why")
        fi
      else
        kept+=("$branch: $why")
      fi
      continue
    fi
  fi
  if [[ $dry_run == true ]]; then
    deleted+=("$branch (would be deleted: $reason)")
  else
    gh api -X DELETE "repos/$REPO/git/refs/heads/$branch" >/dev/null
    deleted+=("$branch ($reason)")
  fi
done < <(gh api --paginate "repos/$REPO/branches?per_page=100" --jq '.[] | [.name, .commit.sha] | @tsv')

for name in "${requested[@]+"${requested[@]}"}"; do
  [[ $seen == *" $name "* ]] || kept+=("$name: no such branch")
done

if ((${#arch_branch[@]} > 0)); then
  if [[ $dry_run == true ]]; then
    for i in "${!arch_branch[@]}"; do
      archived+=("${arch_branch[$i]} at ${arch_sha[$i]:0:7} (would be archived, then deleted: ${arch_reason[$i]})")
    done
  else
    # Start from the archive branch, or from an empty tree if there is none.
    new_archive=false
    if git ls-remote --exit-code --heads origin "$archive_branch" >/dev/null 2>&1; then
      git -C "$work" fetch -q origin "refs/heads/$archive_branch" </dev/null
      git -C "$work" checkout -q --detach FETCH_HEAD
    else
      new_archive=true
      empty_tree="$(git -C "$work" hash-object -t tree /dev/null)"
      root="$(git -C "$work" commit-tree "$empty_tree" -m 'chore(repo): the archive of finished branches (ADR 0065)')"
      git -C "$work" checkout -q --detach "$root"
    fi
    start="$(git -C "$work" rev-parse HEAD)"
    ok=()
    for i in "${!arch_branch[@]}"; do
      branch="${arch_branch[$i]}"
      fetched="$(fetch_head "$branch")"
      if [[ $fetched != "${arch_sha[$i]}" ]]; then
        kept+=("$branch: moved while archiving")
        continue
      fi
      if ! git -C "$work" merge-base --is-ancestor "$fetched" HEAD; then
        git -C "$work" merge -q -s ours --allow-unrelated-histories --no-edit \
          -m "chore(repo): archive $branch at ${fetched:0:7}" "$fetched" >/dev/null
      fi
      ok+=("$i")
    done
    # One plain push; it fails if the archive moved meanwhile.
    if ((${#ok[@]} > 0)) && [[ $new_archive == true || $(git -C "$work" rev-parse HEAD) != "$start" ]]; then
      git -C "$work" push -q origin "HEAD:refs/heads/$archive_branch"
    fi
    for i in "${ok[@]+"${ok[@]}"}"; do
      branch="${arch_branch[$i]}"
      git -C "$work" merge-base --is-ancestor "${arch_sha[$i]}" HEAD ||
        {
          echo "error: ${arch_sha[$i]} is not in $archive_branch; $branch kept" >&2
          exit 1
        }
      gh api -X DELETE "repos/$REPO/git/refs/heads/$branch" >/dev/null
      archived+=("$branch at ${arch_sha[$i]:0:7} (${arch_reason[$i]})")
    done
  fi
fi

report() {
  echo "## Branches"
  echo
  if [[ $dry_run == true ]]; then
    echo "To delete (dry run): ${#deleted[@]}"
  else
    echo "Deleted: ${#deleted[@]}"
  fi
  for line in "${deleted[@]+"${deleted[@]}"}"; do echo "- $line"; done
  echo
  if [[ $dry_run == true ]]; then
    echo "To archive, then delete (dry run): ${#archived[@]}"
  else
    echo "Archived: ${#archived[@]}"
  fi
  for line in "${archived[@]+"${archived[@]}"}"; do echo "- $line"; done
  echo
  echo "Kept: ${#kept[@]}"
  for line in "${kept[@]+"${kept[@]}"}"; do echo "- $line"; done
}
report
if [[ -n ${GITHUB_STEP_SUMMARY:-} ]]; then
  report >>"$GITHUB_STEP_SUMMARY"
  # Job logs are not readable everywhere; an annotation is.
  summary="$(report | grep '^- ' | tr '\n' ' ')"
  echo "::notice title=Branches::${summary:-nothing to do}"
fi
