#!/usr/bin/env bash
# Tests scripts/codingame.sh without the network (fetch, batch, replay and
# fetch-ids): a stand-in for curl answers from synthetic JSON files (made-up
# players and games) or from queues of answers, can answer 429 once and fails
# chosen requests; a stand-in for sleep logs the waits. Needs jq. Usage: scripts/tests/codingame-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset CODINGAME_API CODINGAME_PACE

checks=0
failures=0
fail() {
  echo "FAIL $*" >&2
  failures=$((failures + 1))
}
expect() { # expect <description> <actual> <expected>
  checks=$((checks + 1))
  if [[ $2 != "$3" ]]; then fail "$1: expected '$3', got '$2'"; fi
}
contains() { # contains <description> <text> <needle>
  checks=$((checks + 1))
  if [[ $2 != *"$3"* ]]; then fail "$1: '$3' not found in: $2"; fi
}
lacks() { # lacks <description> <text> <needle>
  checks=$((checks + 1))
  if [[ $2 == *"$3"* ]]; then fail "$1: '$3' found in: $2"; fi
}

# A stand-in repository with a game that has a puzzle and one without.
repo="$tmp_dir/repo"
mkdir -p "$repo/scripts" "$repo/games/toy" "$repo/games/nopuzzle"
cp "$repo_root/scripts/codingame.sh" "$repo/scripts/"
printf 'SEED=1\nCODINGAME_PUZZLE=toy-puzzle\n' >"$repo/games/toy/evaluation.env"
printf 'SEED=1\n' >"$repo/games/nopuzzle/evaluation.env"
script="$repo/scripts/codingame.sh"

# The stand-in curl: the URL (after the base) with / ? & = turned into _ names
# a file of $STUB_DIR; <name>.status forces a status; <name>.429once answers
# 429 with Retry-After: 0 the first time. It logs the arguments and the
# headers it was given.
stub="$tmp_dir/curl-stub"
cat >"$stub" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
all="$*"
headers="" body="" format="" hfile="" url="" postfile=""
while (($#)); do
  case "$1" in
    -D) headers="$2"; shift 2 ;;
    -o) body="$2"; shift 2 ;;
    -w) format="$2"; shift 2 ;;
    -H) [[ $2 == @* ]] && hfile="${2#@}"; shift 2 ;;
    -X) shift 2 ;;
    --data-binary) postfile="${2#@}"; shift 2 ;;
    -sS) shift ;;
    *) url="$1"; shift ;;
  esac
done
echo "$all" >>"$STUB_DIR/requests.log"
cat "$hfile" >>"$STUB_DIR/auth.log"
if [[ -n $postfile && -f $STUB_DIR/clock ]]; then
  echo $(( $(cat "$STUB_DIR/clock") + 1800 )) >"$STUB_DIR/clock"
fi
if [[ -n $postfile ]]; then
  n=$(( $(cat "$STUB_DIR/posts.count" 2>/dev/null || echo 0) + 1 ))
  echo "$n" >"$STUB_DIR/posts.count"
  cp "$postfile" "$STUB_DIR/post-$n.json"
fi
name="$(sed 's|^http://stub||; s|[/?&=]|_|g; s|^_||' <<<"$url")"
reply() { : >"$headers"; [[ ${3:-} == retry ]] && echo "Retry-After: 0" >"$headers"; printf '%s' "$2" >"$body"; printf '%s' "${format/\%\{http_code\}/$1}"; }
first=""
if [[ -d $STUB_DIR/$name.queue ]]; then first="$(ls "$STUB_DIR/$name.queue" | sort | head -n 1)"; fi
if [[ -n $first ]]; then
  # A queue of answers: the first line of a file is the status, the rest the body.
  qf="$STUB_DIR/$name.queue/$first"
  qstatus="$(head -n 1 "$qf")"
  qbody="$(tail -n +2 "$qf")"
  rm "$qf"
  read -r qs qflag <<<"$qstatus"
  reply "$qs" "$qbody" "$qflag"
elif [[ -f $STUB_DIR/$name.429once ]]; then
  rm "$STUB_DIR/$name.429once"
  reply 429 '{"error":"rate-limited"}' retry
elif [[ -f $STUB_DIR/$name.status ]]; then
  reply "$(cat "$STUB_DIR/$name.status")" "$(cat "$STUB_DIR/$name.body" 2>/dev/null || echo '{"error":"x"}')"
elif [[ -f $STUB_DIR/$name.json ]]; then
  reply 200 "$(cat "$STUB_DIR/$name.json")"
else
  reply 404 '{"error":"not-found"}'
fi
STUB
chmod +x "$stub"

token="tok-SECRET-0123456789"
printf '%s\n' "$token" >"$tmp_dir/token"
export CODINGAME_TOKEN_FILE="$tmp_dir/token" CODINGAME_CURL="$stub" CODINGAME_PACE=0
export CODINGAME_API="http://stub"
export STUB_DIR="$tmp_dir/stub"
mkdir -p "$STUB_DIR"

puzzle_url="puzzles_toy-puzzle"
echo '{"title":"Toy"}' >"$STUB_DIR/$puzzle_url.json"
echo '{"total":2,"rows":[{"rank":1,"nickname":"Alpha","agent_id":11,"score":9.5},{"rank":2,"nickname":"Beta","agent_id":22,"score":8.5}]}' \
  >"$STUB_DIR/${puzzle_url}_leaderboard_limit_100.json"
battle() { # battle <id> <done> <ended_at>
  echo "{\"game_id\":$1,\"done\":$2,\"ended_at\":\"$3\",\"my_position\":0,\"players\":[]}"
}
echo "{\"submission_id\":77,\"battles\":[$(battle 300 true 2026-01-03T10:00:00.000Z),$(battle 250 false null)],\"next_before\":250}" \
  >"$STUB_DIR/${puzzle_url}_battles_limit_100.json"
echo "{\"submission_id\":77,\"battles\":[$(battle 200 true 2026-01-02T10:00:00.000Z),$(battle 150 true 2026-01-01T10:00:00.000Z)]}" \
  >"$STUB_DIR/${puzzle_url}_battles_limit_100_before_250.json"
log() { # log <id> <our seat> <options json>
  local other=$((1 - $2))
  echo "{\"game_id\":$1,\"game_options\":$3,\"agents\":[{\"index\":$2,\"name\":\"Me\",\"agent_id\":1,\"me\":true},{\"index\":$other,\"name\":\"Rival$1\",\"agent_id\":$((1000 + $1))}],\"frames\":[{\"x\":1}],\"scores\":[1,0],\"ranking\":[1,0],\"limits\":{\"requests\":{\"remaining\":5}}}"
}
log 300 1 '"seed=42"' >"$STUB_DIR/games_300_format_json.json"
log 200 0 null >"$STUB_DIR/games_200_format_json.json"
log 150 0 '"seed=7"' >"$STUB_DIR/games_150_format_json.json"
touch "$STUB_DIR/games_200_format_json.429once"
echo 500 >"$STUB_DIR/games_150_format_json.status"
mv "$STUB_DIR/games_150_format_json.json" "$tmp_dir/log150.json"

run() { # run <args...>: sets out (stdout and stderr) and rc
  rc=0
  out="$("$script" "$@" 2>&1)" || rc=$?
}
data="$tmp_dir/data"
out_dir="$data/toy"

# First run: two games stored, one fails, one unfinished; exit 1.
run fetch toy --data "$data"
expect "first run exit" "$rc" 1
contains "summary listed" "$out" "games listed: 4"
contains "summary fetched" "$out" "fetched: 2"
contains "summary failed" "$out" "failed: 1"
contains "summary unfinished" "$out" "not finished: 1"
contains "failure reported" "$out" "failed: game 150 answered 500"
contains "429 waited" "$out" "rate limited"
expect "logs stored" "$(find "$out_dir/logs" -name "*.json" -printf "%f\n" | sort | tr "\n" " ")" "200.json 300.json "
expect "limits removed" "$(jq -c 'has("limits")' "$out_dir/logs/300.json")" "false"
expect "log kept whole" "$(jq -c '.frames' "$out_dir/logs/300.json")" '[{"x":1}]'
expect "log is one line" "$(wc -l <"$out_dir/logs/300.json" | tr -d ' ')" "1"
expect "index sorted, one line a game" "$(jq -r '.game_id' "$out_dir/index.jsonl" | tr '\n' ' ')" "200 300 "
line300='{"game_id":300,"kind":"ranking","puzzle":"toy-puzzle","submission_id":77,"ended_at":"2026-01-03T10:00:00.000Z","fetched_at":"FETCHED","our_seat":1,"players":[{"seat":1,"name":"Me","agent_id":1,"me":true},{"seat":0,"name":"Rival300","agent_id":1300}],"ranking":[1,0],"game_options":"seed=42"}'
actual="$(sed -n 2p "$out_dir/index.jsonl")"
fetched_at="$(jq -r '.fetched_at' <<<"$actual")"
expect "index line of 300" "$actual" "${line300/FETCHED/$fetched_at}"
expect "null game options" "$(sed -n 1p "$out_dir/index.jsonl" | jq -c '.game_options')" "null"
snapshots=("$out_dir"/leaderboard/*.json)
expect "one snapshot" "${#snapshots[@]}" 1
expect "snapshot named after fetched_at" "$(basename "${snapshots[0]}" .json)" "$(jq -r '.fetched_at | gsub(":"; "")' "${snapshots[0]}")"
expect "snapshot" "$(jq -c '[.puzzle, (.fetched_at | test("^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:]{8}Z$")), (.rows | length), .rows[0].nickname]' "${snapshots[0]}")" '["toy-puzzle",true,2,"Alpha"]'
contains "paging asked for the second page" "$(cat "$STUB_DIR/requests.log")" "battles?limit=100&before=250"

# Neither the token's text nor its place in an argument shows anywhere.
lacks "token in output" "$out" "$token"
lacks "token in arguments" "$(cat "$STUB_DIR/requests.log")" "$token"
contains "arguments are logged" "$(cat "$STUB_DIR/requests.log")" "-H @"
expect "token in the data directory" "$(grep -rlF -- "$token" "$data" || true)" ""
contains "token sent in the header" "$(cat "$STUB_DIR/auth.log")" "Authorization: Bearer $token"

# Second run with the failing game fixed: only that game is fetched.
rm "$STUB_DIR/games_150_format_json.status"
mv "$tmp_dir/log150.json" "$STUB_DIR/games_150_format_json.json"
: >"$STUB_DIR/requests.log"
run fetch toy --data "$data"
expect "second run exit" "$rc" 0
contains "second run fetched" "$out" "fetched: 1"
contains "second run stored" "$out" "already stored: 2"
expect "logs fetched" "$(grep -c 'games/' "$STUB_DIR/requests.log")" 1
expect "index has three" "$(jq -r '.game_id' "$out_dir/index.jsonl" | tr '\n' ' ')" "150 200 300 "

# A rerun fetches nothing and keeps the index.
cp "$out_dir/index.jsonl" "$tmp_dir/index.before"
: >"$STUB_DIR/requests.log"
run fetch toy --data "$data"
expect "rerun exit" "$rc" 0
contains "rerun fetched none" "$out" "fetched: 0"
expect "rerun fetched no log" "$(grep -c 'games/' "$STUB_DIR/requests.log" || true)" 0
expect "index unchanged" "$(cmp "$out_dir/index.jsonl" "$tmp_dir/index.before" && echo same)" same

# An interrupted run: a log without its index line is indexed, not fetched.
grep -v '"game_id":300,' "$tmp_dir/index.before" >"$out_dir/index.jsonl"
: >"$STUB_DIR/requests.log"
run fetch toy --data "$data"
expect "recovery exit" "$rc" 0
contains "recovered" "$out" "indexed from stored logs: 1"
expect "recovery fetched no log" "$(grep -c 'games/' "$STUB_DIR/requests.log" || true)" 0
expect "recovered line" "$(jq -c 'del(.fetched_at)' "$out_dir/index.jsonl" | sed -n 3p)" "$(jq -c 'del(.fetched_at)' <<<"${line300/FETCHED/x}")"
expect "index again three" "$(wc -l <"$out_dir/index.jsonl" | tr -d ' ')" 3

# A truncated stored log (a run cut short) is fetched again and indexed.
printf '{"game_id":200,"agents":[{"ind' >"$out_dir/logs/200.json"
grep -v '"game_id":200,' "$out_dir/index.jsonl" >"$tmp_dir/index.cut"
cp "$tmp_dir/index.cut" "$out_dir/index.jsonl"
: >"$STUB_DIR/requests.log"
run fetch toy --data "$data"
expect "truncated log exit" "$rc" 0
contains "damaged log reported" "$out" "damaged"
expect "truncated log fetched again" "$(grep -c 'games/200' "$STUB_DIR/requests.log")" 1
expect "truncated log fixed" "$(jq -c 'has("agents")' "$out_dir/logs/200.json")" "true"
expect "index complete again" "$(jq -r '.game_id' "$out_dir/index.jsonl" | tr '\n' ' ')" "150 200 300 "
expect "no temporary file left" "$(find "$data" -name '*.tmp' | wc -l | tr -d ' ')" 0

# The API's hint and curl's own words reach the error.
echo 503 >"$STUB_DIR/${puzzle_url}_leaderboard_limit_100.status"
echo '{"error":"unavailable","hint":"try again later"}' >"$STUB_DIR/${puzzle_url}_leaderboard_limit_100.body"
run fetch toy --data "$tmp_dir/data5"
expect "503 exit" "$rc" 1
contains "hint shown" "$out" "answered 503 (try again later)"
rm "$STUB_DIR/${puzzle_url}_leaderboard_limit_100.status" "$STUB_DIR/${puzzle_url}_leaderboard_limit_100.body"

# --submission is passed on and recorded.
: >"$STUB_DIR/requests.log"
echo "{\"submission_id\":5,\"battles\":[]}" >"$STUB_DIR/${puzzle_url}_battles_limit_100_submission_5.json"
run fetch toy --data "$tmp_dir/data2" --submission 5
expect "submission exit" "$rc" 0
contains "submission summary" "$out" "games listed: 0"
contains "submission requested" "$(cat "$STUB_DIR/requests.log")" "battles?limit=100&submission=5"
expect "empty index" "$(wc -c <"$tmp_dir/data2/toy/index.jsonl" | tr -d ' ')" 0

# Malformed answers name the URL and write no index line.
echo 'not json' >"$STUB_DIR/${puzzle_url}_battles_limit_100.json"
run fetch toy --data "$tmp_dir/data3"
expect "malformed exit" "$rc" 1
contains "malformed names the URL" "$out" "http://stub/puzzles/toy-puzzle/battles?limit=100"
expect "malformed index empty" "$(wc -c <"$tmp_dir/data3/toy/index.jsonl" | tr -d ' ')" 0

# Setup errors exit 2.
run fetch nopuzzle --data "$tmp_dir/data4"
expect "no puzzle exit" "$rc" 2
contains "no puzzle message" "$out" "CODINGAME_PUZZLE"
CODINGAME_TOKEN_FILE="$tmp_dir/missing" run fetch toy --data "$tmp_dir/data4"
expect "no token exit" "$rc" 2
contains "no token message" "$out" "docs/CODINGAME.md"
run fetch
expect "no subcommand" "$rc" 2
run fetch toy --bogus
expect "bad option" "$rc" 2
run fetch toy --data "$tmp_dir/data4" --push
expect "push with data" "$rc" 2
run -h
expect "help" "$rc" 0
contains "usage text" "$out" "Usage: scripts/codingame.sh fetch"

# Without --data: a worktree of the data branch, in a clone with a bare
# repository as its origin (offline).
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com
bare="$tmp_dir/origin.git"
clone="$tmp_dir/clone"
git init -q --bare "$bare"
git clone -q "$bare" "$clone" 2>/dev/null
mkdir -p "$clone/scripts" "$clone/games/toy"
cp "$repo/scripts/codingame.sh" "$clone/scripts/"
cp "$repo/games/toy/evaluation.env" "$clone/games/toy/"
git -C "$clone" add -A
git -C "$clone" commit -q -m "chore(repo): stand-in"
branch=refs/heads/claude/codingame-games
cscript="$clone/scripts/codingame.sh"
echo "{\"submission_id\":77,\"battles\":[$(battle 300 true 2026-01-03T10:00:00.000Z),$(battle 200 true 2026-01-02T10:00:00.000Z)]}" \
  >"$STUB_DIR/${puzzle_url}_battles_limit_100.json"

# (1) No --push, no remote branch: an orphan worktree, nothing pushed.
rc=0
out="$("$cscript" fetch toy 2>&1)" || rc=$?
expect "worktree run exit" "$rc" 0
wt="$(sed -n 's/^data directory: //p' <<<"$out")"
contains "worktree path printed" "$out" "data directory: $wt"
expect "worktree has the index" "$(wc -l <"$wt/toy/index.jsonl" | tr -d ' ')" 2
expect "worktree holds only the data" "$(find "$wt" -mindepth 1 -maxdepth 1 -not -name .git | sed 's|.*/||' | tr '\n' ' ')" "toy "
contains "push hint" "$out" "--push"
expect "nothing pushed" "$(git -C "$bare" rev-parse -q --verify "$branch" >/dev/null && echo pushed || echo none)" none
git -C "$clone" worktree remove --force "$wt"
expect "no local branch after a run" "$(git -C "$clone" for-each-ref --format='%(refname)' refs/heads | grep -c codingame || true)" 0

# A run that dies with --push leaves no worktree.
echo 503 >"$STUB_DIR/${puzzle_url}_leaderboard_limit_100.status"
rc=0
out="$("$cscript" fetch toy --push 2>&1)" || rc=$?
rm "$STUB_DIR/${puzzle_url}_leaderboard_limit_100.status"
expect "failed run exit" "$rc" 1
expect "worktree removed after a failed run" "$(git -C "$clone" worktree list | wc -l | tr -d ' ')" 1

# A rejected push: the worktree is removed, no local branch is left, a rerun works.
mkdir -p "$bare/hooks"
printf '#!/bin/sh\nexit 1\n' >"$bare/hooks/pre-receive"
chmod +x "$bare/hooks/pre-receive"
rc=0
out="$("$cscript" fetch toy --push 2>&1)" || rc=$?
expect "rejected push exit" "$rc" 1
expect "worktree kept after a rejected push" "$(git -C "$clone" worktree list | wc -l | tr -d ' ')" 2
contains "rejected push says how to push by hand" "$out" "push them by hand: git -C "
kept="$(sed -n 's/^the push failed; the games are kept, committed as [0-9a-f]* in //p' <<<"$out")"
expect "kept worktree holds the commit" "$(git -C "$kept" log -1 --format=%s)" "chore(repo): codingame games: toy, 2 new games"
git -C "$clone" worktree remove --force "$kept"
expect "no local branch after a rejected push" "$(git -C "$clone" for-each-ref --format='%(refname)' refs/heads | grep -c codingame || true)" 0
rm "$bare/hooks/pre-receive"

# (2) --push: the branch holds only the game's files.
rc=0
out="$(CODINGAME_COMMIT_TRAILERS='Co-Authored-By: Test <t@example.com>' "$cscript" fetch toy --push 2>&1)" || rc=$?
expect "push exit" "$rc" 0
expect "subject" "$(git -C "$bare" log -1 --format=%s "$branch")" "chore(repo): codingame games: toy, 2 new games"
expect "trailer" "$(git -C "$bare" log -1 --format=%b "$branch" | head -n 1)" "Co-Authored-By: Test <t@example.com>"
expect "no local branch after a push" "$(git -C "$clone" for-each-ref --format='%(refname)' refs/heads | grep -c codingame || true)" 0
expect "only game files" "$(git -C "$bare" ls-tree -r --name-only "$branch" | grep -vc '^toy/' || true)" 0
expect "files pushed" "$(git -C "$bare" ls-tree -r --name-only "$branch" | grep -c 'logs/\|index.jsonl')" 3
expect "one commit" "$(git -C "$bare" rev-list --count "$branch")" 1
expect "worktree removed" "$(git -C "$clone" worktree list | wc -l | tr -d ' ')" 1

# (3) A new battle: a second commit on top, the old logs untouched.
log 400 0 '"seed=9"' >"$STUB_DIR/games_400_format_json.json"
echo "{\"submission_id\":77,\"battles\":[$(battle 400 true 2026-01-04T10:00:00.000Z),$(battle 300 true 2026-01-03T10:00:00.000Z),$(battle 200 true 2026-01-02T10:00:00.000Z)]}" \
  >"$STUB_DIR/${puzzle_url}_battles_limit_100.json"
first="$(git -C "$bare" rev-parse "$branch")"
rc=0
out="$("$cscript" fetch toy --push 2>&1)" || rc=$?
expect "second push exit" "$rc" 0
expect "second commit on top" "$(git -C "$bare" rev-parse "$branch^")" "$first"
expect "second subject" "$(git -C "$bare" log -1 --format=%s "$branch")" "chore(repo): codingame games: toy, 1 new game"
changed="$(git -C "$bare" diff --name-only "$first" "$branch" | grep -v 'leaderboard/' | tr '\n' ' ')"
expect "only the new log and the index changed" "$changed" "toy/index.jsonl toy/logs/400.json "
expect "index has three" "$(git -C "$bare" show "$branch:toy/index.jsonl" | wc -l | tr -d ' ')" 3
expect "worktree removed again" "$(git -C "$clone" worktree list | wc -l | tr -d ' ')" 1

# --- batch, replay and fetch-ids ---------------------------------------------

cd "$repo"
mkdir -p games/toy/releases
release_file="games/toy/releases/toy-v1.rs"
printf 'fn main() {\n\tprintln!("h\\u00e9llo \\"x\\" \303\251 \\\\");\n}\n' >"$release_file"
printf '# comment\n\nseed=1\n  seed=2  \n' >games/toy/codingame-seeds.txt
sleep_stub="$tmp_dir/sleep-stub"
# shellcheck disable=SC2016
printf '#!/usr/bin/env bash\necho "$*" >>"$STUB_DIR/sleeps.log"\n' >"$sleep_stub"
chmod +x "$sleep_stub"
export CODINGAME_SLEEP="$sleep_stub" CODINGAME_RETRY_WAIT=0
: >"$STUB_DIR/sleeps.log"

# The leaderboard has us (Mine) at rank 2.
echo '{"total":4,"rows":[{"rank":1,"nickname":"Alpha","agent_id":11},{"rank":2,"nickname":"Mine","agent_id":99,"me":true},{"rank":3,"nickname":"Beta","agent_id":22},{"rank":4,"nickname":"Gamma","agent_id":33}]}' \
  >"$STUB_DIR/${puzzle_url}_leaderboard_limit_100.json"
post_name="${puzzle_url}_test-games_wait_30_format_json"
posts() { cat "$STUB_DIR/posts.count" 2>/dev/null || echo 0; }
tglog() { # tglog <game id> <seed line> <opponent name> <opponent agent> <winner seat> <scores>
  local other=$((1 - $5))
  echo "{\"game_id\":$1,\"game_options\":\"$2\",\"agents\":[{\"index\":0,\"name\":\"Mine\",\"agent_id\":-1,\"me\":true},{\"index\":1,\"name\":\"$3\",\"agent_id\":$4}],\"frames\":[],\"scores\":$6,\"ranking\":[$5,$other]}"
}
limits() { # limits <remaining> <resets in>
  echo "{\"test_games\":{\"name\":\"test_games_1m\",\"limit\":10,\"used\":1,\"remaining\":$1,\"window_seconds\":60,\"resets_in_seconds\":$2},\"requests\":{\"remaining\":50}}"
}
enqueue() { # enqueue <queue name> <file name> <status> <body>
  mkdir -p "$STUB_DIR/$1.queue"
  printf '%s\n%s' "$3" "$4" >"$STUB_DIR/$1.queue/$2"
}
done_reply() { # done_reply <test game id> <log json> <remaining> <resets in>
  echo "{\"test_game_id\":$1,\"status\":\"done\",\"poll_url\":\"/api/v1/test-games/$1\",\"log\":$2,\"limits\":$(limits "$3" "$4")}"
}
bdata="$tmp_dir/bdata"

# A dry run prints the plan and writes nothing, and posts nothing.
run batch toy "$release_file" --top 2 --games-per-opponent 3 --name tdry --data "$tmp_dir/dry"
expect "dry run exit" "$rc" 0
contains "dry run plan" "$out" "rank 1  Alpha"
contains "dry run second opponent" "$out" "rank 3  Beta"
lacks "dry run skips us" "$out" "Mine"
lacks "dry run skips the rest" "$out" "Gamma"
contains "dry run maps cycle" "$out" "maps: seed=1 seed=2 seed=1"
contains "dry run total" "$out" "games: 6 to play of 6"
contains "dry run quota" "$out" "quota: 6 test games"
contains "dry run time" "$out" "about 3 minutes"
contains "dry run says so" "$out" "dry run: no game was played"
expect "dry run posts nothing" "$(posts)" 0
expect "dry run writes nothing" "$(find "$tmp_dir/dry" -mindepth 1 2>/dev/null | wc -l | tr -d ' ')" 0
run batch toy "$release_file" --top 2 --name tdry --push
expect "push without play" "$rc" 2

# --fresh-maps: the file's maps first, then fresh ones, distinct and below 2^53.
run batch toy "$release_file" --top 2 --games-per-opponent 5 --fresh-maps --name tfresh --data "$tmp_dir/dry"
expect "fresh maps exit" "$rc" 0
contains "fresh maps start with the file's" "$out" "maps: seed=1 seed=2 seed="
fresh="$(sed -n 's/.*maps: seed=1 seed=2 //p' <<<"$out")"
expect "three fresh maps" "$(wc -w <<<"$fresh" | tr -d ' ')" 3
expect "fresh maps are seeds below 2^53" \
  "$(for m in $fresh; do [[ $m =~ ^seed=[0-9]+$ ]] && ((${m#seed=} < (1 << 53))) && echo ok; done | sort -u)" ok
expect "fresh maps distinct" "$(tr ' ' '\n' <<<"$fresh" | sort -u | wc -l | tr -d ' ')" 3
contains "fresh maps total" "$out" "games: 10 to play of 10"
expect "fresh dry run writes nothing" "$(find "$tmp_dir/dry" -mindepth 1 2>/dev/null | wc -l | tr -d ' ')" 0
run fetch toy --fresh-maps
expect "fresh maps only with batch" "$rc" 2

# 2 opponents x 2 maps: a done game at once, a 202 then a poll, a 409 then
# success, a failed game then success; the first answer used up the quota.
enqueue "$post_name" 01 200 "$(done_reply 5001 "$(tglog 9001 seed=1 Alpha 11 0 '[300,100]')" 0 37)"
enqueue "$post_name" 02 202 '{"test_game_id":5002,"status":"running","poll_url":"/api/v1/test-games/5002","limits":'"$(limits 9 59)"'}'
enqueue "test-games_5002_wait_30_format_json" 01 200 "$(done_reply 5002 "$(tglog 9002 seed=1 Beta 22 1 '[100,300]')" 8 50)"
enqueue "$post_name" 03 409 '{"error":"test-game-running","test_game_id":5003,"poll_url":"/api/v1/test-games/5003"}'
enqueue "test-games_5003_wait_30_format_json" 01 200 '{"test_game_id":5003,"status":"done","log":{"game_id":1,"agents":[]}}'
enqueue "$post_name" 04 200 "$(done_reply 5004 "$(tglog 9003 seed=2 Alpha 11 0 '[200,200]')" 7 40)"
enqueue "$post_name" 05 200 '{"test_game_id":5005,"status":"failed","failure":"No code machine was available to run the game in time.","hint":"wait"}'
enqueue "$post_name" 06 200 "$(done_reply 5006 "$(tglog 9004 seed=2 Beta 22 0 '[300,100]')" 6 30)"
run batch toy "$release_file" --top 2 --games-per-opponent 2 --name tb1 --play --data "$bdata"
expect "batch exit" "$rc" 0
expect "six posts" "$(posts)" 6
expect "interleaved order, retries in place" \
  "$(for n in 1 2 3 4 5 6; do jq -r '[.opponents[0], .game_options] | join(":")' "$STUB_DIR/post-$n.json"; done | tr '\n' ' ')" \
  "11:seed=1 22:seed=1 11:seed=2 11:seed=2 22:seed=2 22:seed=2 "
contains "quota wait" "$(cat "$STUB_DIR/sleeps.log")" "37"
contains "quota message" "$out" "test game quota used up, waiting 37s"
contains "failed attempt reported" "$out" "attempt 1 failed (No code machine was available to run the game in time.)"
expect "no IDE flags, no replay" "$(jq -c '[.show_in_ide, .overwrite_ide_code, .overwrite_ide_game_parameters, .language, has("replay_game_id")]' "$STUB_DIR/post-1.json")" '[false,false,false,"Rust",false]'
expect "release sent unchanged" "$(jq -j '.code' "$STUB_DIR/post-1.json" | cmp - "$release_file" && echo same)" same
expect "release sent unchanged, last post" "$(jq -j '.code' "$STUB_DIR/post-6.json" | cmp - "$release_file" && echo same)" same
expect "logs stored" "$(find "$bdata/toy/logs" -name '*.json' -printf '%f\n' | sort | tr '\n' ' ')" "9001.json 9002.json 9003.json 9004.json "
expect "log without limits" "$(jq -c 'has("limits")' "$bdata/toy/logs/9001.json")" false
line9001='{"game_id":9001,"kind":"test","puzzle":"toy-puzzle","submission_id":null,"ended_at":"ENDED","fetched_at":"FETCHED","our_seat":0,"players":[{"seat":0,"name":"Mine","agent_id":-1,"me":true},{"seat":1,"name":"Alpha","agent_id":11}],"ranking":[0,1],"game_options":"seed=1","batch":"tb1","release":"toy-v1"}'
actual="$(sed -n 1p "$bdata/toy/index.jsonl")"
# The two times are read from the clock one after the other: they may differ by
# a second, or by a few on a busy machine.
fetched_at="$(jq -r '.fetched_at' <<<"$actual")"
ended_at="$(jq -r '.ended_at' <<<"$actual")"
line9001="${line9001/ENDED/$ended_at}"
expect "index line of 9001" "$actual" "${line9001/FETCHED/$fetched_at}"
expect "ended_at is when it was seen" "$(jq '(.fetched_at | fromdate) - (.ended_at | fromdate) | . >= 0 and . <= 10' <<<"$actual")" true
expect "index has four" "$(wc -l <"$bdata/toy/index.jsonl" | tr -d ' ')" 4
batch_json="$bdata/toy/batches/tb1.json"
expect "batch keys" "$(jq -c 'keys_unsorted' "$batch_json")" '["name","game","puzzle","release","release_sha256","created_at","leaderboard","opponents","seeds","games"]'
expect "batch header" "$(jq -c '[.name, .game, .puzzle, .release, .release_sha256, .seeds, .opponents]' "$batch_json")" \
  "[\"tb1\",\"toy\",\"toy-puzzle\",\"toy-v1\",\"$(sha256sum "$release_file" | cut -d' ' -f1)\",[\"seed=1\",\"seed=2\"],[{\"name\":\"Alpha\",\"agent_id\":11,\"rank\":1},{\"name\":\"Beta\",\"agent_id\":22,\"rank\":3}]]"
expect "batch games" "$(jq -c '[.games[] | [.opponent, .game_options, .status, .attempts, .test_game_id, .game_id, .failure]]' "$batch_json")" \
  '[["Alpha","seed=1","done",1,5001,9001,null],["Beta","seed=1","done",1,5002,9002,null],["Alpha","seed=2","done",1,5004,9003,null],["Beta","seed=2","done",2,5006,9004,null]]'
expect "game keys" "$(jq -c '.games[0] | keys_unsorted' "$batch_json")" '["opponent","agent_id","game_options","status","attempts","test_game_id","game_id","seconds","failure"]'
expect "seconds are numbers" "$(jq -c '[.games[].seconds | type] | unique' "$batch_json")" '["number"]'
snapshot_file="$bdata/toy/leaderboard/$(jq -r '.leaderboard' "$batch_json")"
expect "snapshot written, named in the batch" "$(jq -c '[.puzzle, (.rows | length)]' "$snapshot_file")" '["toy-puzzle",4]'
contains "result lines" "$out" "game 1/4: vs Alpha, seed=1, won,"
contains "lost line" "$out" "game 2/4: vs Beta, seed=1, lost,"
contains "draw line" "$out" "game 3/4: vs Alpha, seed=2, draw,"
contains "quota left shown" "$out" "quota left 9"
contains "totals" "$out" "Alpha: played 2, won 1, lost 0, drawn 1, failed 0"
contains "totals second" "$out" "Beta: played 2, won 1, lost 1, drawn 0, failed 0"
expect "no temporary file" "$(find "$bdata" -name '*.tmp' | wc -l | tr -d ' ')" 0

# Resume after an interruption: only the planned games are played.
jq -c '.games[2] |= (.status = "planned" | .attempts = 0 | .test_game_id = null | .game_id = null | .seconds = null)
  | .games[3] |= (.status = "planned" | .attempts = 0 | .test_game_id = null | .game_id = null | .seconds = null)' \
  "$batch_json" >"$tmp_dir/interrupted.json"
cp "$tmp_dir/interrupted.json" "$batch_json"
: >"$STUB_DIR/requests.log"
before="$(posts)"
enqueue "$post_name" 01 200 "$(done_reply 5011 "$(tglog 9011 seed=2 Alpha 11 1 '[100,300]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5012 "$(tglog 9012 seed=2 Beta 22 0 '[300,100]')" 4 10)"
run batch toy "$release_file" --top 5 --name tb1 --play --data "$bdata"
expect "resume exit" "$rc" 0
contains "resumed" "$out" "batch tb1 (resumed)"
expect "resume plays two" "$(($(posts) - before))" 2
expect "resume plays the planned ones" "$(for n in $((before + 1)) $((before + 2)); do jq -r '[.opponents[0], .game_options] | join(":")' "$STUB_DIR/post-$n.json"; done | tr '\n' ' ')" "11:seed=2 22:seed=2 "
expect "resume keeps its opponents" "$(jq -r '.opponents | length' "$batch_json")" 2
expect "resume statuses" "$(jq -r '[.games[].status] | join(",")' "$batch_json")" "done,done,done,done"
expect "resume ids" "$(jq -r '[.games[].game_id] | join(",")' "$batch_json")" "9001,9002,9011,9012"
expect "resume takes no new snapshot" "$(grep -c leaderboard "$STUB_DIR/requests.log" || true)" 0
expect "resume index" "$(jq -r '.game_id' "$bdata/toy/index.jsonl" | tr '\n' ' ')" "9001 9002 9003 9004 9011 9012 "

# A game that fails 3 times fails; a refused request fails at once; the rest are played.
enqueue "$post_name" 01 200 '{"test_game_id":5021,"status":"failed","failure":"The code machine failed to run the game.","hint":"again"}'
enqueue "$post_name" 02 200 '{"test_game_id":5022,"status":"failed","failure":"The code machine failed to run the game.","hint":"again"}'
enqueue "$post_name" 03 200 '{"test_game_id":5023,"status":"failed","failure":"The code machine failed to run the game.","hint":"again"}'
enqueue "$post_name" 04 200 "$(done_reply 5024 "$(tglog 9021 seed=2 Beta 22 0 '[300,100]')" 5 20)"
enqueue "$post_name" 05 400 '{"error":"request-rejected","code":"INVALID_OPPONENT","detail":"Not an opponent."}'
before="$(posts)"
run batch toy "$release_file" --opponents Beta --games-per-opponent 3 --name tfail --play --data "$bdata"
expect "failing batch exit" "$rc" 1
expect "failing batch posts" "$(($(posts) - before))" 5
expect "failing batch statuses" "$(jq -c '[.games[] | [.status, .attempts, .failure, .game_id]]' "$bdata/toy/batches/tfail.json")" \
  '[["failed",3,"The code machine failed to run the game.",null],["done",1,null,9021],["failed",1,"INVALID_OPPONENT",null]]'
contains "failure printed" "$out" "FAILED after 3 attempts: The code machine failed to run the game."
contains "rejection printed" "$out" "FAILED after 1 attempts: INVALID_OPPONENT"
contains "failure totals" "$out" "Beta: played 1, won 1, lost 0, drawn 0, failed 2"
expect "named opponent" "$(jq -r '.opponents[0] | "\(.name) \(.rank)"' "$bdata/toy/batches/tfail.json")" "Beta 3"
expect "failed game not stored" "$(find "$bdata/toy/logs" -name '*.json' | wc -l | tr -d ' ')" 7

# A 422 is not sent again; three in a row stop the batch, and stay planned.
for n in 1 2 3; do enqueue "$post_name" "0$n" 422 '{"status":422,"code":"ERROR_9","detail":"Something else"}'; done
before="$(posts)"
run batch toy "$release_file" --opponents Beta --games-per-opponent 4 --name t422 --play --data "$bdata"
expect "422 batch exit" "$rc" 1
expect "422 batch: asked once each" "$(($(posts) - before))" 3
contains "422 batch: said" "$out" "FAILED after 1 attempts: the test game request answered 422 (ERROR_9; Something else)"
contains "422 batch: stops" "$out" "stopping: 3 games failed in a row"
expect "422 batch: the games stay planned" "$(jq -c '[.games[].status]' "$bdata/toy/batches/t422.json")" '["planned","planned","planned","planned"]'

# A malformed answer fails the game with a message; the batch goes on.
enqueue "$post_name" 01 200 'not json'
enqueue "$post_name" 02 200 'not json'
enqueue "$post_name" 03 200 '{"test_game_id":5031,"status":"done","log":"text"}'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --name tbad --play --data "$bdata"
expect "malformed exit" "$rc" 1
contains "malformed message" "$out" "FAILED after 3 attempts: the finished test game has no usable log"
expect "malformed stores nothing" "$(find "$bdata/toy/logs" -name '*.json' | wc -l | tr -d ' ')" 7

# Setup errors: exit 2, nothing written.
run batch toy "$release_file" --opponents Nobody --name tno --play --data "$tmp_dir/no1"
expect "unknown player exit" "$rc" 2
contains "unknown player message" "$out" "Nobody is not in the leaderboard's top 100"
expect "unknown player writes nothing" "$(find "$tmp_dir/no1" -mindepth 1 2>/dev/null | wc -l | tr -d ' ')" 0
run batch toy "$release_file" --opponents Mine --name tno --data "$tmp_dir/no1"
expect "ourselves exit" "$rc" 2
run batch toy games/toy/releases/missing.rs --data "$tmp_dir/no1"
expect "missing release exit" "$rc" 2
printf 'fn main() {}\n' >"$tmp_dir/outside.rs"
run batch toy "$tmp_dir/outside.rs" --data "$tmp_dir/no1"
expect "release outside releases exit" "$rc" 2
contains "release outside message" "$out" "is not a .rs file of games/toy/releases/"
run batch toy "$release_file" --seeds "$tmp_dir/missing-seeds" --data "$tmp_dir/no1"
expect "missing seeds exit" "$rc" 2
run batch toy "$release_file" --top 0
expect "bad top" "$rc" 2
run replay toy "$release_file" --top 3
expect "option of another command" "$rc" 2
run batch toy
expect "batch without release" "$rc" 2

# replay: lost games against the named opponent, newest first, not yet replayed.
rdata="$tmp_dir/rdata"
mkdir -p "$rdata/toy"
rline() { # rline <id> <ended_at> <opponent> <ranking>
  echo "{\"game_id\":$1,\"kind\":\"ranking\",\"puzzle\":\"toy-puzzle\",\"submission_id\":7,\"ended_at\":\"$2\",\"fetched_at\":\"2026-02-01T00:00:00Z\",\"our_seat\":0,\"players\":[{\"seat\":0,\"name\":\"Mine\",\"agent_id\":-1,\"me\":true},{\"seat\":1,\"name\":\"$3\",\"agent_id\":1}],\"ranking\":$4,\"game_options\":\"seed=5\"}"
}
{
  rline 101 2026-01-05T00:00:00Z Alpha '[1,0]'
  rline 102 2026-01-04T00:00:00Z Alpha '[0,1]'
  rline 103 2026-01-03T00:00:00Z Beta '[1,0]'
  rline 104 2026-01-02T00:00:00Z Alpha '[1,0]'
  rline 105 2026-01-01T00:00:00Z Alpha '[1,0]'
  echo '{"game_id":8104,"kind":"replay","puzzle":"toy-puzzle","submission_id":null,"ended_at":null,"fetched_at":"x","our_seat":0,"players":[],"ranking":[0,1],"game_options":null,"replay_of":104,"release":"toy-v1"}'
  echo '{"game_id":8105,"kind":"replay","puzzle":"toy-puzzle","submission_id":null,"ended_at":null,"fetched_at":"x","our_seat":0,"players":[],"ranking":[0,1],"game_options":null,"replay_of":105,"release":"toy-v0"}'
} >"$rdata/toy/index.jsonl"
cp "$rdata/toy/index.jsonl" "$tmp_dir/rindex.before"
before="$(posts)"
run replay toy "$release_file" --opponents Alpha --data "$rdata"
expect "replay dry exit" "$rc" 0
expect "replay picks lost games against Alpha, not replayed" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "101 105 "
contains "replay dry says so" "$out" "dry run: no game was played"
expect "replay dry posts nothing" "$(posts)" "$before"
expect "replay dry writes nothing" "$(cmp "$rdata/toy/index.jsonl" "$tmp_dir/rindex.before" && echo same)" same
run replay toy "$release_file" --all --limit 3 --data "$rdata"
expect "replay --all, limit" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "101 102 103 "
run replay toy "$release_file" --opponents Alpha,Beta --limit 1 --data "$rdata"
expect "replay limit" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "101 "
enqueue "$post_name" 01 200 "$(done_reply 5101 "$(tglog 9101 seed=5 Alpha 11 0 '[300,100]')" 3 5)"
enqueue "$post_name" 02 200 "$(done_reply 5102 "$(tglog 9102 seed=5 Alpha 11 1 '[100,300]')" 2 4)"
run replay toy "$release_file" --opponents Alpha --play --data "$rdata"
expect "replay play exit" "$rc" 0
expect "replay posts" "$(($(posts) - before))" 2
expect "replay body" "$(jq -c '[.replay_game_id, has("opponents"), has("game_options"), .show_in_ide, .overwrite_ide_code, .overwrite_ide_game_parameters]' "$STUB_DIR/post-$((before + 1)).json")" '[101,false,false,false,false,false]'
expect "replay second body" "$(jq -c '.replay_game_id' "$STUB_DIR/post-$((before + 2)).json")" 105
expect "replay code unchanged" "$(jq -j '.code' "$STUB_DIR/post-$((before + 1)).json" | cmp - "$release_file" && echo same)" same
rep="$(grep '"game_id":9101' "$rdata/toy/index.jsonl")"
expect "replay index line" "$(jq -c 'del(.ended_at, .fetched_at)' <<<"$rep")" \
  '{"game_id":9101,"kind":"replay","puzzle":"toy-puzzle","submission_id":null,"our_seat":0,"players":[{"seat":0,"name":"Mine","agent_id":-1,"me":true},{"seat":1,"name":"Alpha","agent_id":11}],"ranking":[0,1],"game_options":"seed=5","replay_of":101,"release":"toy-v1"}'
expect "replay keys at the end" "$(jq -c 'keys_unsorted | .[-2:]' <<<"$rep")" '["replay_of","release"]'
expect "replay logs" "$(find "$rdata/toy/logs" -name '*.json' -printf '%f\n' | sort | tr '\n' ' ')" "9101.json 9102.json "
run replay toy "$release_file" --opponents Alpha --data "$rdata"
contains "replayed games are skipped" "$out" "0 games to play"
# --seat and --since narrow the games; both are checked.
{
  rline 106 2026-01-07T00:00:00Z Alpha '[0,1]' | jq -c '.our_seat = 1 | .players = [{seat:0,name:"Alpha",agent_id:1},{seat:1,name:"Mine",agent_id:-1,me:true}]'
  rline 107 2026-01-06T00:00:00Z Alpha '[0,1]' | jq -c '.our_seat = 1 | .players = [{seat:0,name:"Alpha",agent_id:1},{seat:1,name:"Mine",agent_id:-1,me:true}]'
} >>"$rdata/toy/index.jsonl"
run replay toy "$release_file" --opponents Alpha --all --seat 1 --data "$rdata"
expect "replay --seat 1" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "106 107 "
run replay toy "$release_file" --opponents Alpha --all --seat 0 --data "$rdata"
expect "replay --seat 0" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "102 "
run replay toy "$release_file" --opponents Alpha --all --seat 1 --since 2026-01-07 --data "$rdata"
expect "replay --since" "$(grep -o '^  [0-9]*' <<<"$out" | tr -d ' ' | tr '\n' ' ')" "106 "
# CodinGame drops old games: asked once each, no failure, and the older ones
# are left alone after three in a row.
gone='{"type":"https://www.codingame.com/api/v1/problems/request-rejected","status":422,"code":"ERROR_548","detail":"Game not found","hint":"Read the detail and the code, fix the request, then retry."}'
odata="$tmp_dir/odata"
mkdir -p "$odata/toy"
for n in 9 8 7 6 5 4 3; do rline "20$n" "2026-01-0${n}T00:00:00Z" Alpha '[1,0]'; done >"$odata/toy/index.jsonl"
before="$(posts)"
enqueue "$post_name" 01 422 "$gone"
enqueue "$post_name" 02 200 "$(done_reply 5201 "$(tglog 9201 seed=5 Alpha 11 0 '[300,100]')" 3 5)"
for n in 3 4 5; do enqueue "$post_name" "0$n" 422 "$gone"; done
run replay toy "$release_file" --play --data "$odata"
expect "replay of games that are gone: exit" "$rc" 0
expect "replay of games that are gone: asked once each" "$(($(posts) - before))" 5
contains "replay of games that are gone: said" "$out" "replay of 209: vs Alpha, CodinGame no longer has this game (the test game request answered 422 (ERROR_548; Game not found;"
contains "replay of games that are gone: stops" "$out" "and the 2 games left ended before them"
contains "replay of games that are gone: totals" "$out" "replayed: 1, failed: 0, no longer there: 4"
# Any other rejection is a failure, asked once and named.
before="$(posts)"
enqueue "$post_name" 01 422 '{"status":422,"code":"ERROR_9","detail":"Something else"}'
run replay toy "$release_file" --limit 1 --play --data "$odata"
expect "replay rejected: exit" "$rc" 1
expect "replay rejected: asked once" "$(($(posts) - before))" 1
contains "replay rejected: said" "$out" "FAILED after 1 attempts: the test game request answered 422 (ERROR_9; Something else)"
# "Game not found" for games of the last 7 days is a failure like any other.
before="$(posts)"
for n in 1 2 3; do enqueue "$post_name" "0$n" 422 "$gone"; done
CODINGAME_NOW="$(date -u -d 2026-01-10T00:00:00Z +%s)" run replay toy "$release_file" --play --data "$odata"
expect "replay of recent games that are gone: exit" "$rc" 1
expect "replay of recent games that are gone: posts" "$(($(posts) - before))" 3
contains "replay of recent games that are gone: stops" "$out" "stopping: 3 games failed in a row"
contains "replay of recent games that are gone: totals" "$out" "replayed: 0, failed: 3"
run replay toy "$release_file" --seat 2
expect "replay seat 0 or 1" "$rc" 2
run replay toy "$release_file" --since 2026-1-7
expect "replay since a date" "$rc" 2
run batch toy "$release_file" --seat 1
expect "seat is for replay" "$rc" 2

# fetch-ids: the logs of given ids, ours or not.
echo '{"game_id":8001,"game_options":"seed=3","agents":[{"index":0,"name":"Top1","agent_id":5},{"index":1,"name":"Top2","agent_id":6}],"frames":[],"scores":[1,0],"ranking":[0,1],"limits":{"x":1}}' \
  >"$STUB_DIR/games_8001_format_json.json"
tglog 8002 seed=4 Alpha 11 1 '[1,2]' >"$STUB_DIR/games_8002_format_json.json"
fdata="$tmp_dir/fdata"
run fetch-ids toy --kind test 8001 8002 8003 --data "$fdata"
expect "fetch-ids exit (8003 is unknown)" "$rc" 1
contains "fetch-ids summary" "$out" "stored: 2"
contains "fetch-ids failure" "$out" "failed: game 8003 answered 404"
expect "fetch-ids line of a game we did not play" "$(sed -n 1p "$fdata/toy/index.jsonl" | jq -c 'del(.fetched_at)')" \
  '{"game_id":8001,"kind":"test","puzzle":"toy-puzzle","submission_id":null,"ended_at":null,"our_seat":null,"players":[{"seat":0,"name":"Top1","agent_id":5},{"seat":1,"name":"Top2","agent_id":6}],"ranking":[0,1],"game_options":"seed=3"}'
expect "fetch-ids our game" "$(sed -n 2p "$fdata/toy/index.jsonl" | jq -c '[.game_id, .our_seat, .kind, .ended_at]')" '[8002,0,"test",null]'
expect "fetch-ids log without limits" "$(jq -c 'has("limits")' "$fdata/toy/logs/8001.json")" false
: >"$STUB_DIR/requests.log"
run fetch-ids toy 8001 8002 --data "$fdata"
expect "fetch-ids rerun exit" "$rc" 0
contains "fetch-ids rerun" "$out" "already stored: 2"
expect "fetch-ids rerun fetched nothing" "$(grep -c 'games/' "$STUB_DIR/requests.log" || true)" 0
run fetch-ids toy 8001 --kind bogus
expect "fetch-ids bad kind" "$rc" 2
run fetch-ids toy abc
expect "fetch-ids bad id" "$rc" 2
run fetch-ids toy
expect "fetch-ids without ids" "$rc" 2
echo '{"game_id":8099,"agents":[{"index":0,"name":"A","agent_id":1}],"ranking":[0],"scores":[1]}' >"$STUB_DIR/games_8098_format_json.json"
run fetch-ids toy 8098 --data "$fdata"
expect "fetch-ids refuses a log of another id" "$rc" 1

# The token never shows, and no submission is ever made.
lacks "token in output" "$out" "$token"
lacks "token in arguments" "$(cat "$STUB_DIR/requests.log")" "$token"
expect "token in the data" "$(grep -rlF -- "$token" "$bdata" "$rdata" "$fdata" "$STUB_DIR"/post-*.json || true)" ""
# Any use of "submissions" is caught, but the plain name of the file.
expect "no submissions endpoint in the script" "$(grep -v 'codingame-submissions\.txt' "$repo_root/scripts/codingame.sh" | grep -c submissions || true)" 0

# --push of a batch: a commit of the batch's files only.
clone2="$tmp_dir/clone2"
bare2="$tmp_dir/origin2.git"
git init -q --bare "$bare2"
git clone -q "$bare2" "$clone2" 2>/dev/null
mkdir -p "$clone2/scripts" "$clone2/games/toy/releases"
cp "$repo/scripts/codingame.sh" "$clone2/scripts/"
cp "$repo/games/toy/evaluation.env" "$clone2/games/toy/"
cp "$repo/games/toy/codingame-seeds.txt" "$clone2/games/toy/"
cp "$repo/$release_file" "$clone2/$release_file"
git -C "$clone2" add -A
git -C "$clone2" commit -q -m "chore(repo): stand-in"
enqueue "$post_name" 01 200 "$(done_reply 5201 "$(tglog 9201 seed=1 Beta 22 0 '[300,100]')" 5 20)"
rc=0
out="$(cd "$clone2" && CODINGAME_COMMIT_TRAILERS='Co-Authored-By: Test <t@example.com>' scripts/codingame.sh batch toy "$release_file" --opponents Beta --games-per-opponent 1 --name tp --play --push 2>&1)" || rc=$?
expect "batch push exit" "$rc" 0
expect "batch push subject" "$(git -C "$bare2" log -1 --format=%s refs/heads/claude/codingame-games)" "chore(repo): codingame games: toy, batch tp, 1 game"
expect "batch push files" "$(git -C "$bare2" ls-tree -r --name-only refs/heads/claude/codingame-games | sed 's|leaderboard/.*|leaderboard/X|' | tr '\n' ' ')" "toy/batches/tp.json toy/index.jsonl toy/leaderboard/X toy/logs/9201.json "
expect "batch push trailer" "$(git -C "$bare2" log -1 --format=%b refs/heads/claude/codingame-games | head -n 1)" "Co-Authored-By: Test <t@example.com>"
expect "batch push leaves no worktree" "$(git -C "$clone2" worktree list | wc -l | tr -d ' ')" 1

# --- review fixes: refusals, outages, resumes and pushes ---

# A 429 on starting a test game waits and starts again.
enqueue "$post_name" 01 "429 retry" '{"error":"rate-limited"}'
enqueue "$post_name" 02 200 "$(done_reply 5301 "$(tglog 9301 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --name t429 --play --data "$bdata"
expect "429 on start exit" "$rc" 0
expect "429 on start posts twice" "$(($(posts) - before))" 2
expect "429 on start stored" "$(jq -r '.games[0].status' "$bdata/toy/batches/t429.json")" "done"

# A 409 that is not a running test game of ours is a refusal, not waited for;
# three of them in a row stop the batch, leaving the games planned.
enqueue "$post_name" 01 409 '{"type":"https://www.codingame.com/api/v1/problems/test-game-running","status":409}'
enqueue "$post_name" 02 409 '{"type":"https://www.codingame.com/api/v1/problems/challenge-paused","status":409,"test_game_id":77}'
enqueue "$post_name" 03 409 '{"type":"https://www.codingame.com/api/v1/problems/challenge-paused","status":409}'
: >"$STUB_DIR/requests.log"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 5 --name t409 --play --data "$bdata"
expect "409 refusals exit" "$rc" 1
expect "409 refusals: three posts, no waiting" "$(($(posts) - before))" 3
expect "409 refusals poll nothing" "$(grep -c 'test-games/' "$STUB_DIR/requests.log" || true)" 0
contains "409 refusal named" "$out" "FAILED after 1 attempts: 409 challenge-paused"
contains "409 without test_game_id named" "$out" "409 test-game-running"
contains "stop message" "$out" "stopping: 3 games failed in a row"
expect "stopped games stay planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/t409.json")" "planned,planned,planned,planned,planned"

# An outage: 3 games failing 3 times each stop the batch after 9 starts; a
# resume plays the 5 games.
for n in 1 2 3 4 5 6 7 8 9; do
  enqueue "$post_name" "$(printf '%02d' "$n")" 200 '{"test_game_id":5400,"status":"failed","failure":"No code machine was available to run the game in time.","hint":"wait"}'
done
before="$(posts)"
run batch toy "$release_file" --opponents Beta --games-per-opponent 5 --name tstreak --play --data "$bdata"
expect "outage exit" "$rc" 1
expect "outage burns 9 starts" "$(($(posts) - before))" 9
contains "outage stop message" "$out" "stopping: 3 games failed in a row"
expect "outage leaves the games planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tstreak.json")" "planned,planned,planned,planned,planned"
for n in 1 2 3 4 5; do
  enqueue "$post_name" "$(printf '%02d' "$n")" 200 "$(done_reply "540$n" "$(tglog "930$((n + 1))" seed=1 Beta 22 0 '[300,100]')" 5 20)"
done
before="$(posts)"
run batch toy "$release_file" --opponents Beta --games-per-opponent 5 --name tstreak --play --data "$bdata"
expect "outage resume exit" "$rc" 0
expect "outage resume plays 5" "$(($(posts) - before))" 5
expect "outage resume done" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tstreak.json")" "done,done,done,done,done"

# A resume plays the games that failed for a reason other than a refusal, and
# not the refused ones (tfail: a failure of the service, and INVALID_OPPONENT).
enqueue "$post_name" 01 200 "$(done_reply 5501 "$(tglog 9501 seed=1 Beta 22 0 '[300,100]')" 5 20)"
before="$(posts)"
run batch toy "$release_file" --opponents Beta --games-per-opponent 3 --name tfail --play --data "$bdata"
expect "retry of failed games exit (the refused game stays failed)" "$rc" 1
expect "retry plays one game" "$(($(posts) - before))" 1
expect "retry statuses" "$(jq -c '[.games[] | [.status, .failure]]' "$bdata/toy/batches/tfail.json")" '[["done",null],["done",null],["failed","INVALID_OPPONENT"]]'

# Without --name an unfinished batch of the same release, maps and opponents is
# resumed, whatever day it was made; a finished one is not.
jq -c '.name = "1999-01-01-toy-v1-top2" | .created_at = "1999-01-01T00:00:00Z"
  | .games[2] |= (.status = "planned" | .attempts = 0 | .game_id = null | .test_game_id = null | .seconds = null)' \
  "$bdata/toy/batches/tb1.json" >"$bdata/toy/batches/1999-01-01-toy-v1-top2.json"
enqueue "$post_name" 01 200 "$(done_reply 5601 "$(tglog 9601 seed=2 Alpha 11 0 '[300,100]')" 5 20)"
before="$(posts)"
run batch toy "$release_file" --top 2 --games-per-opponent 2 --play --data "$bdata"
expect "auto resume exit" "$rc" 0
contains "auto resume says so" "$out" "resuming the unfinished batch 1999-01-01-toy-v1-top2"
expect "auto resume plays one game" "$(($(posts) - before))" 1
run batch toy "$release_file" --top 2 --games-per-opponent 2 --data "$bdata"
contains "a finished batch is not resumed" "$out" "(new)"
lacks "a finished batch is not resumed, name" "$out" "1999-01-01"

# fetch-ids that stores nothing pushes nothing.
tip="$(git -C "$bare2" rev-parse refs/heads/claude/codingame-games)"
rc=0
out="$(cd "$clone2" && scripts/codingame.sh fetch-ids toy 8003 --push 2>&1)" || rc=$?
expect "fetch-ids nothing exit" "$rc" 1
expect "fetch-ids nothing pushes nothing" "$(git -C "$bare2" rev-parse refs/heads/claude/codingame-games)" "$tip"
expect "fetch-ids nothing leaves no worktree" "$(git -C "$clone2" worktree list | wc -l | tr -d ' ')" 1

# A failure in the middle of a run still pushes the games stored so far.
newclone() { # newclone <name>: a clone with a bare origin and the stand-in files
  git init -q --bare "$tmp_dir/$1.git"
  git clone -q "$tmp_dir/$1.git" "$tmp_dir/$1" 2>/dev/null
  mkdir -p "$tmp_dir/$1/scripts" "$tmp_dir/$1/games/toy/releases"
  cp "$repo/scripts/codingame.sh" "$tmp_dir/$1/scripts/"
  cp "$repo/games/toy/evaluation.env" "$repo/games/toy/codingame-seeds.txt" "$tmp_dir/$1/games/toy/"
  cp "$repo/$release_file" "$tmp_dir/$1/$release_file"
  git -C "$tmp_dir/$1" add -A
  git -C "$tmp_dir/$1" commit -q -m "chore(repo): stand-in"
}
newclone clone3
enqueue "$post_name" 01 200 "$(done_reply 5701 "$(tglog 9701 seed=1 Beta 22 0 '[300,100]')" 5 20)"
for n in 02 03 04 05 06 07; do enqueue "$post_name" "$n" "429 retry" '{"error":"rate-limited"}'; done
rc=0
out="$(cd "$tmp_dir/clone3" && scripts/codingame.sh batch toy "$release_file" --opponents Beta --games-per-opponent 2 --name tpf --play --push 2>&1)" || rc=$?
expect "mid-run failure exit" "$rc" 1
contains "mid-run failure reported" "$out" "still rate limited"
expect "mid-run failure subject" "$(git -C "$tmp_dir/clone3.git" log -1 --format=%s refs/heads/claude/codingame-games)" "chore(repo): codingame games: toy, batch tpf, 1 game"
expect "mid-run failure pushed the log" "$(git -C "$tmp_dir/clone3.git" ls-tree -r --name-only refs/heads/claude/codingame-games | grep -c 'logs/9701.json')" 1
expect "mid-run failure leaves no worktree" "$(git -C "$tmp_dir/clone3" worktree list | wc -l | tr -d ' ')" 1
rm -rf "$STUB_DIR/$post_name.queue"

# A rejected push keeps the games, and says how to push them.
newclone clone4
mkdir -p "$tmp_dir/clone4.git/hooks"
printf '#!/bin/sh\nexit 1\n' >"$tmp_dir/clone4.git/hooks/pre-receive"
chmod +x "$tmp_dir/clone4.git/hooks/pre-receive"
enqueue "$post_name" 01 200 "$(done_reply 5801 "$(tglog 9801 seed=1 Beta 22 0 '[300,100]')" 5 20)"
rc=0
out="$(cd "$tmp_dir/clone4" && scripts/codingame.sh batch toy "$release_file" --opponents Beta --games-per-opponent 1 --name trej --play --push 2>&1)" || rc=$?
expect "rejected batch push exit" "$rc" 1
contains "rejected batch push: how to push" "$out" "push them by hand: git -C "
kept="$(sed -n 's/^the push failed; the games are kept, committed as [0-9a-f]* in //p' <<<"$out")"
expect "rejected batch push keeps the worktree" "$(git -C "$tmp_dir/clone4" worktree list | wc -l | tr -d ' ')" 2
expect "rejected batch push: the log is in the kept commit" "$(git -C "$kept" ls-tree -r --name-only HEAD | grep -c 'logs/9801.json')" 1
rm "$tmp_dir/clone4.git/hooks/pre-receive"
commit_id="$(git -C "$kept" rev-parse HEAD)"
git -C "$kept" push -q origin "$commit_id:refs/heads/claude/codingame-games"
expect "pushing by hand works" "$(git -C "$tmp_dir/clone4.git" log -1 --format=%s refs/heads/claude/codingame-games)" "chore(repo): codingame games: toy, batch trej, 1 game"

# A push rejected because another push landed in between: the games are
# built again on top of the new tip, the other push's files are kept, nothing
# is forced. The bare repository's post-receive hook, the first time, adds a
# commit of its own (a log and an index line of game 7777) after the push.
newclone clone6
cat >"$tmp_dir/clone6.git/hooks/post-receive" <<'HOOK'
#!/bin/sh
[ -f injected ] && exit 0
touch injected
ref=refs/heads/claude/codingame-games
tip=$(git rev-parse $ref)
export GIT_INDEX_FILE="$PWD/inject.idx"
git read-tree "$tip"
{ git show "$tip:toy/index.jsonl"; echo '{"game_id":7777,"kind":"ranking"}'; } >inject.tmp
git update-index --cacheinfo "100644,$(git hash-object -w inject.tmp),toy/index.jsonl"
git update-index --add --cacheinfo "100644,$(echo '{"game_id":7777}' | git hash-object -w --stdin),toy/logs/7777.json"
git update-ref $ref "$(git commit-tree "$(git write-tree)" -p "$tip" -m concurrent)"
HOOK
chmod +x "$tmp_dir/clone6.git/hooks/post-receive"
enqueue "$post_name" 01 200 "$(done_reply 5901 "$(tglog 9901 seed=1 Beta 22 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5902 "$(tglog 9902 seed=2 Beta 22 0 '[300,100]')" 4 10)"
rc=0
out="$(cd "$tmp_dir/clone6" && CODINGAME_PUBLISH_EVERY=1 scripts/codingame.sh batch toy "$release_file" --opponents Beta --games-per-opponent 2 --name tcon --play --push 2>&1)" || rc=$?
tip6="refs/heads/claude/codingame-games"
expect "concurrent push exit" "$rc" 0
contains "concurrent push: the rejection is reported" "$out" "the push was rejected (attempt 1 of 3)"
expect "concurrent push: the index is the union" "$(git -C "$tmp_dir/clone6.git" show "$tip6:toy/index.jsonl" | jq -r '.game_id' | sort -n | tr '\n' ' ')" "7777 9901 9902 "
expect "concurrent push: every log is there" "$(git -C "$tmp_dir/clone6.git" ls-tree -r --name-only "$tip6" | grep -c 'logs/')" 3
expect "concurrent push: the batch has both games" "$(git -C "$tmp_dir/clone6.git" show "$tip6:toy/batches/tcon.json" | jq '[.games[] | select(.status == "done")] | length')" 2
expect "concurrent push: three commits in a line" "$(git -C "$tmp_dir/clone6.git" rev-list --count "$tip6")-$(git -C "$tmp_dir/clone6.git" rev-list --merges --count "$tip6")" "3-0"
expect "concurrent push: the other push is kept in the history" "$(git -C "$tmp_dir/clone6.git" log --format=%s "$tip6" | grep -c '^concurrent$')" 1
expect "concurrent push leaves no worktree" "$(git -C "$tmp_dir/clone6" worktree list | wc -l | tr -d ' ')" 1
# The batch's pushes come every CODINGAME_PUBLISH_EVERY games, not only at the end.
expect "publishes as it goes" "$(git -C "$tmp_dir/clone6.git" log --format=%s "$tip6" | grep -c 'codingame games: toy, batch tcon')" 2

# --- daily collection: the quota floor, the time limit, the releases ---

lim_name="limits_puzzle_toy-puzzle"
lim24() { echo "{\"test_games\":[{\"name\":\"test_games_1h\",\"remaining\":3},{\"name\":\"test_games_24h\",\"remaining\":$1}],\"limits\":{}}"; }

# --keep stops, cleanly, before the game that would leave fewer than 100.
enqueue "$lim_name" 01 200 "$(lim24 102)"
enqueue "$lim_name" 02 200 "$(lim24 101)"
enqueue "$lim_name" 03 200 "$(lim24 100)"
enqueue "$post_name" 01 200 "$(done_reply 5401 "$(tglog 9401 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5402 "$(tglog 9402 seed=2 Gamma 33 0 '[300,100]')" 4 10)"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 4 --name tkeep --keep 100 --play --data "$bdata"
expect "keep exit" "$rc" 0
expect "keep plays two games" "$(($(posts) - before))" 2
contains "keep message" "$out" "stopped: 100 test games of the day left to the owner"
expect "keep leaves games planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tkeep.json")" "done,done,planned,planned"
expect "keep reads the limits before each start" "$(grep -c "limits?puzzle=toy-puzzle" "$STUB_DIR/requests.log")" 3
# Resumed without a floor, the rest is played.
enqueue "$post_name" 01 200 "$(done_reply 5403 "$(tglog 9403 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5404 "$(tglog 9404 seed=2 Gamma 33 0 '[300,100]')" 4 10)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 4 --name tkeep --play --data "$bdata"
expect "keep resume statuses" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tkeep.json")" "done,done,done,done"

# A batch with fresh maps, resumed, plays the maps its file holds.
enqueue "$post_name" 01 200 "$(done_reply 5405 "$(tglog 9405 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 3 --fresh-maps --name tfr --max-games 1 --play --data "$bdata"
expect "fresh batch first run" "$rc" 0
seeds1="$(jq -c '.seeds' "$bdata/toy/batches/tfr.json")"
fresh3="$(jq -r '.seeds[2]' "$bdata/toy/batches/tfr.json")"
enqueue "$post_name" 01 200 "$(done_reply 5406 "$(tglog 9406 seed=2 Gamma 33 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5407 "$(tglog 9407 "$fresh3" Gamma 33 0 '[300,100]')" 4 10)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 3 --fresh-maps --name tfr --play --data "$bdata"
expect "fresh batch resumed" "$rc" 0
expect "fresh batch keeps its maps" "$(jq -c '.seeds' "$bdata/toy/batches/tfr.json")" "$seeds1"
expect "resumed game on the stored fresh map" "$(jq -r '.game_options' "$STUB_DIR/post-$(posts).json")" "$fresh3"
expect "fresh batch done" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tfr.json")" "done,done,done"

# A limit that cannot be read stops the batch, with status 1, before any game.
echo 500 >"$STUB_DIR/$lim_name.status"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tkeep2 --keep 100 --play --data "$bdata"
expect "unreadable limits exit" "$rc" 1
contains "unreadable limits message" "$out" "cannot read the limits"
expect "unreadable limits plays nothing" "$(posts)" "$before"
rm "$STUB_DIR/$lim_name.status"
echo '{"test_games":[]}' >"$STUB_DIR/$lim_name.json"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tkeep2 --keep 100 --play --data "$bdata"
expect "no 24 h window exit" "$rc" 1
contains "no 24 h window message" "$out" "no test_games_24h window"
expect "no 24 h window plays nothing" "$(posts)" "$before"
rm "$STUB_DIR/$lim_name.json"
run batch toy "$release_file" --opponents Gamma --keep abc
expect "keep needs a number" "$rc" 2
# replay --keep stops at the same floor.
rkdata="$tmp_dir/rkeep"
mkdir -p "$rkdata/toy"
{
  rline 201 2026-01-05T00:00:00Z Gamma '[1,0]'
  rline 202 2026-01-04T00:00:00Z Gamma '[1,0]'
} >"$rkdata/toy/index.jsonl"
enqueue "$lim_name" 01 200 "$(lim24 101)"
enqueue "$lim_name" 02 200 "$(lim24 100)"
enqueue "$post_name" 01 200 "$(done_reply 5501 "$(tglog 9501 seed=5 Gamma 33 0 '[300,100]')" 5 20)"
before="$(posts)"
run replay toy "$release_file" --keep 100 --play --data "$rkdata"
expect "replay keep exit" "$rc" 0
expect "replay keep plays one game" "$(($(posts) - before))" 1
contains "replay keep message" "$out" "stopped: 100 test games of the day left to the owner"
run replay toy "$release_file" --max-hours abc
expect "replay max-hours needs a number" "$rc" 2

# --max-hours stops, cleanly, once the hours have passed (a clock file that
# every start of a test game moves on by 30 minutes).
echo 1000 >"$STUB_DIR/clock"
export CODINGAME_NOW="$STUB_DIR/clock"
for n in 1 2 3; do
  enqueue "$post_name" 0$n 200 "$(done_reply $((5410 + n)) "$(tglog $((9410 + n)) seed=1 Alpha 11 0 '[300,100]')" 5 20)"
done
before="$(posts)"
run batch toy "$release_file" --opponents Alpha --games-per-opponent 5 --name thours --max-hours 1.5 --play --data "$bdata"
expect "hours exit" "$rc" 0
expect "hours plays three games" "$(($(posts) - before))" 3
contains "hours message" "$out" "stopped: 1.5 hours have passed"
expect "hours leaves games planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/thours.json")" "done,done,done,planned,planned"
run batch toy "$release_file" --opponents Alpha --games-per-opponent 5 --name thours --max-hours 0 --play --data "$bdata"
expect "zero hours plays nothing" "$(($(posts) - before))" 3
unset CODINGAME_NOW
rm "$STUB_DIR/clock"
run batch toy "$release_file" --opponents Alpha --max-hours x
expect "max-hours needs a number" "$rc" 2

# A wait that would cross the deadline stops the run cleanly, without sleeping:
# the quota wait, and the wait before trying again.
export CODINGAME_NOW=1000
: >"$STUB_DIR/sleeps.log"
enqueue "$post_name" 01 200 "$(done_reply 5421 "$(tglog 9421 seed=1 Alpha 11 0 '[300,100]')" 0 7200)"
before="$(posts)"
run batch toy "$release_file" --opponents Alpha --games-per-opponent 2 --name tdl --max-hours 1 --play --data "$bdata"
expect "deadline quota wait exit" "$rc" 0
expect "deadline quota wait plays one game" "$(($(posts) - before))" 1
contains "deadline quota wait message" "$out" "stopped: the next game cannot start before the deadline (the quota window resets in 7200 s)"
expect "deadline quota wait does not sleep" "$(cat "$STUB_DIR/sleeps.log")" ""
expect "deadline quota wait leaves a game planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tdl.json")" "done,planned"
enqueue "$post_name" 01 200 '{"test_game_id":5422,"status":"failed","failure":"No code machine."}'
before="$(posts)"
CODINGAME_RETRY_WAIT=5000 run batch toy "$release_file" --opponents Alpha --games-per-opponent 2 --name tdl --max-hours 1 --play --data "$bdata"
expect "deadline retry wait exit" "$rc" 0
expect "deadline retry wait plays one start" "$(($(posts) - before))" 1
contains "deadline retry wait message" "$out" "(the retry wait in 5000 s)"
expect "deadline retry wait does not sleep" "$(cat "$STUB_DIR/sleeps.log")" ""
expect "deadline retry wait leaves the game planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tdl.json")" "done,planned"
# replay --max-hours: the quota wait that would cross the deadline stops it.
rhdata="$tmp_dir/rhours"
mkdir -p "$rhdata/toy"
{
  rline 301 2026-01-05T00:00:00Z Alpha '[1,0]'
  rline 302 2026-01-04T00:00:00Z Alpha '[1,0]'
} >"$rhdata/toy/index.jsonl"
enqueue "$post_name" 01 200 "$(done_reply 5431 "$(tglog 9431 seed=5 Alpha 11 0 '[300,100]')" 0 20000)"
before="$(posts)"
run replay toy "$release_file" --max-hours 1 --play --data "$rhdata"
expect "replay deadline exit" "$rc" 0
expect "replay deadline plays one game" "$(($(posts) - before))" 1
contains "replay deadline message" "$out" "stopped: the next game cannot start before the deadline (the quota window resets in 20000 s)"
expect "replay deadline does not sleep" "$(cat "$STUB_DIR/sleeps.log")" ""
unset CODINGAME_NOW

# The floor is read before every start, retries included.
enqueue "$lim_name" 01 200 "$(lim24 500)"
enqueue "$lim_name" 02 200 "$(lim24 500)"
enqueue "$post_name" 01 200 '{"test_game_id":5423,"status":"failed","failure":"No code machine."}'
enqueue "$post_name" 02 200 "$(done_reply 5424 "$(tglog 9424 seed=2 Alpha 11 0 '[300,100]')" 5 20)"
requests_before="$(grep -c "limits?puzzle=toy-puzzle" "$STUB_DIR/requests.log" || true)"
run batch toy "$release_file" --opponents Alpha --games-per-opponent 2 --name tdl --keep 100 --play --data "$bdata"
expect "floor read before each start" "$(($(grep -c "limits?puzzle=toy-puzzle" "$STUB_DIR/requests.log") - requests_before))" 2

# A TERM during a wait publishes what was stored (--push), removes the
# worktree and exits non-zero. The stub sleep sends TERM to the script.
term_stub="$tmp_dir/term-stub"
# shellcheck disable=SC2016
printf '#!/usr/bin/env bash\nkill -TERM "$PPID"\nexec sleep 30\n' >"$term_stub"
chmod +x "$term_stub"
newclone clone5
enqueue "$post_name" 01 200 "$(done_reply 5431 "$(tglog 9431 seed=1 Beta 22 0 '[300,100]')" 0 20)"
rc=0
out="$(cd "$tmp_dir/clone5" && CODINGAME_SLEEP="$term_stub" scripts/codingame.sh batch toy "$release_file" --opponents Beta --games-per-opponent 2 --name tterm --play --push 2>&1)" || rc=$?
expect "TERM exit" "$rc" 143
expect "TERM pushed the stored game" "$(git -C "$tmp_dir/clone5.git" ls-tree -r --name-only refs/heads/claude/codingame-games | grep -c 'logs/9431.json')" 1
expect "TERM leaves no worktree" "$(git -C "$tmp_dir/clone5" worktree list | wc -l | tr -d ' ')" 1

# The release of ranking games, from the submissions file.
fdata2="$tmp_dir/fdata2"
run fetch toy --data "$fdata2"
contains "no release: warning" "$out" "warning: submission 77 has no release in games/toy/codingame-submissions.txt"
expect "no release: no key" "$(jq -s '[.[] | has("release")] | any' "$fdata2/toy/index.jsonl")" false
printf '# comment\n\n41 other-v0 2026-01-01\n77 toy-v1 2026-01-02\n' >games/toy/codingame-submissions.txt
cp "$fdata2/toy/index.jsonl" "$tmp_dir/index-before.jsonl"
requests_before="$(wc -l <"$STUB_DIR/requests.log")"
run fetch toy --backfill-releases --data "$fdata2"
expect "backfill exit" "$rc" 0
expect "backfill makes no request" "$(wc -l <"$STUB_DIR/requests.log")" "$requests_before"
expect "backfill adds the release at the end" "$(jq -c '[keys_unsorted[-1], .release]' "$fdata2/toy/index.jsonl" | sort -u)" '["release","toy-v1"]'
expect "backfill keeps the rest" "$(jq -c 'del(.release)' "$fdata2/toy/index.jsonl")" "$(cat "$tmp_dir/index-before.jsonl")"
cp "$fdata2/toy/index.jsonl" "$tmp_dir/index-after.jsonl"
run fetch toy --backfill-releases --data "$fdata2"
expect "backfill is idempotent" "$(cmp "$fdata2/toy/index.jsonl" "$tmp_dir/index-after.jsonl" && echo same)" same
contains "backfill second run" "$out" "releases added: 0"
fdata3="$tmp_dir/fdata3"
run fetch toy --data "$fdata3"
expect "fetch adds the release" "$(jq -r '.release' "$fdata3/toy/index.jsonl" | sort -u)" "toy-v1"
expect "release is the last key" "$(jq -r 'keys_unsorted[-1]' "$fdata3/toy/index.jsonl" | sort -u)" "release"
lacks "no warning when listed" "$out" "warning: submission"
run batch toy "$release_file" --backfill-releases
expect "backfill is for fetch only" "$rc" 2
rm games/toy/codingame-submissions.txt

# --- the workflow's needs (ADR 0058): --max-games and a refused token ---

# --max-games N stops, cleanly, after N games started in this run.
enqueue "$post_name" 01 200 "$(done_reply 5501 "$(tglog 9501 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5502 "$(tglog 9502 seed=2 Gamma 33 0 '[300,100]')" 4 10)"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 4 --name tmax --max-games 2 --play --data "$bdata"
expect "max-games exit" "$rc" 0
expect "max-games plays two games" "$(($(posts) - before))" 2
contains "max-games message" "$out" "stopped: 2 games started in this run"
expect "max-games leaves games planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tmax.json")" "done,done,planned,planned"
run batch toy "$release_file" --opponents Gamma --max-games 0
expect "max-games needs a positive number" "$rc" 2
run fetch toy --max-games 2
expect "max-games is for batch only" "$rc" 2

# --until-newer-release stops, cleanly, before a game when main holds a newer
# release; the same or an older release, or none read, does not stop it.
newest_stub="$tmp_dir/newest.sh"
printf '#!/usr/bin/env bash\ncat "%s"\n' "$tmp_dir/newest.txt" >"$newest_stub"
chmod +x "$newest_stub"
export CODINGAME_NEWEST_RELEASE="$newest_stub"
echo toy-v2 >"$tmp_dir/newest.txt"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tnewer --until-newer-release --play --data "$bdata"
expect "newer release exit" "$rc" 0
expect "newer release plays nothing" "$(posts)" "$before"
contains "newer release message" "$out" "stopped: a newer release, toy-v2, is on main"
expect "newer release leaves games planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tnewer.json")" "planned,planned"
for same in toy-v1 toy-v0 none; do
  if [[ $same == none ]]; then : >"$tmp_dir/newest.txt"; else echo "$same" >"$tmp_dir/newest.txt"; fi
  enqueue "$post_name" 01 200 "$(done_reply 5601 "$(tglog 9601 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
  before="$(posts)"
  run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --name "tsame-$same" --until-newer-release --play --data "$bdata"
  expect "newest $same exit" "$rc" 0
  expect "newest $same plays the game" "$(($(posts) - before))" 1
done
# Checked again only after CODINGAME_NEWER_EVERY seconds: with 0, before
# every game; a release merged after the first game stops the second.
cat >"$newest_stub" <<STUB
#!/usr/bin/env bash
f="$tmp_dir/calls"
n=\$(cat "\$f" 2>/dev/null || echo 0)
echo \$((n + 1)) >"\$f"
if ((n == 0)); then echo toy-v1; else echo toy-v2; fi
STUB
rm -f "$tmp_dir/calls"
export CODINGAME_NEWER_EVERY=0
enqueue "$post_name" 01 200 "$(done_reply 5701 "$(tglog 9701 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 3 --name tlater --until-newer-release --play --data "$bdata"
expect "later release exit" "$rc" 0
expect "later release: one game, then the stop" "$(($(posts) - before))" 1
expect "later release leaves the rest planned" "$(jq -r '[.games[].status] | join(",")' "$bdata/toy/batches/tlater.json")" "done,planned,planned"
# With the default interval (300 s), main is read once before the first
# game: a release that arrives after it does not stop the second game.
unset CODINGAME_NEWER_EVERY
rm -f "$tmp_dir/calls"
enqueue "$post_name" 01 200 "$(done_reply 5801 "$(tglog 9801 seed=1 Gamma 33 0 '[300,100]')" 5 20)"
enqueue "$post_name" 02 200 "$(done_reply 5802 "$(tglog 9802 seed=2 Gamma 33 0 '[300,100]')" 4 10)"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tinterval --until-newer-release --play --data "$bdata"
expect "interval exit" "$rc" 0
expect "interval: both games" "$(($(posts) - before))" 2
expect "interval: main read once" "$(cat "$tmp_dir/calls")" 1
unset CODINGAME_NEWEST_RELEASE
run fetch toy --until-newer-release
expect "until-newer-release is for batch only" "$rc" 2

# --- a test day (ADR 0067): a candidate beside the release ---------------------

cdata="$tmp_dir/cdata"
cand_file="$tmp_dir/cand.rs"
printf 'fn main() { /* candidate */ }\n' >"$cand_file"
cand_sha="$(sha256sum "$cand_file" | cut -d' ' -f1)"
rel_sha="$(sha256sum "$release_file" | cut -d' ' -f1)"
cdone() { # cdone <post file name> <test id> <log id> <seed> <winner seat> <scores>
  enqueue "$post_name" "$1" 200 "$(done_reply "$2" "$(tglog "$3" "$4" Gamma 33 "$5" "$6")" 5 20)"
}

# Options: together or neither; a name that is valid, not the release's, not
# a release's look; a file that exists and is a .rs file.
run batch toy "$release_file" --opponents Gamma --candidate "$cand_file" --data "$cdata"
expect "candidate without a name" "$rc" 2
run batch toy "$release_file" --opponents Gamma --candidate-name E1 --data "$cdata"
expect "a name without a candidate" "$rc" 2
run batch toy "$release_file" --opponents Gamma --candidate "$cand_file" --candidate-name toy-v1 --data "$cdata"
expect "the release's name" "$rc" 2
run batch toy "$release_file" --opponents Gamma --candidate "$cand_file" --candidate-name toy-v7 --data "$cdata"
expect "a name that looks like a release" "$rc" 2
run batch toy "$release_file" --opponents Gamma --candidate "$cand_file" --candidate-name '-bad' --data "$cdata"
expect "an invalid name" "$rc" 2
run batch toy "$release_file" --opponents Gamma --candidate "$tmp_dir/none.rs" --candidate-name E1 --data "$cdata"
expect "a missing candidate file" "$rc" 2
cp "$cand_file" "$tmp_dir/cand.txt"
run batch toy "$release_file" --opponents Gamma --candidate "$tmp_dir/cand.txt" --candidate-name E1 --data "$cdata"
expect "a candidate that is not .rs" "$rc" 2
run fetch toy --candidate-of-the-day
expect "candidate-of-the-day is for batch only" "$rc" 2

# A dry run writes nothing.
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$cand_file" --candidate-name E1 --data "$cdata"
expect "candidate dry run exit" "$rc" 0
contains "candidate dry run says the candidate" "$out" "release toy-v1, candidate E1"
contains "candidate dry run plans 2 x K games" "$out" "games: 4 to play of 4"
expect "candidate dry run writes nothing" "$(find "$cdata" -type f 2>/dev/null | wc -l | tr -d ' ')" 0

# Two maps, one opponent: four games, the release first on map 0, the
# candidate first on map 1.
cdone 01 6001 9901 seed=1 0 '[300,100]'
cdone 02 6002 9902 seed=1 1 '[100,300]'
cdone 03 6003 9903 seed=2 0 '[200,200]'
cdone 04 6004 9904 seed=2 0 '[300,100]'
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$cand_file" --candidate-name E1 --name tc1 --play --data "$cdata"
expect "candidate batch exit" "$rc" 0
expect "candidate batch posts" "$(($(posts) - before))" 4
cb="$cdata/toy/batches/tc1.json"
expect "candidate batch keys" "$(jq -c 'keys_unsorted' "$cb")" '["name","game","puzzle","release","release_sha256","candidate","candidate_sha256","created_at","leaderboard","opponents","seeds","games"]'
expect "candidate in the batch" "$(jq -c '[.release, .release_sha256, .candidate, .candidate_sha256]' "$cb")" "[\"toy-v1\",\"$rel_sha\",\"E1\",\"$cand_sha\"]"
expect "pairs and alternation" "$(jq -r '[.games[] | "\(.game_options):\(.bot)"] | join(" ")' "$cb")" \
  "seed=1:release seed=1:candidate seed=2:candidate seed=2:release"
expect "game keys with a bot" "$(jq -c '.games[0] | keys_unsorted' "$cb")" '["opponent","agent_id","game_options","bot","status","attempts","test_game_id","game_id","seconds","failure"]'
expect "all done" "$(jq -r '[.games[].status] | join(",")' "$cb")" "done,done,done,done"
sent=""
for n in 1 2 3 4; do
  if jq -j '.code' "$STUB_DIR/post-$((before + n)).json" | cmp -s - "$release_file"; then sent+="release "; 
  elif jq -j '.code' "$STUB_DIR/post-$((before + n)).json" | cmp -s - "$cand_file"; then sent+="candidate "; else sent+="other "; fi
done
expect "the code sent per bot" "$sent" "release candidate candidate release "
expect "the index's release per game" "$(jq -r 'select(.batch == "tc1") | "\(.game_id):\(.release)"' "$cdata/toy/index.jsonl" | tr '\n' ' ')" \
  "9901:toy-v1 9902:E1 9903:E1 9904:toy-v1 "
expect "the stored candidate" "$(cmp "$cdata/toy/candidates/E1.rs" "$cand_file" && echo same)" same
contains "totals of the release" "$out" "Gamma, release: played 2, won 2, lost 0, drawn 0, failed 0, not played 0"
contains "totals of the candidate" "$out" "Gamma, candidate: played 2, won 0, lost 1, drawn 1, failed 0, not played 0"
contains "a candidate game's line" "$out" "game 2/4: vs Gamma (candidate), seed=1, lost,"
contains "a release game's line" "$out" "game 1/4: vs Gamma, seed=1, won,"

# The summary splits the totals by bot.
printf 'fetched: 0\n' >"$tmp_dir/sum-fetch.log"
printf '%s\n' "$out" >"$tmp_dir/sum-batch.log"
sum_out="$(CODINGAME_DATA_REF=refs/heads/missing "$repo_root/scripts/codingame-summary.sh" toy "$tmp_dir/sum-fetch.log" "$tmp_dir/sum-batch.log")"
contains "summary: release totals" "$sum_out" "Gamma, release: played 2, won 2"
contains "summary: candidate totals" "$sum_out" "Gamma, candidate: played 2, won 0, lost 1, drawn 1"
contains "summary: games played by bot" "$sum_out" "played in this run: 4 (release 2, candidate 2)"

# The same name with another file is refused, and nothing is played or stored.
printf 'fn main() { /* another */ }\n' >"$tmp_dir/cand2.rs"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$tmp_dir/cand2.rs" --candidate-name E1 --name tc1b --play --data "$cdata"
expect "a SHA mismatch is refused" "$rc" 2
contains "a SHA mismatch says why" "$out" "another SHA-256"
expect "a SHA mismatch plays nothing" "$(posts)" "$before"
expect "a SHA mismatch keeps the stored file" "$(cmp "$cdata/toy/candidates/E1.rs" "$cand_file" && echo same)" same
expect "a SHA mismatch makes no batch" "$([[ -f $cdata/toy/batches/tc1b.json ]] && echo yes || echo no)" no
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$tmp_dir/cand2.rs" --candidate-name E1 --name tc1b --data "$cdata"
expect "a SHA mismatch is refused in a dry run too" "$rc" 2
# The same file again is stored once, not an error.
cdone 01 6005 9905 seed=1 0 '[300,100]'
cdone 02 6006 9906 seed=1 0 '[300,100]'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --candidate "$cand_file" --candidate-name E1 --name tc1c --play --data "$cdata"
expect "the same candidate again" "$rc" 0
expect "one stored file" "$(find "$cdata/toy/candidates" -type f -printf '%f ')" "E1.rs "

# Resuming: by name, a batch with a candidate and one without do not mix.
run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --name tc1c --play --data "$cdata"
expect "a batch with a candidate is not resumed without one (by name)" "$rc" 2
contains "... and says why" "$out" "another candidate"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 1 --candidate "$tmp_dir/cand2.rs" --candidate-name E2 --name tc1c --play --data "$cdata"
expect "another candidate does not resume it (by name)" "$rc" 2
# By the default name: the newest unfinished one that matches.
cdone 01 6011 9911 seed=1 0 '[300,100]'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$cand_file" --candidate-name E1 --max-games 1 --play --data "$cdata"
expect "an unfinished candidate batch, no name" "$rc" 0
contains "a default name has the candidate's" "$out" "$(date -u +%F)-toy-v1-E1-Gamma"
dn="$(date -u +%F)-toy-v1-E1-Gamma"
expect "one game played, three planned" "$(jq -r '[.games[].status] | join(",")' "$cdata/toy/batches/$dn.json")" "done,planned,planned,planned"
cp "$cdata/toy/batches/$dn.json" "$tmp_dir/$dn.keep"
cdone 01 6012 9912 seed=1 1 '[100,300]'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$cand_file" --candidate-name E1 --max-games 1 --play --data "$cdata"
contains "the same candidate resumes it" "$out" "resuming the unfinished batch $dn"
cp "$tmp_dir/$dn.keep" "$cdata/toy/batches/$dn.json"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --data "$cdata"
contains "a release batch does not resume a candidate batch" "$out" "(new)"
lacks "... not that one" "$out" "resuming"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$tmp_dir/cand2.rs" --candidate-name E2 --data "$cdata"
contains "another candidate does not resume it" "$out" "(new)"
lacks "... not that one either" "$out" "resuming"
# And a candidate batch does not resume a release batch.
cnorm="$tmp_dir/cnorm"
cdone 01 6021 9921 seed=1 0 '[300,100]'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --max-games 1 --play --data "$cnorm"
expect "an unfinished release batch" "$rc" 0
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate "$cand_file" --candidate-name E1 --data "$cnorm"
contains "a candidate batch does not resume a release batch" "$out" "(new)"
lacks "... not that one (release)" "$out" "resuming"

# --candidate-of-the-day: today's unfinished test day, with its stored file.
cp "$tmp_dir/$dn.keep" "$cdata/toy/batches/$dn.json"
before="$(posts)"
cdone 01 6031 9931 seed=1 0 '[300,100]'
run batch toy "$release_file" --opponents Gamma --games-per-opponent 500 --name "$(date -u +%F)-toy-v1-Gamma" --candidate-of-the-day --max-games 1 --play --data "$cdata"
expect "candidate of the day exit" "$rc" 0
contains "candidate of the day says so" "$out" "candidate of the day: resuming the test day $dn (candidate E1)"
expect "candidate of the day resumes that batch" "$(jq -r '[.games[].status] | join(",")' "$cdata/toy/batches/$dn.json")" "done,done,planned,planned"
sent="$(jq -j '.code' "$STUB_DIR/post-$((before + 1)).json" | cmp -s - "$cand_file" && echo candidate || echo other)"
expect "candidate of the day sends the stored candidate" "$sent" candidate
expect "candidate of the day makes no other batch" "$(find "$cdata/toy/batches" -name '*-toy-v1-Gamma.json' | wc -l | tr -d ' ')" 0
# Today's test day, done: no normal batch that day.
jq -c '.games[].status = "done"' "$cdata/toy/batches/$dn.json" >"$tmp_dir/finished.json"
cp "$tmp_dir/finished.json" "$cdata/toy/batches/$dn.json"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tafter --candidate-of-the-day --play --data "$cdata"
expect "after today's finished test day, exit" "$rc" 0
# (The newest of the test days made today here, all in the same second.)
contains "... says the test day is done" "$out" "is done, no normal batch today"
expect "... plays nothing" "$(posts)" "$before"
expect "... makes no batch" "$(find "$cdata/toy/batches" -name 'tafter.json' | wc -l | tr -d ' ')" 0
# Another day's test day is left alone: the normal batch is made.
# (In a data directory of its own: the others hold test days made today.)
cold="$tmp_dir/cold"
mkdir -p "$cold/toy/batches" "$cold/toy/candidates"
jq -c '.created_at = "1999-01-01T00:00:00Z"' "$tmp_dir/$dn.keep" >"$cold/toy/batches/$dn.json"
cp "$cand_file" "$cold/toy/candidates/E1.rs"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tnormal --candidate-of-the-day --data "$cold"
contains "another day's test day is ignored" "$out" "candidate of the day: no unfinished test day today, the normal batch"
contains "... the normal batch is made" "$out" "batch tnormal (new): release toy-v1, puzzle"
# A release batch of today is not a test day.
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate-of-the-day --data "$cnorm"
contains "a normal batch is not a test day" "$out" "no unfinished test day today"
# A stored candidate that was changed is refused.
cp "$tmp_dir/$dn.keep" "$cdata/toy/batches/$dn.json"
printf 'changed\n' >"$cdata/toy/candidates/E1.rs"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --candidate-of-the-day --play --data "$cdata"
expect "a changed stored candidate is refused" "$rc" 2
contains "... says why" "$out" "SHA-256"
cp "$cand_file" "$cdata/toy/candidates/E1.rs"

# A 401 is a refused token: exit 3, a message that names ADR 0058, nothing
# played, and the token's text nowhere.
echo 401 >"$STUB_DIR/$puzzle_url.status"
before="$(posts)"
run batch toy "$release_file" --opponents Gamma --games-per-opponent 2 --name tauth --play --data "$bdata"
expect "401 exit" "$rc" 3
contains "401 message" "$out" "CodinGame refused the token"
contains "401 names the ADR" "$out" "ADR 0058"
lacks "401 does not print the token" "$out" "$(cat "$CODINGAME_TOKEN_FILE")"
expect "401 plays nothing" "$(posts)" "$before"
run fetch toy --data "$tmp_dir/data401"
expect "401 on fetch exits 3 too" "$rc" 3
rm "$STUB_DIR/$puzzle_url.status"

if ((failures > 0)); then
  echo "$failures of $checks codingame checks failed" >&2
  exit 1
fi
echo "ok   codingame.sh: $checks checks"
