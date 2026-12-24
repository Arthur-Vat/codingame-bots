#!/usr/bin/env bash
# Tests scripts/arena-archive.sh with a stub `gh` (canned answers per API path,
# every call logged) and a stub studio-archive (counts the distinct record
# files of its inputs): the plan of the games, the inputs gathered, the
# decision to upload, and the deletion of older archives. Needs jq, zip, unzip
# and git.
# Usage: scripts/tests/arena-archive-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset GITHUB_ACTIONS GITHUB_OUTPUT GITHUB_STEP_SUMMARY RUNNER_TEMP EVENT_NAME ADDING HEAD_SHA DRY_RUN GAME_INPUT LEAGUE_RUN LEAGUE_NIGHTLY

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}

# ---- the stubs ----

stub="$tmp_dir/stub"
mkdir -p "$stub/bin"

# gh api [--paginate] [-X METHOD] PATH: prints the canned answer for PATH
# (file api/<PATH with / ? & = replaced by _>), or the zip zip/<id>.zip for
# artifacts/<id>/zip; fails for a path without answer.
cat >"$stub/bin/gh" <<'EOF'
#!/usr/bin/env bash
echo "gh $*" >>"$STUB/gh.log"
[[ $1 == api ]] || { echo "stub gh: only api" >&2; exit 1; }
shift
method=GET
path=""
while (($#)); do
  case $1 in
    --paginate) ;;
    -X) method=$2; shift ;;
    *) path=$1 ;;
  esac
  shift
done
if [[ $method == DELETE ]]; then exit 0; fi
if [[ $path =~ /artifacts/([0-9]+)/zip$ ]]; then
  zip="$STUB/zip/${BASH_REMATCH[1]}.zip"
  [[ -f $zip ]] || { echo "stub gh: no zip $zip" >&2; exit 1; }
  cat "$zip"
  exit 0
fi
key="$(printf '%s' "$path" | tr '/?&=' '____')"
file="$STUB/api/$key.json"
[[ -f $file ]] || { echo "stub gh: no answer for $path" >&2; exit 1; }
cat "$file"
# A canned answer for the next request only, then on.
if [[ -f $file.next ]]; then mv "$file.next" "$file"; fi
EOF

# studio-archive [--game G] --out DIR INPUT...: one row and one record file per
# distinct record file name under the inputs; fails when STUB_TOOL_FAIL is set.
cat >"$stub/bin/studio-archive" <<'EOF'
#!/usr/bin/env bash
echo "studio-archive $*" >>"$STUB/tool.log"
[[ -z ${STUB_TOOL_FAIL:-} ]] || exit 1
out=""
while (($#)); do
  case $1 in
    --game) shift 2 ;;
    --out) out=$2; shift 2 ;;
    *) break ;;
  esac
done
[[ -n $out ]] || exit 2
mkdir -p "$out/records"
for input in "$@"; do
  while IFS= read -r file; do
    cp "$file" "$out/records/$(basename "$file")"
  done < <(find "$input" -name '*.json' ! -name index.json)
done
ids=$(find "$out/records" -name '*.json' -printf '%f\n' | sed 's/\.json$//' | sort)
jq -n --arg ids "$ids" '{format: 1, rows: ($ids | split("\n") | map(select(. != "") | {id: .}))}' >"$out/index.json"
EOF
chmod +x "$stub/bin/gh" "$stub/bin/studio-archive"
export STUB="$stub"
export PATH="$stub/bin:$PATH"

# Starts a case: empty canned answers, no calls logged, new output files.
begin() {
  rm -rf "$stub/api" "$stub/zip" "$stub/gh.log" "$stub/tool.log" "$tmp_dir/work" "$tmp_dir/out" "$tmp_dir/summary"
  mkdir -p "$stub/api" "$stub/zip"
  touch "$stub/gh.log" "$tmp_dir/out" "$tmp_dir/summary"
  unset STUB_TOOL_FAIL
}

# canned <path> <json>
canned() {
  printf '%s\n' "$2" >"$stub/api/$(printf '%s' "$1" | tr '/?&=' '____').json"
}

# zip_of <artifact id> <file>...: a zip holding the files, each with its path
# as content; index.json holds the file names under records/ as rows.
zip_of() {
  local id="$1" dir file
  shift
  dir="$(mktemp -d "$tmp_dir/zip.XXXXXX")"
  for file in "$@"; do
    mkdir -p "$dir/$(dirname "$file")"
    printf '{"file":"%s"}\n' "$file" >"$dir/$file"
  done
  (cd "$dir" && zip -qr "$stub/zip/$id.zip" .)
}

# archive_zip <artifact id> <record id>...: the zip of an archive.
archive_zip() {
  local id="$1" dir rid
  shift
  dir="$(mktemp -d "$tmp_dir/zip.XXXXXX")"
  mkdir -p "$dir/records"
  for rid in "$@"; do printf '{"id":"%s"}\n' "$rid" >"$dir/records/$rid.json"; done
  jq -n --args '{format: 1, rows: ($ARGS.positional | map({id: .}))}' "$@" >"$dir/index.json"
  (cd "$dir" && zip -qr "$stub/zip/$id.zip" .)
}

# artifact <id> <expired> <created> <expires> <run id> <branch> <head repo id>
# <repo id>: one artifact of a listing.
artifact() {
  jq -nc --argjson id "$1" --argjson expired "$2" --arg created "$3" --arg expires "$4" \
    --argjson run "$5" --arg branch "$6" --argjson head "$7" --argjson repo "$8" \
    '{id: $id, expired: $expired, created_at: $created, expires_at: $expires,
      workflow_run: {id: $run, head_branch: $branch, head_repository_id: $head, repository_id: $repo}}'
}

listing() { # listing <artifact json>...: one page of a listing
  jq -nc --args '{total_count: ($ARGS.positional | length), artifacts: ($ARGS.positional | map(fromjson))}' "$@"
}

now="$(date -u -d 2026-10-12 +%s)"
export REPO=owner/repo GH_TOKEN=unused NOW="$now" ARCHIVE_TOOL="$stub/bin/studio-archive"
sha_a="$(printf 'a%.0s' {1..40})"
sha_b="$(printf 'b%.0s' {1..40})"
sha_c="$(printf 'c%.0s' {1..40})"
# Expiry dates relative to NOW (2026-10-12): in 50, 10 and 60 days.
in_50=2026-12-01T10:00:00Z
in_10=2026-10-22T10:00:00Z
in_60=2026-12-11T10:00:00Z

# gather <game> [VAR=value...]: runs the gather mode into $tmp_dir/work.
status=0
gather() {
  local game="$1"
  shift
  status=0
  : >"$tmp_dir/out"
  env "$@" GITHUB_OUTPUT="$tmp_dir/out" GITHUB_STEP_SUMMARY="$tmp_dir/summary" \
    scripts/arena-archive.sh gather "$game" "$tmp_dir/work" >"$tmp_dir/stdout" 2>"$tmp_dir/stderr" || status=$?
}

expect() { # expect <description> <condition result: 0 ok>
  checks=$((checks + 1))
  if (($2 != 0)); then fail "$1"; fi
}

has() { grep -qF -- "$2" "$1"; }
lacks() { ! grep -qF -- "$2" "$1"; }

output_is() { # output_is <description> <key> <value>
  checks=$((checks + 1))
  if ! grep -qxF "$2=$3" "$tmp_dir/out"; then
    fail "$1: expected $2=$3, got: $(tr '\n' ' ' <"$tmp_dir/out")"
  fi
}

status_is() { # status_is <description> <failure expected: true|false>
  checks=$((checks + 1))
  if [[ $2 == true && $status -eq 0 ]] || [[ $2 == false && $status -ne 0 ]]; then
    fail "$1: status $status; stdout: $(cat "$tmp_dir/stdout"); stderr: $(cat "$tmp_dir/stderr")"
  fi
}

# ---- plan ----

# A repository of its own: the script and the scripts it calls, two games.
plan_repo="$tmp_dir/plan"
mkdir -p "$plan_repo/scripts" "$plan_repo/games/uttt/releases" "$plan_repo/games/other"
cp "$repo_root/scripts/arena-archive.sh" "$repo_root/scripts/ci-scopes.sh" "$plan_repo/scripts/"
touch "$plan_repo/games/other/.gitkeep" "$plan_repo/games/uttt/releases/uttt-v001.rs"
g() { git -C "$plan_repo" -c user.name=t -c user.email=t@example.com "$@"; }
g init -q
g add -A
g commit -qm base

plan() { # plan <event> [VAR=value...]: runs the plan mode; sets status, fills $tmp_dir/out
  local event="$1"
  shift
  status=0
  : >"$tmp_dir/out"
  (cd "$plan_repo" && env "$@" EVENT_NAME="$event" GITHUB_OUTPUT="$tmp_dir/out" scripts/arena-archive.sh plan >"$tmp_dir/stdout" 2>"$tmp_dir/stderr") || status=$?
}

# A release is added.
touch "$plan_repo/games/uttt/releases/uttt-v002.rs"
g add -A
g commit -qm "add a release"
plan push
status_is "plan: a release added" false
output_is "plan: a release added" games '["uttt"]'
output_is "plan: a release added" adding true

# Only a change to a release, and a new README: no release added.
echo changed >"$plan_repo/games/uttt/releases/uttt-v002.rs"
touch "$plan_repo/games/other/README.md"
g add -A
g commit -qm "change a release, add a file"
plan push
status_is "plan: no release added" false
output_is "plan: no release added" games '[]'
expect "plan: no release added: the notice" "$(has "$tmp_dir/stdout" '::notice title=Arena archive::no release added: nothing to archive' && echo 0 || echo 1)"

# A release in a folder below releases/ cannot be placed: fail closed.
mkdir -p "$plan_repo/games/uttt/releases/old"
touch "$plan_repo/games/uttt/releases/old/x.rs"
g add -A
g commit -qm "nested"
plan push
status_is "plan: a release that cannot be placed" true

# A schedule and a run by hand: every game, nothing added.
for event in schedule workflow_dispatch; do
  plan "$event"
  status_is "plan: $event" false
  output_is "plan: $event" games '["other","uttt"]'
  output_is "plan: $event" adding false
done

# A run by hand for one game: just that game; with the run of a nightly
# league, adding its sample. The inputs are checked.
plan workflow_dispatch GAME_INPUT=uttt
status_is "plan: one game" false
output_is "plan: one game" games '["uttt"]'
output_is "plan: one game" adding false
plan workflow_dispatch GAME_INPUT=uttt LEAGUE_RUN=123456
status_is "plan: one game and a league run" false
output_is "plan: one game and a league run" games '["uttt"]'
output_is "plan: one game and a league run" adding true
plan workflow_dispatch GAME_INPUT= LEAGUE_RUN=
status_is "plan: empty inputs" false
output_is "plan: empty inputs" games '["other","uttt"]'
output_is "plan: empty inputs" adding false
plan workflow_dispatch LEAGUE_RUN=123456
status_is "plan: a league run without a game" true
for bad in '../x' 'nope' 'ut tt'; do
  plan workflow_dispatch "GAME_INPUT=$bad"
  status_is "plan: the game '$bad'" true
done
plan workflow_dispatch GAME_INPUT=uttt LEAGUE_RUN=12x
status_is "plan: a league run that is not a number" true
plan schedule GAME_INPUT=uttt
status_is "plan: a game input outside a run by hand" true

# Another event does nothing (a League run no longer starts the archive).
plan workflow_run
status_is "plan: an unexpected event" true
plan pull_request
status_is "plan: an unexpected event" true

# ---- gather ----

# A release of a game without a nightly league (LEAGUE_NIGHTLY=false, so that
# the cases do not depend on a game's evaluation.env), whose pull request
# played its league.
# A current archive (r1, r2) among older and expired ones, new samples: the
# league's (r2, r3) and the SPRT's (r4, r5). The listing has two pages.
begin
page1="$(listing "$(artifact 90 true 2026-01-01T00:00:00Z '' 1 main 7 7)" "$(artifact 95 false 2026-05-01T00:00:00Z 2026-09-01T00:00:00Z 1 main 7 7)")"
page2="$(listing "$(artifact 100 false 2026-08-01T00:00:00Z "$in_50" 1 main 7 7)")"
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' "$page1
$page2"
archive_zip 100 r1 r2
# Pull requests of the commit: a fork's with the same merge commit, a merged
# one of the repository, and another commit's.
canned "repos/owner/repo/commits/$sha_a/pulls?per_page=100" "$(jq -nc --arg a "$sha_a" --arg b "$sha_b" --arg c "$sha_c" '[
  {number: 1, merge_commit_sha: $a, head: {sha: $c, ref: "forked", repo: {full_name: "fork/repo"}}},
  {number: 2, merge_commit_sha: $a, head: {sha: $b, ref: "claude/feature", repo: {full_name: "owner/repo"}}},
  {number: 3, merge_commit_sha: $b, head: {sha: $b, ref: "claude/other", repo: {full_name: "owner/repo"}}},
  {number: 4, merge_commit_sha: $a, head: {sha: $b, ref: "gone", repo: null}}]')"
# The runs of the branch, on two pages: the newest (73) is a fork's on a branch
# of the same name, the head run (72) kept a league sample but no SPRT one (the
# SPRT's result was reused from the cache), 74 has only expired samples, and 71
# has the SPRT's.
sprt_runs="repos/owner/repo/actions/workflows/sprt.yml/runs?branch=claude/feature&event=pull_request&per_page=100"
canned "$sprt_runs" "$(jq -nc '{workflow_runs: [
  {id: 73, created_at: "2026-10-03T00:00:00Z", head_repository: {full_name: "fork/repo"}},
  {id: 72, created_at: "2026-10-02T00:00:00Z", head_repository: {full_name: "owner/repo"}}]}')
$(jq -nc '{workflow_runs: [
  {id: 74, created_at: "2026-10-01T12:00:00Z", head_repository: {full_name: "owner/repo"}},
  {id: 71, created_at: "2026-10-01T00:00:00Z", head_repository: {full_name: "owner/repo"}}]}')"
canned "repos/owner/repo/actions/runs/72/artifacts?name=league-game-records-uttt&per_page=100" \
  "$(listing "$(artifact 600 false 2026-10-02T00:00:00Z 2026-11-02T00:00:00Z 72 main 7 7)")"
zip_of 600 records/r2.json records/r3.json
canned "repos/owner/repo/actions/runs/72/artifacts?name=game-records-uttt&per_page=100" "$(listing)"
canned "repos/owner/repo/actions/runs/74/artifacts?name=game-records-uttt&per_page=100" \
  "$(listing "$(artifact 810 true 2026-10-01T12:00:00Z '' 74 main 7 7)")"
canned "repos/owner/repo/actions/runs/71/artifacts?name=game-records-uttt&per_page=100" \
  "$(listing "$(artifact 800 false 2026-10-01T00:00:00Z 2026-11-01T00:00:00Z 71 main 7 7)")"
zip_of 800 records/r4.json records/r5.json
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: add to the archive" false
output_is "gather: add to the archive" upload true
output_is "gather: add to the archive" added 3
output_is "gather: add to the archive" total 5
expect "gather: add: the current archive, the newest league sample and the newest SPRT sample are inputs" \
  "$(grep -q "inputs/0-archive .*inputs/league-72 .*inputs/sprt-71\$" "$stub/tool.log" && echo 0 || echo 1)"
expect "gather: add: the SPRT run of a fork is not used" "$(lacks "$stub/gh.log" '/runs/73/' && echo 0 || echo 1)"
expect "gather: add: the league samples of the repository are not listed" "$(lacks "$stub/gh.log" 'actions/artifacts?name=league-game-records-uttt' && echo 0 || echo 1)"
expect "gather: add: the summary line" \
  "$(has "$tmp_dir/summary" "uttt: 5 games (3 added); current archive expires 2026-12-01; upload: true" && echo 0 || echo 1)"
expect "gather: add: the older archive is not downloaded" "$(lacks "$stub/gh.log" 'artifacts/95/zip' && echo 0 || echo 1)"

# The pull request is missing: a notice for each sample, go on; nothing new.
canned "repos/owner/repo/commits/$sha_a/pulls?per_page=100" '[]'
rm -rf "$tmp_dir/work" "$stub/tool.log"
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: no samples" false
output_is "gather: no samples" upload false
output_is "gather: no samples" added 0
expect "gather: no samples: a notice about the league" "$(has "$tmp_dir/stdout" 'no league sample added: no pull request of this repository was merged' && echo 0 || echo 1)"
expect "gather: no samples: a notice about the SPRT" "$(has "$tmp_dir/stdout" 'no SPRT sample added: no pull request of this repository was merged' && echo 0 || echo 1)"

# An API failure while looking for the SPRT sample fails the step: the pull
# requests of the commit cannot be listed, then the runs of its branch.
rm "$stub/api/$(printf '%s' "repos/owner/repo/commits/$sha_a/pulls?per_page=100" | tr '/?&=' '____').json"
rm -rf "$tmp_dir/work" "$stub/tool.log"
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: the pull requests cannot be listed" true
expect "gather: pull request failure: the tool did not run" "$([[ ! -e $stub/tool.log ]] && echo 0 || echo 1)"
canned "repos/owner/repo/commits/$sha_a/pulls?per_page=100" "$(jq -nc --arg a "$sha_a" --arg b "$sha_b" \
  '[{number: 2, merge_commit_sha: $a, head: {sha: $b, ref: "claude/feature", repo: {full_name: "owner/repo"}}}]')"
rm "$stub/api/$(printf '%s' "$sprt_runs" | tr '/?&=' '____').json"
rm -rf "$tmp_dir/work" "$stub/tool.log"
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: the SPRT runs cannot be listed" true
expect "gather: runs failure: the tool did not run" "$([[ ! -e $stub/tool.log ]] && echo 0 || echo 1)"
canned "$sprt_runs" "$(jq -nc '{workflow_runs: [{id: 75, created_at: "2026-10-01T00:00:00Z", head_repository: {full_name: "owner/repo"}}]}')"
rm -rf "$tmp_dir/work" "$stub/tool.log"
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: the run's artifacts cannot be listed" true

# The league sample of a nightly league's run (LEAGUE_RUN), for a release that
# game's night first played: the current archive and that run's sample, no
# pull request looked up, no SPRT sample, and no HEAD_SHA needed.
begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' \
  "$(listing "$(artifact 100 false 2026-08-01T00:00:00Z "$in_50" 1 main 7 7)")"
archive_zip 100 r1 r2
canned "repos/owner/repo/actions/runs/900/artifacts?name=league-game-records-uttt&per_page=100" \
  "$(listing "$(artifact 910 false 2026-10-11T00:00:00Z 2026-11-11T00:00:00Z 900 main 7 7)")"
zip_of 910 records/n1.json records/n2.json
gather uttt ADDING=true LEAGUE_RUN=900
status_is "gather: the sample of a nightly league's run" false
output_is "gather: the sample of a nightly league's run" upload true
output_is "gather: the sample of a nightly league's run" added 2
output_is "gather: the sample of a nightly league's run" total 4
expect "gather: league run: the archive and the run's sample are the inputs" \
  "$(grep -q "inputs/0-archive .*inputs/league-900\$" "$stub/tool.log" && lacks "$stub/tool.log" 'inputs/sprt-' && echo 0 || echo 1)"
expect "gather: league run: no pull request or SPRT run is looked up" \
  "$(lacks "$stub/gh.log" '/commits/' && lacks "$stub/gh.log" 'sprt.yml' && lacks "$stub/gh.log" 'name=game-records-uttt' && echo 0 || echo 1)"
# The run kept no sample: a notice, nothing added, no failure.
canned "repos/owner/repo/actions/runs/900/artifacts?name=league-game-records-uttt&per_page=100" "$(listing)"
rm -rf "$tmp_dir/work" "$stub/tool.log"
gather uttt ADDING=true LEAGUE_RUN=900
status_is "gather: a league run without a sample" false
output_is "gather: a league run without a sample" added 0
expect "gather: a league run without a sample: the notice" \
  "$(has "$tmp_dir/stdout" 'no league sample added: run 900 has no unexpired league-game-records-uttt artifact' && echo 0 || echo 1)"
gather uttt ADDING=true LEAGUE_RUN=9x
status_is "gather: a league run that is not a number" true

# A push that adds a release of a game with a nightly league: the SPRT sample
# only, no league sample looked up (the night adds it later), no failure. The
# setting comes from the environment, or from the game's evaluation.env.
nightly_release() { # nightly_release <game> [VAR=value...]
  local game="$1"
  shift
  begin
  canned "repos/owner/repo/actions/artifacts?name=arena-games-$game&per_page=100" "$(listing)"
  canned "repos/owner/repo/commits/$sha_a/pulls?per_page=100" "$(jq -nc --arg a "$sha_a" --arg b "$sha_b" \
    '[{number: 2, merge_commit_sha: $a, head: {sha: $b, ref: "claude/feature", repo: {full_name: "owner/repo"}}}]')"
  canned "$sprt_runs" "$(jq -nc '{workflow_runs: [{id: 71, created_at: "2026-10-01T00:00:00Z", head_repository: {full_name: "owner/repo"}}]}')"
  canned "repos/owner/repo/actions/runs/71/artifacts?name=game-records-$game&per_page=100" \
    "$(listing "$(artifact 800 false 2026-10-01T00:00:00Z 2026-11-01T00:00:00Z 71 main 7 7)")"
  zip_of 800 records/s1.json
  gather "$game" ADDING=true HEAD_SHA="$sha_a" "$@"
  status_is "gather: a nightly game's release ($game)" false
  output_is "gather: a nightly game's release ($game)" upload true
  output_is "gather: a nightly game's release ($game)" total 1
  expect "gather: a nightly game's release ($game): the SPRT sample alone is the input" \
    "$(grep -q "inputs/sprt-71\$" "$stub/tool.log" && lacks "$stub/tool.log" 'inputs/league-' && echo 0 || echo 1)"
  expect "gather: a nightly game's release ($game): no league sample is looked up" \
    "$(lacks "$stub/gh.log" 'league-game-records' && echo 0 || echo 1)"
  expect "gather: a nightly game's release ($game): the notice" \
    "$(has "$tmp_dir/stdout" 'no league sample added: its league plays at night' && echo 0 || echo 1)"
}
# Both games set LEAGUE_NIGHTLY=true in their evaluation.env: uttt is given it
# in the environment too, ice-and-fire reads it from its file. The cases above
# check that the environment's false overrides a file's true.
nightly_release uttt LEAGUE_NIGHTLY=true
nightly_release ice-and-fire

# The current archive expires in 10 days and nothing is new: refresh. In 60 days: not.
for case in "$in_10 true" "$in_60 false"; do
  read -r expires want <<<"$case"
  begin
  canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' \
    "$(listing "$(artifact 100 false 2026-08-01T00:00:00Z "$expires" 1 main 7 7)")"
  archive_zip 100 r1 r2
  gather uttt ADDING=false
  status_is "gather: refresh $expires" false
  output_is "gather: refresh $expires" upload "$want"
  output_is "gather: refresh $expires" added 0
  output_is "gather: refresh $expires" total 2
done

# No archive, adding a release of a game without a nightly league: the
# archive is built from the release's samples only, the league's and the
# SPRT's, never from league samples of main (a league run on main no longer
# exists).
begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' "$(listing)"
canned "repos/owner/repo/commits/$sha_a/pulls?per_page=100" "$(jq -nc --arg a "$sha_a" --arg b "$sha_b" \
  '[{number: 2, merge_commit_sha: $a, head: {sha: $b, ref: "claude/feature", repo: {full_name: "owner/repo"}}}]')"
canned "$sprt_runs" "$(jq -nc '{workflow_runs: [{id: 71, created_at: "2026-10-01T00:00:00Z", head_repository: {full_name: "owner/repo"}}]}')"
canned "repos/owner/repo/actions/runs/71/artifacts?name=league-game-records-uttt&per_page=100" \
  "$(listing "$(artifact 700 false 2026-10-01T00:00:00Z 2026-11-01T00:00:00Z 71 main 7 7)")"
canned "repos/owner/repo/actions/runs/71/artifacts?name=game-records-uttt&per_page=100" \
  "$(listing "$(artifact 800 false 2026-10-01T00:00:00Z 2026-11-01T00:00:00Z 71 main 7 7)")"
zip_of 700 records/l1.json records/l2.json
zip_of 800 records/s1.json
gather uttt ADDING=true HEAD_SHA="$sha_a" LEAGUE_NIGHTLY=false
status_is "gather: add without an archive" false
output_is "gather: add without an archive" upload true
output_is "gather: add without an archive" total 3
output_is "gather: add without an archive" added 3
expect "gather: add without an archive: the release's samples are the inputs" \
  "$(grep -q "inputs/league-71 .*inputs/sprt-71\$" "$stub/tool.log" && lacks "$stub/tool.log" 'inputs/seed-' && lacks "$stub/tool.log" 'inputs/0-archive' && echo 0 || echo 1)"
expect "gather: add without an archive: the league samples of the repository are not listed" \
  "$(lacks "$stub/gh.log" 'actions/artifacts?name=league-game-records-uttt' && echo 0 || echo 1)"
expect "gather: add without an archive: the summary line" "$(has "$tmp_dir/summary" 'uttt: 3 games (3 added); no current archive; upload: true' && echo 0 || echo 1)"

# Nothing at all: no archive, no upload, no error, a notice.
begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' "$(listing)"
gather uttt ADDING=false
status_is "gather: nothing" false
output_is "gather: nothing" upload false
expect "gather: nothing: the notice" "$(has "$tmp_dir/stdout" '::notice title=Arena archive::uttt: nothing to archive: no current archive and no samples' && echo 0 || echo 1)"
expect "gather: nothing: the tool did not run" "$([[ ! -e $stub/tool.log ]] && echo 0 || echo 1)"

# The current archive cannot be downloaded: the step fails, no tool run.
begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' \
  "$(listing "$(artifact 100 false 2026-08-01T00:00:00Z "$in_10" 1 main 7 7)")"
gather uttt ADDING=false
status_is "gather: the archive cannot be downloaded" true
expect "gather: download failure: the tool did not run" "$([[ ! -e $stub/tool.log ]] && echo 0 || echo 1)"
expect "gather: download failure: an error annotation" "$(has "$tmp_dir/stdout" '::error title=Arena archive::cannot download artifact 100' && echo 0 || echo 1)"
expect "gather: download failure: no upload output" "$(lacks "$tmp_dir/out" 'upload=' && echo 0 || echo 1)"

# The tool fails: the step fails.
begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' \
  "$(listing "$(artifact 100 false 2026-08-01T00:00:00Z "$in_10" 1 main 7 7)")"
archive_zip 100 r1
export STUB_TOOL_FAIL=1
gather uttt ADDING=false
unset STUB_TOOL_FAIL
status_is "gather: the tool fails" true
expect "gather: the tool fails: no upload output" "$(lacks "$tmp_dir/out" 'upload=' && echo 0 || echo 1)"

# A game name that is not a plain name is refused.
begin
gather '../x' ADDING=false
status_is "gather: bad game" true

# ---- prune ----

prune() { # prune <game> <keep id> [VAR=value...]
  local game="$1" keep="$2"
  shift 2
  status=0
  env "$@" scripts/arena-archive.sh prune "$game" "$keep" >"$tmp_dir/stdout" 2>"$tmp_dir/stderr" || status=$?
}

begin
canned 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' "$(listing \
  "$(artifact 1 false 2026-06-01T00:00:00Z 2026-09-01T00:00:00Z 1 main 7 7)" \
  "$(artifact 2 false 2026-10-01T00:00:00Z 2027-01-01T00:00:00Z 1 main 7 7)" \
  "$(artifact 3 false 2026-08-01T00:00:00Z 2026-11-01T00:00:00Z 1 main 7 7)" \
  "$(artifact 4 true 2026-01-01T00:00:00Z '' 1 main 7 7)")"

prune uttt 2 DRY_RUN=false
status_is "prune: keep one" false
expect "prune: the others are deleted" \
  "$(has "$stub/gh.log" 'api -X DELETE repos/owner/repo/actions/artifacts/1' && has "$stub/gh.log" 'api -X DELETE repos/owner/repo/actions/artifacts/3' && echo 0 || echo 1)"
expect "prune: the kept and the expired ones are not deleted" \
  "$(lacks "$stub/gh.log" 'DELETE repos/owner/repo/actions/artifacts/2' && lacks "$stub/gh.log" 'DELETE repos/owner/repo/actions/artifacts/4' && echo 0 || echo 1)"

: >"$stub/gh.log"
prune uttt 2
status_is "prune: dry run by default" false
expect "prune: dry run deletes nothing" "$(lacks "$stub/gh.log" DELETE && echo 0 || echo 1)"
expect "prune: dry run says what it would delete" "$(has "$tmp_dir/stdout" 'would delete artifact 1' && echo 0 || echo 1)"
prune uttt 2 DRY_RUN=true
expect "prune: DRY_RUN=true deletes nothing" "$(lacks "$stub/gh.log" DELETE && echo 0 || echo 1)"

# GitHub's list can miss the artifact just uploaded for a moment: it is read
# again, and nothing is deleted before the artifact shows.
listed="$stub/api/$(printf '%s' 'repos/owner/repo/actions/artifacts?name=arena-games-uttt&per_page=100' | tr '/?&=' '____').json"
cp "$listed" "$listed.next"
jq 'walk(if type == "array" then map(select((type != "object") or .id != 2)) else . end)' "$listed.next" >"$listed"
expect "prune: the late list lacks the kept one" "$(lacks "$listed" '"id": 2,' && has "$listed" '"id": 1,' && echo 0 || echo 1)"
: >"$stub/gh.log"
prune uttt 2 DRY_RUN=false ARCHIVE_LIST_WAIT=0
status_is "prune: a list that is behind" false
expect "prune: a list that is behind is read again" "$(has "$tmp_dir/stdout" 'artifact 2 is not listed yet (try 1 of 5)' && echo 0 || echo 1)"
expect "prune: a list that is behind: the others are deleted" "$(has "$stub/gh.log" 'api -X DELETE repos/owner/repo/actions/artifacts/1' && echo 0 || echo 1)"
expect "prune: a list that is behind: the kept one is not" "$(lacks "$stub/gh.log" 'DELETE repos/owner/repo/actions/artifacts/2' && echo 0 || echo 1)"

: >"$stub/gh.log"
for keep in '' abc 12x 9; do
  prune uttt "$keep" DRY_RUN=false ARCHIVE_LIST_WAIT=0
  status_is "prune: keep id '$keep'" true
  expect "prune: keep id '$keep': nothing deleted" "$(lacks "$stub/gh.log" DELETE && echo 0 || echo 1)"
done

# ---- site ----

# A repository of its own with three games (uttt, other, third), so that the
# games come from its games folder as in the real thing.
site_repo="$tmp_dir/site-repo"
mkdir -p "$site_repo/scripts" "$site_repo/games/uttt" "$site_repo/games/other" "$site_repo/games/third"
cp "$repo_root/scripts/arena-archive.sh" "$repo_root/scripts/ci-scopes.sh" "$site_repo/scripts/"

# site <out dir> [VAR=value...]: runs the site mode from a folder of its own, so
# that a relative output folder is relative to where it is called from.
site_dir="$tmp_dir/caller"
mkdir -p "$site_dir"
site() {
  local out="$1"
  shift
  status=0
  (cd "$site_dir" && env "$@" "$site_repo/scripts/arena-archive.sh" site "$out" >"$tmp_dir/stdout" 2>"$tmp_dir/stderr") || status=$?
}

named() { # named <name> <id> <expired> <created>: an artifact of a listing
  jq -nc --arg name "$1" --argjson id "$2" --argjson expired "$3" --arg created "$4" \
    '{id: $id, name: $name, expired: $expired, created_at: $created, expires_at: "2027-01-01T00:00:00Z"}'
}
by_name() { # by_name <game> <listing>: the answer to the listing of arena-games-<game>
  canned "repos/owner/repo/actions/artifacts?name=arena-games-$1&per_page=100" "$2"
}

# Several games: the newest unexpired archive of each by date (not by id), the
# expired and the dry-run ones ignored, a game without archive skipped, and the
# artifacts of the repository never listed as a whole.
begin
rm -rf "$site_dir/site"
by_name uttt "$(listing \
  "$(named arena-games-uttt 130 false 2026-08-01T00:00:00Z)" \
  "$(named arena-games-uttt 120 false 2026-10-01T00:00:00Z)" \
  "$(named dry-run-arena-games-uttt 400 false 2026-10-11T00:00:00Z)")
$(listing \
  "$(named arena-games-uttt 110 false 2026-09-01T00:00:00Z)" \
  "$(named arena-games-uttt 140 true 2026-10-05T00:00:00Z)")"
by_name other "$(listing "$(named arena-games-other 300 false 2026-09-01T00:00:00Z)")"
by_name third "$(listing "$(named arena-games-third 500 true 2026-10-02T00:00:00Z)")"
archive_zip 120 uttt-1 uttt-2
archive_zip 300 other-1
site site
status_is "site: several games" false
expect "site: the tool ran once over the newest archive of each game, without --game" \
  "$(grep -qE "^studio-archive --out $site_dir/site .*inputs/arena-games-other .*inputs/arena-games-uttt\$" "$stub/tool.log" && [[ "$(wc -l <"$stub/tool.log")" -eq 1 ]] && lacks "$stub/tool.log" '--game' && echo 0 || echo 1)"
expect "site: the archive is written relative to the caller" "$([[ -f $site_dir/site/index.json && -f $site_dir/site/records/uttt-1.json && -f $site_dir/site/records/other-1.json ]] && echo 0 || echo 1)"
expect "site: only the two archives are downloaded" \
  "$([[ "$(grep -c 'artifacts/.*/zip' "$stub/gh.log")" == 2 ]] && has "$stub/gh.log" 'artifacts/120/zip' && has "$stub/gh.log" 'artifacts/300/zip' && echo 0 || echo 1)"
for id in 130 110 140 400 500; do
  expect "site: artifact $id is not downloaded" "$(lacks "$stub/gh.log" "artifacts/$id/zip" && echo 0 || echo 1)"
done
expect "site: each game is listed by name" \
  "$(has "$stub/gh.log" 'name=arena-games-uttt&' && has "$stub/gh.log" 'name=arena-games-other&' && has "$stub/gh.log" 'name=arena-games-third&' && echo 0 || echo 1)"
expect "site: the whole listing of the repository is not asked for" "$(lacks "$stub/gh.log" 'artifacts?per_page' && echo 0 || echo 1)"
expect "site: nothing is deleted or uploaded" "$(lacks "$stub/gh.log" ' -X ' && echo 0 || echo 1)"
expect "site: a notice says which archives" "$(has "$tmp_dir/stdout" 'arena-games-other,arena-games-uttt' && echo 0 || echo 1)"

# An absolute output folder is used as it is.
rm -rf "$stub/tool.log" "$tmp_dir/absolute"
site "$tmp_dir/absolute"
status_is "site: an absolute output folder" false
expect "site: the absolute folder is written" "$([[ -f $tmp_dir/absolute/index.json ]] && echo 0 || echo 1)"

# No archive at all, only copies and expired ones: a warning, success, nothing written.
for case in empty only-copies; do
  begin
  rm -rf "$site_dir/site"
  by_name uttt "$(listing)"
  by_name third "$(listing)"
  if [[ $case == empty ]]; then
    by_name other "$(listing)"
  else
    by_name other "$(listing \
      "$(named dry-run-arena-games-other 400 false 2026-10-11T00:00:00Z)" \
      "$(named arena-games-other 500 true 2026-10-02T00:00:00Z)")"
  fi
  site site
  status_is "site: no archive ($case)" false
  expect "site: no archive ($case): the warning" "$(has "$tmp_dir/stdout" '::warning title=Arena games::' && echo 0 || echo 1)"
  expect "site: no archive ($case): nothing written" "$([[ ! -e $site_dir/site && ! -e $stub/tool.log ]] && echo 0 || echo 1)"
  expect "site: no archive ($case): nothing downloaded" "$(lacks "$stub/gh.log" '/zip' && echo 0 || echo 1)"
done

# A download that fails fails the step, and the tool does not run.
begin
rm -rf "$site_dir/site"
by_name uttt "$(listing "$(named arena-games-uttt 120 false 2026-10-01T00:00:00Z)")"
by_name other "$(listing "$(named arena-games-other 300 false 2026-09-01T00:00:00Z)")"
by_name third "$(listing)"
archive_zip 300 other-1
site site
status_is "site: a download fails" true
expect "site: download failure: the tool did not run" "$([[ ! -e $stub/tool.log && ! -e $site_dir/site ]] && echo 0 || echo 1)"
expect "site: download failure: an error annotation" "$(has "$tmp_dir/stdout" '::error title=Arena archive::cannot download artifact 120' && echo 0 || echo 1)"

# A listing that fails (here the last game's) fails the step.
begin
rm -rf "$site_dir/site"
by_name uttt "$(listing "$(named arena-games-uttt 120 false 2026-10-01T00:00:00Z)")"
by_name other "$(listing)"
archive_zip 120 uttt-1
site site
status_is "site: a listing fails" true
expect "site: listing failure: the tool did not run" "$([[ ! -e $stub/tool.log ]] && echo 0 || echo 1)"

# The tool fails: the step fails.
begin
rm -rf "$site_dir/site"
by_name uttt "$(listing "$(named arena-games-uttt 120 false 2026-10-01T00:00:00Z)")"
by_name other "$(listing)"
by_name third "$(listing)"
archive_zip 120 uttt-1
export STUB_TOOL_FAIL=1
site site
unset STUB_TOOL_FAIL
status_is "site: the tool fails" true

# No output folder is a usage error.
begin
status=0
"$repo_root/scripts/arena-archive.sh" site >"$tmp_dir/stdout" 2>"$tmp_dir/stderr" || status=$?
status_is "site: no output folder" true

if ((failures > 0)); then
  echo "FAIL arena-archive: $failures of $checks checks failed" >&2
  exit 1
fi
echo "ok   arena-archive: $checks checks"
