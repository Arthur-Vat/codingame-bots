#!/usr/bin/env bash
# Tests scripts/prune-branches.sh (ADR 0021, 0065) with a local bare
# repository as origin and a stand-in gh that answers from fixtures and
# records the DELETE calls: the dry run does nothing; the idle rule and the
# named branches archive; standing branches and open pull requests stay; the
# archive branch is created empty, holds every archived head and is not
# merged into twice; a closed pull request's branch is deleted with no
# archive; a bad ARCHIVE_IDLE_DAYS exits with status 2.
# Usage: scripts/tests/prune-branches-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}
expect_equal() { # expect_equal <what> <expected> <got>
  checks=$((checks + 1))
  if [[ $2 != "$3" ]]; then
    fail "$1: expected '$2', got '$3'"
  fi
}

export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com
export GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com

# The stand-in gh: lists origin's branches, answers the pulls query from
# $FIXTURE (branch, count, open, number, head; tab separated), records the
# DELETE calls in $DELETES. It ignores --jq.
mkdir -p "$tmp_dir/bin"
cat >"$tmp_dir/bin/gh" <<'STUB'
#!/usr/bin/env bash
[[ $1 == api ]] || exit 1
shift
if [[ $1 == -X && $2 == DELETE ]]; then
  echo "${3#repos/o/r/git/refs/heads/}" >>"$DELETES"
  exit 0
fi
[[ $1 == --paginate ]] && shift
case "$1" in
  repos/o/r/branches*)
    git -C "$ORIGIN" for-each-ref --format='%(refname:short)	%(objectname)' refs/heads
    ;;
  repos/o/r/pulls*)
    branch="${1#*head=o:}"
    branch="${branch%%&*}"
    line="$(grep -F "$branch	" "$FIXTURE" || true)"
    if [[ -n $line ]]; then
      cut -f2- <<<"$line"
    else
      printf '0\t0\t0\t-\n'
    fi
    ;;
  *) exit 1 ;;
esac
STUB
chmod +x "$tmp_dir/bin/gh"

# A fresh origin and checkout; sets ORIGIN, FIXTURE, DELETES, repo.
setup() {
  rm -rf "$tmp_dir/origin.git" "$tmp_dir/seed" "$tmp_dir/repo"
  export ORIGIN="$tmp_dir/origin.git" FIXTURE="$tmp_dir/fixture" DELETES="$tmp_dir/deletes"
  : >"$DELETES"
  git init -q --bare -b main "$ORIGIN"
  git init -q -b main "$tmp_dir/seed"
  (
    cd "$tmp_dir/seed"
    git remote add origin "$ORIGIN"
    echo base >file
    git add file
    git commit -q -m base
    git push -q origin main
    local old_date
    old_date="$(date -d '100 days ago' --iso-8601=seconds)"
    for b in old open handoff; do
      git checkout -q -b "claude/$b" main
      echo "$b" >"$b.txt"
      git add "$b.txt"
      GIT_COMMITTER_DATE="$old_date" GIT_AUTHOR_DATE="$old_date" git commit -q -m "$b"
      git push -q origin "claude/$b"
    done
    for b in recent closed; do
      git checkout -q -b "claude/$b" main
      echo "$b" >"$b.txt"
      git add "$b.txt"
      git commit -q -m "$b"
      git push -q origin "claude/$b"
    done
  ) 2>/dev/null
  printf 'claude/open\t1\t1\t7\t%s\n' "$(git -C "$ORIGIN" rev-parse claude/open)" >"$FIXTURE"
  printf 'claude/closed\t1\t0\t5\t%s\n' "$(git -C "$ORIGIN" rev-parse claude/closed)" >>"$FIXTURE"
  git clone -q "$ORIGIN" "$tmp_dir/repo"
  mkdir -p "$tmp_dir/repo/scripts"
  cp "$repo_root/scripts/prune-branches.sh" "$tmp_dir/repo/scripts/"
}

# Runs the script in the checkout with the environment given; output to $out,
# status in $status.
run() {
  status=0
  out="$(cd "$tmp_dir/repo" && env PATH="$tmp_dir/bin:$PATH" REPO=o/r "$@" scripts/prune-branches.sh 2>&1)" || status=$?
}
head_of() { git -C "$ORIGIN" rev-parse "$1"; }
deletes() { sort "$DELETES" | tr '\n' ' '; }
is_ancestor() { git -C "$ORIGIN" merge-base --is-ancestor "$1" "$2" && echo yes || echo no; }

# Dry run: nothing pushed, nothing deleted, the report lists the plan.
setup
run DRY_RUN=true ARCHIVE_IDLE_DAYS=30 ARCHIVE_BRANCHES=claude/recent
expect_equal "dry run status" 0 "$status"
expect_equal "dry run deletes" "" "$(deletes)"
expect_equal "dry run archive branch" "" "$(git -C "$ORIGIN" branch --list claude/archive)"
grep -q 'claude/old at .*would be archived' <<<"$out" || fail "dry run should list claude/old: $out"
grep -q 'claude/recent at .*would be archived' <<<"$out" || fail "dry run should list claude/recent: $out"
grep -q 'claude/closed.*would be deleted' <<<"$out" || fail "dry run should list claude/closed: $out"
expect_equal "caller checkout has no extra worktree" 1 "$(git -C "$tmp_dir/repo" worktree list | wc -l)"

# The idle rule archives only the old branch with no pull request.
setup
old_sha="$(head_of claude/old)"
run DRY_RUN=false ARCHIVE_IDLE_DAYS=30
expect_equal "idle status" 0 "$status"
expect_equal "idle deletes" "claude/closed claude/old " "$(deletes)"
expect_equal "archive holds old" yes "$(is_ancestor "$old_sha" claude/archive)"
expect_equal "archive does not hold recent" no "$(is_ancestor "$(head_of claude/recent)" claude/archive)"
expect_equal "archive tree is empty" "$(git hash-object -t tree /dev/null)" "$(head_of 'claude/archive^{tree}')"
expect_equal "archive root message" "chore(repo): the archive of finished branches (ADR 0065)" \
  "$(git -C "$ORIGIN" log --first-parent --format=%s claude/archive | tail -n 1)"
expect_equal "archive merge message" "chore(repo): archive claude/old at ${old_sha:0:7}" \
  "$(git -C "$ORIGIN" log -1 --format=%s claude/archive)"
grep -q '^Archived: 1' <<<"$out" || fail "report should say Archived: 1: $out"
grep -q 'claude/open: open pull request' <<<"$out" || fail "open pull request should be kept: $out"
grep -q 'claude/handoff: standing branch' <<<"$out" || fail "handoff should be kept: $out"

# A second run does not merge an archived branch again, and does not push.
before="$(head_of claude/archive)"
: >"$DELETES"
run DRY_RUN=false ARCHIVE_IDLE_DAYS=30
expect_equal "second run status" 0 "$status"
expect_equal "second run leaves the archive" "$before" "$(head_of claude/archive)"
expect_equal "second run deletes again" "claude/closed claude/old " "$(deletes)"

# Named branches: the recent one is archived; standing and open ones stay.
run DRY_RUN=false "ARCHIVE_BRANCHES=claude/recent claude/handoff claude/open claude/archive main"
expect_equal "named status" 0 "$status"
expect_equal "archive holds recent" yes "$(is_ancestor "$(head_of claude/recent)" claude/archive)"
expect_equal "archive does not hold handoff" no "$(is_ancestor "$(head_of claude/handoff)" claude/archive)"
expect_equal "archive does not hold open" no "$(is_ancestor "$(head_of claude/open)" claude/archive)"
grep -q 'claude/handoff: standing branch' <<<"$out" || fail "named handoff should be kept: $out"
grep -q 'claude/open: open pull request' <<<"$out" || fail "named open should be kept: $out"
grep -q 'main: not a claude/ branch' <<<"$out" || fail "named main should be kept: $out"
grep -q 'claude/archive: standing branch' <<<"$out" || fail "named archive should be kept: $out"
case " $(deletes) " in
  *" claude/recent "*) ;;
  *) fail "claude/recent should be deleted: $(deletes)" ;;
esac
case " $(deletes) " in
  *" claude/handoff "* | *" claude/open "* | *" claude/archive "* | *" main "*) fail "kept branches deleted: $(deletes)" ;;
esac

# Without the archive options, only the closed pull request's branch goes.
setup
run DRY_RUN=false
expect_equal "plain status" 0 "$status"
expect_equal "plain deletes" "claude/closed " "$(deletes)"
expect_equal "plain archive branch" "" "$(git -C "$ORIGIN" branch --list claude/archive)"

# A bad idle number is refused before anything happens.
setup
run DRY_RUN=false ARCHIVE_IDLE_DAYS=soon
expect_equal "bad idle days status" 2 "$status"
expect_equal "bad idle days deletes" "" "$(deletes)"

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "ok   prune branches: $checks checks"
