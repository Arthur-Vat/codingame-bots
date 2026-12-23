#!/usr/bin/env bash
# Tests scripts/push-guard.sh with temporary git repositories and a stand-in
# gh: which commands are pushes, which branches they reach, which runs count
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
export PUSH_GUARD_GH="$tmp_dir/gh" CALLS="$tmp_dir/calls" RUNS="$tmp_dir/runs" MODE=ok

# The stand-in gh: records the path asked for, and answers with the runs of
# $RUNS/<branch, URL-encoded>, lines of "id status head_sha".
cat >"$PUSH_GUARD_GH" <<'GH'
#!/usr/bin/env bash
echo "$2" >>"$CALLS"
case $MODE in
  error) exit 1 ;;
  garbage) echo '<html>' ;;
  empty) ;;
  object) echo '{"message":"Not Found"}' ;;
  slow) exec sleep 40 ;;
  ok)
    branch="${2#*branch=}"
    file="$RUNS/${branch%%&*}"
    [[ -f $file ]] || file=/dev/null
    jq -Rn '{workflow_runs: [inputs | split(" ") | {id: (.[0] | tonumber), status: .[1], head_sha: .[2]}]}' <"$file"
    ;;
esac
GH
chmod +x "$PUSH_GUARD_GH"
mkdir "$RUNS"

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
git -C "$repo" checkout -q -b idle main
git clone -q "$repo" "$tmp_dir/on-sprt"
git -C "$tmp_dir/on-sprt" checkout -q claude/sprt
git -C "$tmp_dir/on-sprt" update-ref refs/remotes/origin/main "$(git -C "$repo" rev-parse main)"

echo "11 in_progress $sprt_sha" >"$RUNS/claude%2Fsprt"
echo "12 queued $docs_sha" >"$RUNS/docs"
echo "13 completed $sprt_sha" >"$RUNS/done"
echo "14 queued 0123456789012345678901234567890123456789" >"$RUNS/unknown"

# No push: no lookup.
for command in "ls" "git status" "git log --grep push" "echo push" "git stash push" \
  "git commit -m 'git push claude/sprt'" 'echo "git push origin claude/sprt"' \
  "ls # git push origin claude/sprt" "pushd sub && git status"; do
  run 0 "" "$command" "$tmp_dir/on-sprt"
  calls 0
done

# Refspecs.
for command in "git push origin claude/sprt" "git push -u origin claude/sprt" \
  "git push origin HEAD:claude/sprt" "git push origin x:refs/heads/claude/sprt" \
  "git push origin +x:claude/sprt" "git push --force-with-lease origin claude/sprt" \
  "git push -o ci.skip origin claude/sprt" "git push origin idle claude/sprt" \
  "git push origin :claude/sprt" "git push --repo=origin claude/sprt" \
  "git push origin 'claude/sprt' 2>&1 | tail -3" "git push origin claude/sprt>/dev/null" \
  "git -c a.b=c push origin claude/sprt" "git add -A && git commit -m x && git push origin claude/sprt" \
  "true; git push origin claude/sprt" "true | git push origin claude/sprt" \
  $'true\ngit push origin claude/sprt' $'git push \\\n  origin claude/sprt' \
  "bash -c 'git push origin claude/sprt'" 'echo "$(git push origin claude/sprt)"' \
  "if true; then git push origin claude/sprt; fi" "timeout 60 git push origin claude/sprt" \
  $'cat <<E\nit\'s\nE\ngit push origin claude/sprt' $'bash <<\'E\'\ngit push origin claude/sprt\nE' \
  "git push --all" "git push origin 'refs/heads/*:refs/heads/*'"; do
  run 2 "run 11" "$command"
done
run 2 "any push cancels the SPRT" "git push origin claude/sprt"
run 2 "SPRT_RESTART=1" "git push origin claude/sprt"
grep -qx 'repos/Owner/name/actions/workflows/sprt.yml/runs?branch=claude%2Fsprt&per_page=10' "$CALLS" ||
  fail "unexpected query: $(cat "$CALLS")"

# Many heredocs and substitutions side by side do not hide a later one.
many=""
for _ in 1 2 3 4 5 6; do many+=$'cat <<E\nx\nE\necho "$(date)"\n'; done
run 2 "run 11" "${many}echo \"\$(git push origin claude/sprt)\""
run 2 "run 11" "${many}bash <<E"$'\ngit push origin claude/sprt\nE'

# The current branch of the directory pushed from.
run 0 "" "git push"
calls 1
for command in "git push" "git push origin" "git push -u origin HEAD" 'git push origin "$BRANCH"' \
  'git push -u origin $(git branch --show-current)' 'git push $REMOTE'; do
  run 2 "claude/sprt" "$command" "$tmp_dir/on-sprt"
done
run 2 "run 11" "git -C $tmp_dir/on-sprt push"
run 2 "run 11" "git -C ../on-sprt push"
run 2 "run 11" "cd $tmp_dir/on-sprt && git push"
run 2 "run 11" "cd ../on-sprt; git push"
run 0 "" "(cd ../on-sprt && ls); git push"
run 0 "" "git push origin idle" "$tmp_dir/on-sprt"
run 0 "" "git push --tags" "$tmp_dir/on-sprt"
calls 0
run 2 "run 11" 'cd "$DIR" && git push' "$tmp_dir/on-sprt"
run 2 "cannot tell the current branch" "git push" "$tmp_dir"

# Which runs are SPRTs.
run 0 "" "git push origin docs"
run 0 "" "git push origin done"
run 0 "" "git push origin main claude/handoff league-results"
calls 3
run 2 "run 14" "git push origin unknown"

# The way through.
run 0 "" "SPRT_RESTART=1 git push origin claude/sprt"
calls 0
run 0 "" "cd sub && SPRT_RESTART=1 git push origin claude/sprt"
run 2 "run 11" "SPRT_RESTART=1 git push origin claude/sprt && git push origin claude/sprt"
run 2 "run 11" "SPRT_RESTART=1 true && git push origin claude/sprt"

# Failed lookups.
for mode in error garbage empty object; do
  MODE=$mode
  run 2 "SPRT_RESTART=1" "git push origin idle"
done
MODE=ok
PUSH_GUARD_GH="$tmp_dir/no-gh" run 2 "cannot look up" "git push origin idle"
MODE=slow
SECONDS=0
PUSH_GUARD_SECONDS=2 run 2 "cannot look up" "git push origin idle"
((SECONDS < 10)) || fail "the slow lookup took $SECONDS s"
MODE=ok

# Bad input, and commands that do not parse.
check 2 "unreadable" 'not json'
check 2 "unreadable" '{"tool_input":"git push"}'
check 2 "unreadable" '{}'
check 2 "unreadable" '{"tool_input":{"command":["git push"]}}'
for command in "git push origin 'claude/sprt" 'git push origin "claude/sprt' "git push origin claude/sprt \\" \
  'git push origin claude/sprt <<' ")) git push origin claude/sprt (("; do
  run 2 "run 11" "$command"
done

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "push-guard: $checks checks passed"
