#!/usr/bin/env bash
# Tests scripts/release-guard.sh on temporary git repositories: released files
# on origin/main are refused (through relative paths, `..`, symlinks and
# worktrees too), candidates and other paths pass, and it refuses what it
# cannot tell. Needs git and jq, no network.
# Usage: scripts/tests/release-guard-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
script="$PWD/scripts/release-guard.sh"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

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
  output="$("$script" <<<"$input" 2>&1)" || status=$?
  if ((status != want)); then
    fail "status $status, wanted $want: $input: $output"
  elif [[ $output != *"$text"* ]]; then
    fail "the output for $input lacks '$text': $output"
  fi
}

# edit <expected status> <text> <path> [cwd]
edit() {
  check "$1" "$2" "$(jq -cn --arg p "$3" --arg c "${4:-$tmp_dir}" '{tool_input: {file_path: $p}, cwd: $c}')"
}

repo="$tmp_dir/repo"
git init -q -b main "$repo"
for folder in releases readable probes calibration journal; do
  mkdir -p "$repo/games/g/$folder"
  echo old >"$repo/games/g/$folder/g-v001.rs"
done
git -C "$repo" add -A
git -C "$repo" -c user.name=t -c user.email=t@t commit -q -m base
git -C "$repo" update-ref refs/remotes/origin/main HEAD
echo new >"$repo/games/g/releases/g-v002.rs"

for folder in releases readable probes calibration; do
  edit 2 "never change" "$repo/games/g/$folder/g-v001.rs"
done
edit 2 "never change" games/g/releases/g-v001.rs "$repo"
edit 2 "never change" g-v001.rs "$repo/games/g/releases"
edit 2 "never change" "$repo/games/g/journal/../releases/g-v001.rs"
ln -s "$repo/games/g/releases/g-v001.rs" "$tmp_dir/link.rs"
ln -s "$repo/games/g/releases" "$tmp_dir/linkdir"
edit 2 "never change" "$tmp_dir/link.rs"
edit 2 "never change" "$tmp_dir/linkdir/g-v001.rs"
check 2 "never change" "{\"tool_input\":{\"notebook_path\":\"$repo/games/g/releases/g-v001.rs\"}}"
git -C "$repo" worktree add -q "$tmp_dir/tree" -b other
edit 2 "never change" "$tmp_dir/tree/games/g/releases/g-v001.rs"
git clone -q "$repo" "$tmp_dir/clone"
edit 2 "never change" "$tmp_dir/clone/games/g/probes/g-v001.rs"

edit 0 "" "$repo/games/g/releases/g-v002.rs"
edit 0 "" "$repo/games/g/releases/g-v003.rs"
edit 0 "" "$repo/games/h/releases/deep/h-v001.rs"
edit 0 "" "$repo/games/g/journal/g-v001.rs"
edit 0 "" "$repo/README.md"
edit 0 "" "$tmp_dir/plain/games/g/releases/g-v001.rs"
edit 0 "" notes.txt

git init -q -b main "$tmp_dir/bare"
edit 2 "origin/main is not known" "$tmp_dir/bare/games/g/releases/x.rs"
edit 0 "" "$tmp_dir/bare/games/g/src/x.rs"

check 2 "unreadable" 'not json'
check 2 "unreadable" '{"tool_input":"x"}'
check 2 "names no file" '{"tool_input":{}}'
check 2 "names no file" '{"tool_input":{"file_path":7}}'

if ((failures > 0)); then
  echo "$failures of $checks checks failed" >&2
  exit 1
fi
echo "release-guard: $checks checks passed"
