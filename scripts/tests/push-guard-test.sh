#!/usr/bin/env bash
# Tests scripts/push-guard.sh with temporary git repositories and a stand-in
# gh: which commands are pushes, which branches are looked up, which runs count
# as SPRTs, the SPRT_RESTART=1 way through, and refusals when it cannot tell.
# Needs git and jq, no network.
# Usage: scripts/tests/push-guard-test.sh
# The commands under test are single-quoted on purpose.
# shellcheck disable=SC2016
set -euo pipefail

cd "$(dirname "$0")/../.."
script="$PWD/scripts/push-guard.sh"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
unset CLAUDE_PROJECT_DIR
export PUSH_GUARD_GH="$tmp_dir/gh" CALLS="$tmp_dir/calls" RUNS="$tmp_dir/runs" MODE=ok

# The stand-in gh: records the path asked for, and answers with the runs of
# $RUNS, lines of "id status head_sha head_branch".
cat >"$PUSH_GUARD_GH" <<'GH'
#!/usr/bin/env bash
echo "$2" >>"$CALLS"
case $MODE in
  error) exit 1 ;;
  garbage) echo '<html>' ;;
  empty) ;;
  object) echo '{"message":"Not Found"}' ;;
  slow) exec sleep 40 ;;
  ok) jq -Rn '{workflow_runs: [inputs | split(" ") | {id: (.[0] | tonumber), status: .[1], head_sha: .[2], head_branch: .[3]}]}' <"$RUNS" ;;
esac
GH
chmod +x "$PUSH_GUARD_GH"
checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

# check <expected status> <text the output must contain, or ""> <stdin>
check() {
  local want="$1" text="$2" input="$3" output status=0
  checks=$((checks + 1))
  : >"$CALLS"
  output="$("$script" <<<"$input" 2>&1)" || status=$?
  if ((status != want)); then
    fail "status $status, wanted $want: $input: $output"
  elif [[ $output != *"$text"* ]]; then
    fail "the output for $input lacks '$text': $output"
  fi
}

# run <expected status> <text> <command> [cwd]
run() {
  check "$1" "$2" "$(jq -cn --arg x "$3" --arg c "${4:-$repo}" '{tool_input: {command: $x}, cwd: $c}')"
}

# The number of lookups of the last check.
calls() {
  local n
  n="$(wc -l <"$CALLS")"
  checks=$((checks + 1))
  ((n == $1)) || fail "$n lookups, wanted $1: $(cat "$CALLS")"
}

repo="$tmp_dir/repo"
git init -q -b main "$repo"
commit() {
  git -C "$repo" add -A
  git -C "$repo" -c user.name=t -c user.email=t@t commit -q --allow-empty -m "$1"
}
mkdir -p "$repo/games/g/releases" "$repo/sub"
echo a >"$repo/games/g/releases/g-v001.rs"
commit base
git -C "$repo" update-ref refs/remotes/origin/main HEAD
git -C "$repo" remote add origin https://github.com/Owner/name.git
git -C "$repo" checkout -q -b docs
echo a >"$repo/sub/notes"
commit docs
docs_sha="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" checkout -q -b claude/sprt main
echo b >"$repo/games/g/releases/g-v002.rs"
commit release
sprt_sha="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" checkout -q -b claude/idle main
git clone -q "$repo" "$tmp_dir/on-sprt"
git -C "$tmp_dir/on-sprt" checkout -q claude/sprt
git -C "$tmp_dir/on-sprt" update-ref refs/remotes/origin/main "$(git -C "$repo" rev-parse main)"
git -C "$tmp_dir/on-sprt" remote set-url origin https://github.com/Owner/name.git
other="$tmp_dir/on-sprt"
mkdir -p "$repo/sub" "$other/sub"

# An SPRT runs on claude/sprt.
sprt() {
  cat >"$RUNS" <<RUNS
11 in_progress $sprt_sha claude/sprt
12 queued $docs_sha claude/docs
13 completed $sprt_sha claude/done
RUNS
}
# No SPRT runs.
none() {
  cat >"$RUNS" <<RUNS
12 queued $docs_sha claude/docs
13 completed $sprt_sha claude/sprt
RUNS
}

# No push, or one let through: no lookup.
sprt
for command in "ls" "git status" "git log --grep push" "echo push" "git stash push" "git commit -m 'push it'" \
  "SPRT_RESTART=1 git push origin claude/sprt" "cd sub && SPRT_RESTART=1 git push"; do
  run 0 "" "$command" "$other"
  calls 0
done

# Refused while the SPRT runs, from a directory on another branch; all allowed,
# after one lookup, when none runs.
refused=(
  "git push origin claude/sprt" "git push -u origin claude/sprt" "git push origin HEAD:claude/sprt"
  "git push origin x:refs/heads/claude/sprt" "git push origin +x:claude/sprt" "git push origin :claude/sprt"
  "git push origin claude/idle claude/sprt" "git push origin claude/sprt>/dev/null"
  "git push origin 'claude/sprt' 2>&1 | tail -3" "git -c a.b=c push origin claude/sprt"
  $'true\ngit push origin claude/sprt' $'git push \\\n  origin claude/sprt'
  "bash -c 'git push origin claude/sprt'" "SPRT_RESTART=1 true && git push origin claude/sprt"
  "SPRT_RESTART=1 git push origin claude/sprt && git push origin claude/sprt"
  "git -C $other push" "git -C ../on-sprt push" "cd $other && git push" "true; (cd ../on-sprt && git push)"
  'W=/path; cd "$W" && git push' 'git -C "$W" push -u origin HEAD' 'B=claude/sprt; git push origin "$B"'
  "git checkout -q claude/sprt && git push" "git switch -c claude/sprt && git push -u origin HEAD"
  'for b in a c; do git push origin $b; done' 'git push origin claude/idle "$B"' "git push --all"
  "git push --mirror origin" 'git push origin $(git branch --show-current)' "cd /no/such/dir && git push"
  "for d in $other; do cd \"\$d\" && git push; done" "{ cd $other; git push; }"
  "if cd $other; then git push; fi" "sleep 1 & cd $other && git push" "pushd $other && git push"
)
for command in "${refused[@]}"; do
  sprt
  run 2 "run 11" "$command"
  calls 1
  none
  run 0 "" "$command"
  calls 1
done
sprt
run 2 "any push cancels the SPRT" "git push origin claude/sprt"
run 2 "SPRT_RESTART=1" "git push origin claude/sprt"
grep -qx 'repos/Owner/name/actions/workflows/sprt.yml/runs?per_page=100' "$CALLS" ||
  fail "unexpected query: $(cat "$CALLS")"
run 2 "HEAD:claude/<branch>" 'cd "$W" && git push'
run 2 "HEAD:claude/<branch>" "git push" "$tmp_dir"
for command in "git push" "git push origin" "git push -o ci.skip origin" "git push origin 2>&1"; do
  run 2 "run 11" "$command" "$other"
done

# Allowed while the SPRT runs: another destination, or another current branch.
for command in 'git -C "$W" push origin HEAD:claude/handoff' "git push origin HEAD:claude/handoff" \
  "git push origin main" "git push origin claude/idle>/dev/null 2>&1" "git push origin claude/sprt:claude/idle"; do
  run 0 "" "$command" "$other"
  calls 1
done
for command in "git push" "git push origin" "git push -u origin HEAD" "cd sub && git push" "echo cd $other; git push"; do
  run 0 "" "$command"
done

# A run whose commit is unknown locally counts.
echo "14 queued 0123456789012345678901234567890123456789 claude/unknown" >"$RUNS"
run 2 "run 14" "git push origin claude/unknown"
none

# A cwd in no repository: the commits are looked at in the project.
sprt
run 2 "run 12" "git push origin claude/docs" "$tmp_dir"
CLAUDE_PROJECT_DIR="$repo" run 0 "" "git push origin claude/docs" "$tmp_dir"
CLAUDE_PROJECT_DIR="$repo" run 2 "run 11" "git push origin claude/sprt" "$tmp_dir"
none

# Failed lookups.
for mode in error garbage empty object; do
  MODE=$mode
  run 2 "SPRT_RESTART=1" "git push origin claude/idle"
done
MODE=ok
PUSH_GUARD_GH="$tmp_dir/no-gh" run 2 "cannot look up" "git push origin claude/idle"
MODE=slow
SECONDS=0
PUSH_GUARD_SECONDS=2 run 2 "cannot look up" "git push origin claude/idle"
((SECONDS < 10)) || fail "the slow lookup took $SECONDS s"
MODE=ok

# Bad input, and commands that do not parse.
check 2 "unreadable" 'not json'
check 2 "unreadable" '{"tool_input":"git push"}'
check 2 "unreadable" '{}'
check 2 "unreadable" '{"tool_input":{"command":["git push"]}}'
sprt
for command in "git push origin 'claude/sprt" 'git push origin "claude/sprt' "git push origin claude/sprt \\" \
  'git push origin claude/sprt <<' ")) git push origin claude/sprt (("; do
  run 2 "run 11" "$command"
done

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "push-guard: $checks checks passed"
