#!/usr/bin/env bash
# PreToolUse hook of Claude's sessions (.claude/settings.json) for the Edit,
# Write and NotebookEdit tools. Refuses to edit a released file once it is on
# origin/main: games/<game>/releases/ and readable/ (ADR 0045), probes/ (ADR
# 0060) and calibration/ (ADR 0070), the folders scripts/check-releases.sh
# holds frozen. A file not yet on origin/main (a candidate under way) may be
# edited, as may any file outside these folders or outside a git work tree.
# Without origin/main locally, it refuses for these folders.
#
# Edits made through Bash (sed, redirections, mv) are not seen; the check of
# scripts/check-releases.sh in CI still catches them.
#
# Reads the hook's JSON (.tool_input.file_path or notebook_path, .cwd) from
# stdin. Exits 0 to allow; exits 2 with the reason on stderr to refuse. It
# refuses too when it cannot tell (no jq, unreadable input).
#
# Usage: scripts/release-guard.sh < hook-input.json
set -euo pipefail

refuse() {
  echo "Edit refused: $1" >&2
  exit 2
}

# Any other failure must refuse too: Claude Code runs the tool unless a hook
# exits with 2.
# shellcheck disable=SC2154 # rc is assigned inside the trap
trap 'rc=$?; if ((rc != 0 && rc != 2)); then echo "Edit refused: the release guard failed (status $rc)" >&2; exit 2; fi' EXIT

command -v jq >/dev/null || refuse "jq is missing, so the path cannot be read"
input="$(cat)"
# The trailing x keeps newlines at the end of the path, which $(...) would strip.
path="$(jq -j '(.tool_input | .file_path // .notebook_path | if type == "string" and . != "" then . else error("no path") end), "x"' <<<"$input" 2>/dev/null)" ||
  refuse "the hook input is unreadable or names no file"
path="${path%x}"
cwd="$(jq -r '.cwd // "" | tostring' <<<"$input" 2>/dev/null)" || refuse "the hook input is unreadable"
[[ $path == /* ]] || path="${cwd:-$PWD}/$path"
path="$(realpath -m -- "$path" && echo x)" || refuse "the path cannot be resolved"
path="${path%$'\n'x}"

# Most paths stop here, without git.
frozen='games/[^/]+/(releases|readable|probes|calibration)/'
[[ $path =~ /$frozen ]] || exit 0

dir="${path%/*}"
while [[ -n $dir && ! -d $dir ]]; do
  dir="${dir%/*}"
done
root="$(git -C "${dir:-/}" rev-parse --show-toplevel 2>/dev/null)" || exit 0
file="${path#"${root%/}"/}"
[[ $file =~ ^$frozen ]] || exit 0

git -C "$root" rev-parse --verify --quiet 'origin/main^{commit}' >/dev/null ||
  refuse "$file is in a frozen folder and origin/main is not known locally, so whether it is released cannot be told. Fetch it: git fetch origin +refs/heads/main:refs/remotes/origin/main"
if git -C "$root" cat-file -e "origin/main:$file" 2>/dev/null; then
  refuse "$file is on origin/main, and released files never change (CLAUDE.md, hard rules). A better bot is a new release (scripts/new-release.sh)."
fi
exit 0
