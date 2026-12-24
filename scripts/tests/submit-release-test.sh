#!/usr/bin/env bash
# Tests scripts/submit-release.sh without the network: a stand-in for curl
# answers from synthetic JSON (made-up players and games) or from queues of
# answers and counts the POSTs; a stand-in for sleep logs the waits and moves a
# stand-in clock. Needs git and jq. Usage: scripts/tests/submit-release-test.sh
set -euo pipefail

cd "$(dirname "$0")/../.."
repo_root="$PWD"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
unset CODINGAME_API CODINGAME_PACE CODINGAME_NOW CODINGAME_FOLLOW_SECONDS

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

# A stand-in repository with a game that has a puzzle.
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.com GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.com
repo="$tmp_dir/repo"
toy="$repo/games/toy"
mkdir -p "$repo/scripts" "$toy/releases" "$toy/probes" "$toy/journal"
cp "$repo_root/scripts/submit-release.sh" "$repo/scripts/"
# A stand-in for results-tables.sh (tested apart): it logs its arguments.
# shellcheck disable=SC2016
printf '#!/usr/bin/env bash\necho "$*" >>"$STUB_DIR/tables.log"\n' >"$repo/scripts/results-tables.sh"
chmod +x "$repo/scripts/results-tables.sh"
printf 'SEED=1\nCODINGAME_PUZZLE=toy-puzzle\n' >"$toy/evaluation.env"
printf 'fn main() {\n    println!("\303\251 \360\237\230\200 \\"q\\" \\\\");\n}\n' >"$toy/releases/toy-v001.rs"
printf 'fn main() {}\n' >"$toy/releases/toy-v002.rs"
printf 'fn main() { }\n' >"$toy/probes/toy-e007-k1.rs"
printf 'fn main() {}\n' >"$toy/outside.rs"
entry() { # entry <file name> <release> <cg_rank as written>
  printf -- '---\nid: %s\nrelease: %s\ncg_rank: %s\n---\n## Why\n\ncg_rank: none in the text stays.\n' "${1%%-*}" "$2" "$3" >"$toy/journal/$1"
}
entry E001-first.md toy-v001 none
entry E007-probe.md none 'not reported'
entry E010-a.md toy-v002 none
entry E011-b.md toy-v002 none
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" commit -q -m "chore(repo): stand-in"
git -C "$repo" update-ref refs/remotes/origin/main HEAD
script="$repo/scripts/submit-release.sh"
submissions="$toy/codingame-submissions.txt"

# The stand-in curl: as in codingame-test.sh, the URL after the base names the
# answer; <name>.queue holds answers used one at a time (first line: status).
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
    -X | --connect-timeout | --max-time) shift 2 ;;
    --data-binary) postfile="${2#@}"; shift 2 ;;
    -sS) shift ;;
    *) url="$1"; shift ;;
  esac
done
echo "$all" >>"$STUB_DIR/requests.log"
echo "$all" >>"$STUB_DIR/all-requests.log"
cat "$hfile" >>"$STUB_DIR/auth.log"
name="$(sed 's|^http://stub||; s|[/?&=]|_|g; s|^_||' <<<"$url")"
if [[ -n $postfile ]]; then
  echo post >>"$STUB_DIR/posts.log"
  cp "$postfile" "$STUB_DIR/post.json"
  name="POST_$name"
fi
reply() {
  : >"$headers"
  [[ ${3:-} != retry ]] || echo "Retry-After: 7" >"$headers"
  printf '%s' "$2" >"$body"
  printf '%s' "${format/\%\{http_code\}/$1}"
  [[ $1 != 000 ]] || { echo "curl: (7) no route" >&2; exit 7; }
}
first=""
if [[ -d $STUB_DIR/$name.queue ]]; then first="$(ls "$STUB_DIR/$name.queue" | sort | head -n 1)"; fi
if [[ -n $first ]]; then
  qf="$STUB_DIR/$name.queue/$first"
  read -r qs qflag <<<"$(head -n 1 "$qf")"
  qbody="$(tail -n +2 "$qf")"
  rm "$qf"
  reply "$qs" "$qbody" "$qflag"
elif [[ -f $STUB_DIR/$name.json ]]; then
  reply 200 "$(cat "$STUB_DIR/$name.json")"
else
  reply 404 '{"error":"not-found"}'
fi
STUB
chmod +x "$stub"
sleep_stub="$tmp_dir/sleep-stub"
cat >"$sleep_stub" <<'STUB'
#!/usr/bin/env bash
echo "$*" >>"$STUB_DIR/sleeps.log"
echo $(($(cat "$STUB_DIR/clock") + $1)) >"$STUB_DIR/clock"
STUB
chmod +x "$sleep_stub"

token="tok-SECRET-0123456789"
printf '%s\n' "$token" >"$tmp_dir/token"
export CODINGAME_TOKEN_FILE="$tmp_dir/token" CODINGAME_CURL="$stub" CODINGAME_PACE=0
export CODINGAME_API="http://stub" CODINGAME_SLEEP="$sleep_stub"
export STUB_DIR="$tmp_dir/stub" CODINGAME_NOW="$tmp_dir/stub/clock"
mkdir -p "$STUB_DIR"
echo 1798027200 >"$STUB_DIR/clock" # 2026-12-23 12:00 UTC

all_out=""
run() { # run <args...>: sets out (stdout and stderr) and rc
  rc=0
  out="$(cd "$repo" && "$script" "$@" 2>&1)" || rc=$?
  all_out+="$out"
}
posts() { if [[ -f $STUB_DIR/posts.log ]]; then wc -l <"$STUB_DIR/posts.log" | tr -d ' '; else echo 0; fi; }
p="puzzles_toy-puzzle"
progress() { # progress <submission> <percentage> <in progress> <rank> [league rank]
  local league=""
  [[ -z ${5:-} ]] || league=",\"league\":\"Legend\",\"league_rank\":$5,\"league_total\":105"
  echo "{\"submission_id\":$1,\"percentage\":$2,\"in_progress\":$3,\"score\":34.8,\"rank\":$4,\"total\":957$league}"
}
set_progress() { progress "$@" >"$STUB_DIR/${p}_progress.json"; }
enqueue() { # enqueue <name> <file> <status line> <body>
  mkdir -p "$STUB_DIR/$1.queue"
  printf '%s\n%s' "$3" "$4" >"$STUB_DIR/$1.queue/$2"
}
post_name="POST_${p}_submissions"

# --- submit -------------------------------------------------------------------

set_progress 500 40 true 3 3
run --help
expect "help" "$rc" 0
contains "help says approval" "$out" "owner's approval"
run submit toy games/toy/releases/toy-v001.rs
expect "dry run" "$rc" 0
contains "dry run sha" "$out" "SHA-256: $(sha256sum "$toy/releases/toy-v001.rs" | cut -d' ' -f1)"
contains "dry run size" "$out" "size: $(($(iconv -f UTF-8 -t UTF-16LE "$toy/releases/toy-v001.rs" | wc -c) / 2)) UTF-16 units"
contains "dry run replaces" "$out" "replaces: submission 500, league rank 3, score 34.8, percentage 40"
contains "dry run warns" "$out" "still in progress"
contains "dry run approval" "$out" "owner's approval"
expect "dry run sends no POST" "$(posts)" 0

run submit toy games/toy/outside.rs --submit
expect "outside releases refused" "$rc" 1
contains "outside message" "$out" "is not a file of"
printf 'fn main() {}\n' >"$toy/releases/toy-v003.rs"
run submit toy games/toy/releases/toy-v003.rs --submit
expect "uncommitted refused" "$rc" 1
contains "uncommitted message" "$out" "not committed"
printf '// changed\n' >>"$toy/releases/toy-v002.rs"
run submit toy games/toy/releases/toy-v002.rs --submit
expect "changed refused" "$rc" 1
contains "changed message" "$out" "differs from its committed content"
git -C "$repo" checkout -q -- games/toy/releases/toy-v002.rs
expect "refusals send no POST" "$(posts)" 0
run submit toy
expect "no file is usage" "$rc" 2
run submit toy games/toy/releases/toy-v001.rs --bogus
expect "bad option" "$rc" 2

# An unrecorded submission is replaced only on --replace-unrecorded.
run submit toy games/toy/releases/toy-v001.rs
contains "dry run warns of an unrecorded one" "$out" "submission 500 is not in games/toy/codingame-submissions.txt"
run submit toy games/toy/releases/toy-v001.rs --submit
expect "unrecorded refused" "$rc" 1
contains "unrecorded message" "$out" "--replace-unrecorded"
expect "unrecorded sends no POST" "$(posts)" 0
printf '500 toy-v000 2026-01-01\n' >"$submissions"
run submit toy games/toy/releases/toy-v001.rs
lacks "recorded one is not warned of" "$out" "unrecorded"
rm "$submissions"

# Frozen means pushed: HEAD alone is not enough; the current branch's remote ref
# is, unless origin/main holds another content.
branch="$(git -C "$repo" symbolic-ref --short HEAD)"
git -C "$repo" add games/toy/releases/toy-v003.rs
git -C "$repo" commit -q -m "chore(repo): v003"
run submit toy games/toy/releases/toy-v003.rs
expect "unpushed refused" "$rc" 1
contains "unpushed message" "$out" "push it first"
git -C "$repo" update-ref "refs/remotes/origin/$branch" HEAD
run submit toy games/toy/releases/toy-v003.rs
expect "pushed on the branch" "$rc" 0
printf '// other\n' >>"$toy/releases/toy-v002.rs"
git -C "$repo" commit -q -am "chore(repo): v002 changed"
git -C "$repo" update-ref "refs/remotes/origin/$branch" HEAD
run submit toy games/toy/releases/toy-v002.rs --submit --replace-unrecorded
expect "unlike main refused" "$rc" 1
contains "unlike main message" "$out" "differs from origin/main"
# A file that JSON cannot carry byte for byte is not sent.
printf 'fn main() {} // \377\n' >"$toy/releases/toy-v004.rs"
git -C "$repo" add games/toy/releases/toy-v004.rs
git -C "$repo" commit -q -m "chore(repo): v004"
git -C "$repo" update-ref "refs/remotes/origin/$branch" HEAD
run submit toy games/toy/releases/toy-v004.rs --submit --replace-unrecorded
expect "not byte for byte refused" "$rc" 1
contains "byte for byte message" "$out" "byte for byte"
expect "still no POST" "$(posts)" 0

# One POST only after an error that may have been received.
for answer in 500 000 201; do
  rm -f "$STUB_DIR/posts.log"
  enqueue "$post_name" 01 "$answer" 'oops not json'
  run submit toy games/toy/releases/toy-v001.rs --submit --replace-unrecorded
  expect "POST $answer exit" "$rc" 1
  expect "POST $answer sent once" "$(posts)" 1
  contains "POST $answer says to look first" "$out" "submissions first"
done
rm -f "$STUB_DIR/posts.log"
enqueue "$post_name" 01 401 '{}'
run submit toy games/toy/releases/toy-v001.rs --submit --replace-unrecorded
expect "401 exit" "$rc" 3
expect "401 sent once" "$(posts)" 1
rm -f "$STUB_DIR/posts.log"
for i in 1 2 3 4 5 6 7; do enqueue "$post_name" "0$i" "429 retry" '{}'; done
run submit toy games/toy/releases/toy-v001.rs --submit --replace-unrecorded
expect "429 forever exit" "$rc" 1
expect "429 five retries" "$(posts)" 6
expect "nothing recorded after failures" "$([[ -e $submissions ]] && echo file || echo none)" none
rm -rf "$STUB_DIR/$post_name.queue" "$STUB_DIR/posts.log"

# A success after one 429; the file is created.
: >"$STUB_DIR/sleeps.log"
enqueue "$post_name" 01 "429 retry" '{}'
enqueue "$post_name" 02 201 '{"submission_id":600}'
run submit toy games/toy/releases/toy-v001.rs --submit --replace-unrecorded
expect "submit exit" "$rc" 0
expect "submit posts" "$(posts)" 2
expect "Retry-After waited" "$(cat "$STUB_DIR/sleeps.log")" 7
expect "code sent unchanged" "$(jq -j .code "$STUB_DIR/post.json" | sha256sum)" "$(sha256sum <"$toy/releases/toy-v001.rs")"
expect "language" "$(jq -r .language "$STUB_DIR/post.json")" Rust
contains "line added" "$(tail -n 1 "$submissions")" "600 toy-v001 2"
contains "follow hint" "$out" "follow toy --submission 600"
# A missing final newline is repaired; a probe is accepted.
printf '# c\n600 toy-v001 2026-01-01' >"$submissions"
enqueue "$post_name" 01 201 '{"submission_id":601}'
run submit toy games/toy/probes/toy-e007-k1.rs --submit --replace-unrecorded
expect "probe exit" "$rc" 0
expect "lines kept apart" "$(sed 's/ [0-9-]*$//' "$submissions" | tr '\n' ';')" "# c;600 toy-v001;601 toy-e007-k1;"
expect "final newline" "$(tail -c 1 "$submissions" | wc -l | tr -d ' ')" 1
# A write that fails after the POST prints the line.
mv "$submissions" "$tmp_dir/subs.keep"
mkdir "$submissions"
enqueue "$post_name" 01 201 '{"submission_id":602}'
run submit toy games/toy/releases/toy-v001.rs --submit --replace-unrecorded
expect "unwritable exit" "$rc" 1
contains "line not lost" "$out" "add this line to it: 602 toy-v001 "
rmdir "$submissions"
mv "$tmp_dir/subs.keep" "$submissions"

# --- follow -------------------------------------------------------------------

printf '600 toy-v001 2026-01-01\n' >"$submissions"
# The leader's name is hostile: quotes, a backslash, an escape and a newline.
leader='Zed \"the\\king\"\u001b[31m\nx'
clean_leader='Zed "the\king"?[31m?x'
echo "{\"total\":957,\"rows\":[{\"rank\":1,\"nickname\":\"$leader\",\"score\":37.4}],\"me\":{\"rank\":2,\"nickname\":\"Mine\"}}" \
  >"$STUB_DIR/${p}_leaderboard_limit_1.json"
game() { # game <id> <my position> <other position> <other nickname> <date>
  echo "{\"game_id\":$1,\"done\":true,\"ended_at\":\"$5T12:00:00Z\",\"my_position\":$2,\"players\":[{\"position\":$2,\"nickname\":\"Mine\",\"me\":true},{\"position\":$3,\"nickname\":\"$4\"}]}"
}
battles="${p}_battles_submission_600_limit_100"
echo "{\"battles\":[$(game 9 0 1 "$leader" 2026-12-20),$(game 8 1 0 "$leader" 2026-12-19),{\"game_id\":7,\"done\":false,\"players\":[]}],\"next_before\":7}" \
  >"$STUB_DIR/$battles.json"
# The second page repeats a game, holds a draw and a game without my_position.
echo "{\"battles\":[$(game 9 0 1 "$leader" 2026-12-20),$(game 6 0 0 Bob 2026-12-21),$(game 5 0 1 Bob 2026-12-18),{\"game_id\":4,\"done\":true,\"players\":[]}]}" \
  >"$STUB_DIR/${battles}_before_7.json"
# The records of another submission: the same games and the code of a file.
serve() { # serve <submission> <file>
  jq -n --rawfile code "$2" '{code: $code}' >"$STUB_DIR/${p}_submissions_$1.json"
  [[ $1 == 600 ]] || cp "$STUB_DIR/$battles.json" "$STUB_DIR/${p}_battles_submission_$1_limit_100.json"
  [[ $1 == 600 ]] || cp "$STUB_DIR/${battles}_before_7.json" "$STUB_DIR/${p}_battles_submission_$1_limit_100_before_7.json"
}
serve 600 "$toy/releases/toy-v001.rs"
sha="$(sha256sum "$toy/releases/toy-v001.rs" | cut -d' ' -f1)"
expected="Legend, 2nd of 105 (3rd of 957 overall), score 34.80 (leader 37.40), read 2026-12-23, after its ranking ended: submitted through the API on the owner's approval (submission 600, SHA-256 $sha); 2 of the 4 games it had played by then won, 1 of 2 against $clean_leader"
ended="${expected/read 2026-12-23, after its ranking ended/ranking ended 2026-12-23}"
ended="${ended/of the 4 games it had played by then won/of its 4 ranking games won}"

name="${p}_progress"
enqueue "$name" 01 200 "$(progress 600 10 true 5 5)"
enqueue "$name" 02 000 ''
enqueue "$name" 03 503 '{}'
enqueue "$name" 04 200 "$(progress 600 10 true 5 5)"
enqueue "$name" 05 200 "$(progress 600 60 true 4 4)"
set_progress 600 100 false 3 2
: >"$STUB_DIR/sleeps.log"
run follow toy
expect "follow exit" "$rc" 0
expect "a line per change" "$(grep -c '^submission 600: ' <<<"$out")" 3
contains "follow line" "$out" "submission 600: 60%, Legend, rank 4 of 105 (4 of 957 overall), score 34.8"
expect "polls every 120 s" "$(sort -u "$STUB_DIR/sleeps.log")" 120
contains "follow prints the record" "$out" "$ended"
contains "left to do" "$out" "next experiment's pull request"
contains "not counted said" "$out" "not counted: 2 battles"
# A follow that starts after the end did not see it end.
run follow toy
contains "late follow" "$out" "$expected"
# A follow that saw it end writes at once.
cp "$toy/journal/E001-first.md" "$tmp_dir/e001.orig"
enqueue "$name" 01 200 "$(progress 600 90 true 4 4)"
run follow toy --write
expect "follow --write exit" "$rc" 0
contains "follow --write wrote" "$(cat "$toy/journal/E001-first.md")" "ranking ended 2026-12-23: submitted"
cp "$tmp_dir/e001.orig" "$toy/journal/E001-first.md"
run follow toy --write --pasted
contains "late follow --write wording" "$(cat "$toy/journal/E001-first.md")" "read 2026-12-23, after its ranking ended: pasted by the owner"
run follow toy --write --append
expect "follow --append refuses the same submission" "$rc" 1
cp "$tmp_dir/e001.orig" "$toy/journal/E001-first.md"
run follow toy --append
expect "follow --append needs --write" "$rc" 2
# Just after submit, /progress may show the older submission for a while.
for i in 1 2 3 4 5; do enqueue "$name" "0$i" 200 "$(progress 500 100 false 9 9)"; done
run follow toy
expect "five older polls" "$rc" 0
contains "older said" "$out" "still shows the older submission 500"
contains "older then record" "$out" "$expected"
for i in 1 2 3 4 5 6; do enqueue "$name" "0$i" 200 "$(progress 500 100 false 9 9)"; done
run follow toy
expect "six older polls" "$rc" 1
rm -rf "$STUB_DIR/$name.queue"

set_progress 600 50 true 3 2
: >"$STUB_DIR/sleeps.log"
run follow toy --max-hours 0.1
expect "max hours exit" "$rc" 0
contains "resumable" "$out" "Resume with"
expect "max hours polls" "$(wc -l <"$STUB_DIR/sleeps.log" | tr -d ' ')" 3
for i in 1 2 3 4 5 6; do enqueue "$name" "0$i" 502 '{}'; done
run follow toy
expect "six errors in a row" "$rc" 1
set_progress 999 50 true 3 2
run follow toy
expect "replaced exit" "$rc" 1
contains "replaced message" "$out" "another submission replaced it"
contains "replaced rank lost" "$out" "can no longer be read"
run record toy
expect "record of a replaced one" "$rc" 1
echo 'not json' >"$STUB_DIR/${p}_progress.json"
run record toy
expect "malformed exit" "$rc" 1
contains "malformed names the URL" "$out" "http://stub/puzzles/toy-puzzle/progress"

# --- record -------------------------------------------------------------------

set_progress 600 50 true 3 2
run record toy
expect "unfinished ranking" "$rc" 1
contains "unfinished message" "$out" "has not ended"
set_progress 600 100 false 3 2
run record toy --submission 123
expect "unknown submission" "$rc" 1
contains "unknown message" "$out" "not in games/toy/codingame-submissions.txt"
: >"$STUB_DIR/requests.log"
run record toy
expect "record exit" "$rc" 0
expect "record value" "$(grep '^Legend' <<<"$out")" "$expected"
lacks "no escape character" "$out" $'\033'
lacks "no note for the same code" "$out" "--pasted"
contains "second page read" "$(cat "$STUB_DIR/requests.log")" "limit=100&before=7"

# The code without its final newline (a pasted file) is accepted, any other
# difference is not.
printf '%s' "$(cat "$toy/releases/toy-v001.rs")" >"$tmp_dir/pasted.rs"
serve 600 "$tmp_dir/pasted.rs"
run record toy
expect "newline apart" "$rc" 0
contains "suggests --pasted" "$out" "use --pasted"
expect "wording not guessed" "$(grep '^Legend' <<<"$out")" "$expected"
run record toy --pasted
expect "pasted exit" "$rc" 0
lacks "no note with --pasted" "$out" "use --pasted"
contains "pasted wording" "$out" "read 2026-12-23, after its ranking ended: pasted by the owner (submission 600, SHA-256 $sha)"
lacks "pasted is not the API" "$out" "through the API"
printf 'fn main() {}\n' >"$tmp_dir/other.rs"
serve 600 "$tmp_dir/other.rs"
run record toy --pasted
expect "other code" "$rc" 1
contains "other code message" "$out" "wrong release"
{
  cat "$toy/releases/toy-v001.rs"
  printf ' \n'
} >"$tmp_dir/other.rs"
serve 600 "$tmp_dir/other.rs"
run record toy
expect "trailing space differs" "$rc" 1
serve 600 "$toy/releases/toy-v001.rs"

# No battle to count.
cp "$STUB_DIR/$battles.json" "$tmp_dir/battles.json"
cp "$STUB_DIR/${battles}_before_7.json" "$tmp_dir/battles7.json"
echo '{"battles":[]}' >"$STUB_DIR/$battles.json"
run record toy
expect "empty battles" "$rc" 1
contains "empty message" "$out" "no finished ranking game"
cp "$tmp_dir/battles.json" "$STUB_DIR/$battles.json"

# Without leagues, and when we lead.
set_progress 600 100 false 2
run record toy
contains "no league" "$out" "2nd of 957, score 34.80 (leader 37.40), read"
lacks "no league part" "$out" "Legend"
set_progress 600 100 false 1 1
run record toy
contains "we lead" "$out" "score 34.80, read"
lacks "no leader score" "$out" "(leader"
lacks "no against" "$out" "against"

for pair in 1:1st 2:2nd 3:3rd 4:4th 11:11th 12:12th 13:13th 21:21st 112:112th; do
  set_progress 600 100 false "${pair%:*}"
  run record toy
  contains "ordinal ${pair%:*}" "$out" "${pair#*:} of 957,"
done

# --write: one entry, one line changed, the value escaped.
rank_line() { # rank_line <entry file name>: its cg_rank, unescaped
  local line
  line="$(grep -m 1 '^cg_rank:' "$toy/journal/$1")"
  jq -r . <<<"${line#cg_rank: }"
}
set_progress 600 100 false 3 2
cp "$toy/journal/E001-first.md" "$tmp_dir/e001"
run record toy --write
expect "write exit" "$rc" 0
expect "write regenerates the tables" "$(tail -n 1 "$STUB_DIR/tables.log")" "--write --game toy"
expect "only one line changed" "$(diff "$tmp_dir/e001" "$toy/journal/E001-first.md" | grep -c '^[<>]')" 2
expect "escaped value reads back" "$(rank_line E001-first.md)" "$expected"
# The same submission again, then a new one over a rank.
run record toy --write --append
expect "same submission twice" "$rc" 1
entry E001-first.md toy-v001 'Legend, 9th of 90, "old" \ rank (submission 5)'
cp "$toy/journal/E001-first.md" "$tmp_dir/e001"
run record toy --write
expect "rank kept" "$rc" 1
contains "prints the old" "$out" "existing: Legend, 9th of 90"
contains "prints the new" "$out" "new: Legend, 2nd of 105"
expect "file untouched" "$(cmp "$tmp_dir/e001" "$toy/journal/E001-first.md" && echo same)" same
run record toy --write --append
expect "append exit" "$rc" 0
expect "new ranking first" "$(rank_line E001-first.md)" "$expected; before that: Legend, 9th of 90, \"old\" \\ rank (submission 5)"
# A quoted old value is kept as it is written.
entry E001-first.md toy-v001 '"9th, \"q\" (submission 5)"'
run record toy --write --append
expect "quoted append" "$(rank_line E001-first.md)" "$expected; before that: 9th, \"q\" (submission 5)"

# A probe: the entry is in its name.
printf '600 toy-v001 2026-01-01\n601 toy-e007-k1 2026-01-02\n' >"$submissions"
cp "$tmp_dir/battles7.json" "$STUB_DIR/${battles}_before_7.json"
set_progress 601 100 false 3 2
serve 601 "$toy/probes/toy-e007-k1.rs"
run record toy --write
expect "probe record" "$rc" 0
contains "probe entry" "$out" "journal/E007-probe.md"
entry E007-probe.md none 'not reported'
run record toy --write --entry E001
expect "another entry for a probe" "$rc" 1
contains "probe entry message" "$out" "probe's name"
run record toy --write --entry E007
expect "the probe's own entry" "$rc" 0

# Several entries of a release: --entry, or the only one with a rank.
printf '602 toy-v002 2026-01-03\n' >>"$submissions"
set_progress 602 100 false 3 2
serve 602 "$toy/releases/toy-v002.rs"
run record toy --write
expect "several entries" "$rc" 1
contains "lists them" "$out" "E010-a.md"
contains "asks for entry" "$out" "--entry"
run record toy --write --entry E001
expect "entry of another release" "$rc" 1
run record toy --write --entry E011
expect "named entry" "$rc" 0
contains "named entry written" "$(rank_line E011-b.md)" "submission 602"
printf '603 toy-v002 2026-01-04\n' >>"$submissions"
set_progress 603 100 false 3 2
serve 603 "$toy/releases/toy-v002.rs"
run record toy --write --append
expect "the ranked one is chosen" "$rc" 0
contains "ranked entry" "$out" "journal/E011-b.md"
run record toy --append
expect "append needs write" "$rc" 2
# An entry that ships in another's release is never the release's own.
printf -- '---\nid: E012\nrelease: toy-v002\nshipped_with: E011\ncg_rank: none\n---\n' >"$toy/journal/E012-c.md"
printf -- '---\nid: E010\nrelease: toy-v002\nshipped_with: E011\ncg_rank: none\n---\n' >"$toy/journal/E010-a.md"
run record toy --write --entry E010
expect "an entry that shipped with another" "$rc" 1
contains "names the release's entry" "$out" "shipped with E011"
printf '604 toy-v002 2026-01-05\n' >>"$submissions"
set_progress 604 100 false 3 2
serve 604 "$toy/releases/toy-v002.rs"
entry E011-b.md toy-v002 none
run record toy --write
expect "pointers skipped" "$rc" 0
contains "own entry" "$out" "journal/E011-b.md"

expect "every request has both timeouts" "$(grep -vc -- '--connect-timeout 10 --max-time 60 ' "$STUB_DIR/all-requests.log" || true)" 0
contains "the POST has them" "$(grep -- '-X POST' "$STUB_DIR/all-requests.log" | head -n 1)" "--max-time 60"

# The token shows in no output and in no argument.
lacks "token in output" "$all_out" "$token"
lacks "token in arguments" "$(cat "$STUB_DIR/requests.log")" "$token"
contains "header file used" "$(cat "$STUB_DIR/requests.log")" "-H @"
contains "token sent in the header" "$(cat "$STUB_DIR/auth.log")" "Authorization: Bearer $token"

if ((failures > 0)); then
  echo "submit-release test: $failures of $checks checks failed" >&2
  exit 1
fi
echo "submit-release test: all $checks checks passed"
